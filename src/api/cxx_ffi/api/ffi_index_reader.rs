use crate::api::cxx_ffi::converter::cxx_vector_converter;
use crate::api::cxx_ffi::{
    ffi_free_index_reader_impl, ffi_load_index_reader_impl, ffi_sparse_search_impl,
};
use crate::core::{SparseBitmap, SparseVector};
use crate::{
    api::cxx_ffi::{converter::CXX_STRING_CONVERTER, utils::ApiUtils},
    ffi::{FFIBoolResult, FFIError, FFIScoreResult, TupleElement},
};
use cxx::{CxxString, CxxVector};

/// Load an index reader for the specified index path.
pub fn ffi_load_index_reader(index_path: &CxxString) -> FFIBoolResult {
    const FUNC_NAME: &str = "ffi_load_index_reader";

    let load_reader = || {
        let path = CXX_STRING_CONVERTER
            .convert(index_path)
            .map_err(|e| format!("failed to convert 'index_path': {}", e))?;

        ffi_load_index_reader_impl(&path).map_err(|e| format!("failed to load index reader: {}", e))
    };

    match load_reader() {
        Ok(result) => FFIBoolResult {
            result,
            error: FFIError {
                is_error: false,
                message: String::new(),
            },
        },
        Err(error_msg) => ApiUtils::handle_error(FUNC_NAME, "", error_msg),
    }
}

/// Free the index reader resources.
pub fn ffi_free_index_reader(index_path: &CxxString) -> FFIBoolResult {
    const FUNC_NAME: &str = "ffi_free_index_reader";

    let free_reader = || {
        let path = CXX_STRING_CONVERTER
            .convert(index_path)
            .map_err(|e| format!("failed to convert 'index_path': {}", e))?;

        ffi_free_index_reader_impl(&path).map_err(|e| format!("failed to free index reader: {}", e))
    };

    match free_reader() {
        Ok(_) => FFIBoolResult {
            result: true,
            error: FFIError {
                is_error: false,
                message: String::new(),
            },
        },
        Err(error_msg) => ApiUtils::handle_error(FUNC_NAME, "", error_msg),
    }
}

/// Perform sparse search on the index.
///
/// # Parameters
/// * `index_path` - Path to the index
/// * `sparse_vector` - Query vector
/// * `filter` - Filter bitmap
/// * `enable_filter` - Whether to enable filtering
/// * `top_k` - Number of top results to return
/// * `brute_force` - Whether to use brute force search
pub fn ffi_sparse_search(
    index_path: &CxxString,
    sparse_vector: &Vec<TupleElement>,
    filter: &CxxVector<u8>,
    enable_filter: bool,
    top_k: u32,
    brute_force: bool,
) -> FFIScoreResult {
    const FUNC_NAME: &str = "ffi_sparse_search";

    let execute_search = || {
        // convert input parameters
        let path = CXX_STRING_CONVERTER
            .convert(index_path)
            .map_err(|e| format!("failed to convert 'index_path': {}", e))?;
        let u8_alive_bitmap = cxx_vector_converter::<u8>()
            .convert(filter)
            .map_err(|e| format!("failed to convert 'u8_alive_bitmap': {}", e))?;
        let sparse_bitmap = if enable_filter {
            Some(SparseBitmap::from(u8_alive_bitmap))
        } else {
            None
        };
        let query_vector: SparseVector = sparse_vector
            .clone()
            .try_into()
            .map_err(|_| "failed to convert sparse vector")?;

        ffi_sparse_search_impl(&path, &query_vector, &sparse_bitmap, top_k, brute_force)
            .map_err(|e| format!("failed to execute sparse search: {}", e))
    };

    match execute_search() {
        Ok(scores) => FFIScoreResult {
            result: scores,
            error: FFIError {
                is_error: false,
                message: String::new(),
            },
        },
        Err(error_msg) => ApiUtils::handle_error(FUNC_NAME, "", error_msg),
    }
}
