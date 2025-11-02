use std::sync::Arc;

use crate::{
    api::cxx_ffi::{
        cache::{IndexReaderBridge, FFI_INDEX_SEARCHER_CACHE},
        utils::IndexManager,
    },
    core::{SparseBitmap, SparseVector},
    ffi::ScoredPointOffset,
    reader::searcher::Searcher,
};

/// Implements index reader loading operation.
///
/// This function loads the index reader from the specified path and caches it for future use.
/// The reader is essential for performing search operations on the index.
///
/// # Arguments
/// * `index_path` - Path to the index to load
///
/// # Returns
/// * `Result<bool>` - Returns Ok(true) if successful, or an error if loading fails
///
/// # Errors
/// * Returns an error if the index path is invalid or the index cannot be loaded
pub fn ffi_load_index_reader_impl(index_path: &str) -> crate::Result<bool> {
    IndexManager::load_index_reader_bridge(index_path)
}

/// Implements index reader cleanup operation.
///
/// This function releases the resources associated with the index reader.
/// It should be called when the reader is no longer needed to free up system resources.
///
/// # Arguments
/// * `index_path` - Path to the index whose reader should be freed
///
/// # Returns
/// * `Result<()>` - Returns Ok(()) if successful, or an error if cleanup fails
///
/// # Errors
/// * Returns an error if the reader cannot be freed or the index path is invalid
pub fn ffi_free_index_reader_impl(index_path: &str) -> crate::Result<()> {
    IndexManager::free_index_reader(index_path)
}

/// Implements sparse vector search operation.
///
/// This function performs a similarity search using a sparse vector query.
/// It supports optional bitmap filtering and returns the top-k most similar results.
///
/// # Arguments
/// * `index_path` - Path to the index to search in
/// * `sparse_vector` - Query vector for search
/// * `sparse_bitmap` - Optional bitmap for filtering results
/// * `top_k` - Number of top results to return
/// * `brute_force` - Whether to use brute force search
///
/// # Returns
/// * `Result<Vec<ScoredPointOffset>>` - Returns vector of scored results if successful, or an error if search fails
///
/// # Errors
/// * Returns an error if the index is not loaded or the search operation fails
pub fn ffi_sparse_search_impl(
    index_path: &str,
    sparse_vector: &SparseVector,
    sparse_bitmap: &Option<SparseBitmap>,
    top_k: u32,
    brute_force: bool,
) -> crate::Result<Vec<ScoredPointOffset>> {
    // Get the cached reader bridge
    let reader_bridge: Arc<IndexReaderBridge> =
        FFI_INDEX_SEARCHER_CACHE.get_index_reader_bridge(index_path.to_string())?;

    // Get the searcher from the reader
    let searcher: Searcher = reader_bridge.reader.searcher();

    // Perform the search operation
    if brute_force {
        searcher.plain_search(sparse_vector, sparse_bitmap, top_k)
    } else {
        searcher.search(sparse_vector, sparse_bitmap, top_k)
    }
}
