use std::{path::Path, sync::Arc};

use crate::{
    api::cxx_ffi::{cache::FFI_INDEX_WRITER_CACHE, utils::IndexManager},
    core::{SparseRowContent, SparseVector},
    index::{Index, IndexSettings},
    RowId,
};

/// Implements index creation with custom parameters.
///
/// # Arguments
/// * `index_path` - Path where the index will be created
/// * `index_json_parameter` - JSON string containing index settings
///
/// # Returns
/// * `Result<bool>` - Returns Ok(true) if successful, or an error if any step fails
pub fn ffi_create_index_with_parameter_impl(
    index_path: &str,
    index_json_parameter: &str,
) -> crate::Result<bool> {
    // Parse and validate index settings
    let index_settings: IndexSettings = serde_json::from_str(index_json_parameter)?;
    index_settings.inverted_index_config.is_valid()?;

    // Index creation process
    let create_index = || -> crate::Result<()> {
        // Prepare directory
        IndexManager::prepare_directory(index_path)?;

        let path = Path::new(index_path);

        // Save settings to disk
        index_settings.save(path)?;

        // Create index and get writer
        let index = Index::create_in_dir(path, index_settings)?;
        let bridge = IndexManager::create_writer(&index, index_path)?;

        // Cache the writer
        FFI_INDEX_WRITER_CACHE.set_index_writer_bridge(index_path.to_string(), Arc::new(bridge))?;

        Ok(())
    };

    // Execute creation process and return result
    create_index().map(|_| true)
}

/// Implements sparse vector insertion into the index.
///
/// # Arguments
/// * `index_path` - Path to the index
/// * `row_id` - Unique identifier for the row
/// * `sparse_vector` - Vector data to insert
pub fn ffi_insert_sparse_vector_impl(
    index_path: &str,
    row_id: RowId,
    sparse_vector: &SparseVector,
) -> crate::Result<bool> {
    let bridge = IndexManager::get_index_writer_bridge(index_path)?;
    bridge.add_row(SparseRowContent {
        row_id,
        sparse_vector: sparse_vector.clone(),
    })?;

    Ok(true)
}

/// Implements index commit operation.
///
/// # Arguments
/// * `index_path` - Path to the index to commit
pub fn ffi_commit_index_impl(index_path: &str) -> crate::Result<bool> {
    let bridge = IndexManager::get_index_writer_bridge(&index_path)?;
    let _ = bridge.commit()?;
    // Reload, not need handle error.
    let _ = IndexManager::reload_index_reader(&index_path);
    Ok(true)
}

/// Implements index writer cleanup.
///
/// # Arguments
/// * `index_path` - Path to the index whose writer should be freed
pub fn ffi_free_index_writer_impl(index_path: &str) -> crate::Result<bool> {
    IndexManager::free_index_writer(&index_path)
}
