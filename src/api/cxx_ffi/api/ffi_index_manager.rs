use crate::api::cxx_ffi::converter::CXX_STRING_CONVERTER;
use crate::api::cxx_ffi::utils::{ApiUtils, IndexManager};
use crate::api::cxx_ffi::{
    ffi_commit_index_impl, ffi_create_index_with_parameter_impl, ffi_free_index_writer_impl,
    ffi_insert_sparse_vector_impl,
};
use crate::core::SparseVector;
use crate::{ffi::*, info_ck, RowId};
use cxx::{let_cxx_string, CxxString};

/// Create a new index.
pub fn ffi_create_index(index_path: &CxxString) -> FFIBoolResult {
    let_cxx_string!(parameter = "{\"inverted_index_config\": {}}");
    ffi_create_index_with_parameter(index_path, &parameter)
}

/// Create a new index with a JSON parameter.
pub fn ffi_create_index_with_parameter(
    index_path: &CxxString,
    index_json_parameter: &CxxString,
) -> FFIBoolResult {
    const FUNC_NAME: &str = "ffi_create_index_with_parameter";

    let convert_and_process = || {
        let path = CXX_STRING_CONVERTER
            .convert(index_path)
            .map_err(|e| format!("failed to convert 'index_path': {}", e))?;
        let json = CXX_STRING_CONVERTER
            .convert(index_json_parameter)
            .map_err(|e| format!("failed to convert 'index_json_parameter': {}", e))?;

        IndexManager::prepare_directory(&path)
            .map_err(|e| format!("failed to prepare directory: {}", e))?;

        info_ck!(function: FUNC_NAME, "index_path:[{}], parameter:[{}]", path, json);

        ffi_create_index_with_parameter_impl(&path, &json)
            .map_err(|e| format!("failed to create index with parameter: {}", e))
    };

    match convert_and_process() {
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

/// Insert a sparse vector into the index.
pub fn ffi_insert_sparse_vector(
    index_path: &CxxString,
    row_id: RowId,
    sparse_vector: &Vec<TupleElement>,
) -> FFIBoolResult {
    const FUNC_NAME: &str = "ffi_insert_sparse_vector";

    let convert_and_insert = || {
        let path = CXX_STRING_CONVERTER
            .convert(index_path)
            .map_err(|e| format!("failed to convert 'index_path': {}", e))?;

        let vector: SparseVector = sparse_vector
            .clone()
            .try_into()
            .map_err(|_| "failed to convert sparse vector")?;

        ffi_insert_sparse_vector_impl(&path, row_id, &vector)
            .map_err(|e| format!("failed to add sparse row content to index: {}", e))
    };

    match convert_and_insert() {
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

/// Commit the index to disk.
pub fn ffi_commit_index(index_path: &CxxString) -> FFIBoolResult {
    const FUNC_NAME: &str = "ffi_commit_index";

    let convert_and_commit = || {
        let path = CXX_STRING_CONVERTER
            .convert(index_path)
            .map_err(|e| format!("failed convert 'index_path': {}", e))?;

        ffi_commit_index_impl(&path).map_err(|e| format!("failed commit index: {}", e))
    };

    match convert_and_commit() {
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

/// Free the index writer.
pub fn ffi_free_index_writer(index_path: &CxxString) -> FFIBoolResult {
    const FUNC_NAME: &str = "ffi_free_index_writer";

    let convert_and_free = || {
        let path = CXX_STRING_CONVERTER
            .convert(index_path)
            .map_err(|e| format!("failed to convert 'index_path': {}", e))?;

        ffi_free_index_writer_impl(&path).map_err(|e| format!("failed to free index writer: {}", e))
    };

    match convert_and_free() {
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
