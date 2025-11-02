mod ffi_index_manager;
mod ffi_index_reader;

/// FFI interface for sparse index management operations.
///
/// This module provides C-compatible functions for managing sparse indexes:
///
/// - `ffi_create_index`: Creates a new index with default parameters
/// - `ffi_create_index_with_parameter`: Creates a new index with custom JSON parameters
/// - `ffi_insert_sparse_vector`: Inserts a sparse vector into the index
/// - `ffi_commit_index`: Commits changes to disk
/// - `ffi_free_index_writer`: Releases resources associated with the index writer
pub use ffi_index_manager::{
    ffi_commit_index, ffi_create_index, ffi_create_index_with_parameter, ffi_free_index_writer,
    ffi_insert_sparse_vector,
};

/// FFI interface for sparse index search operations.
///
/// This module provides C-compatible functions for performing sparse search on indexes:
///
/// - `ffi_load_index_reader`: Loads an index reader for the specified index path
/// - `ffi_free_index_reader`: Frees the resources associated with the index reader
/// - `ffi_sparse_search`: Performs a sparse search on the index
pub use ffi_index_reader::{ffi_free_index_reader, ffi_load_index_reader, ffi_sparse_search};

#[cfg(test)]
mod test {
    use crate::ffi::{ScoredPointOffset, TupleElement};
    use cxx::let_cxx_string;
    use cxx::CxxVector;
    use tempfile::TempDir;

    use crate::{
        api::cxx_ffi::utils::vector_helper::{create_simple_sparse_vector, dump_sparse_vector},
        ffi_commit_index, ffi_create_index, ffi_create_index_with_parameter,
        ffi_insert_sparse_vector, ffi_load_index_reader, ffi_sparse_search,
    };

    #[test]
    fn test_brute_force_sparse_search() {
        const TOTAL_ROWS: u32 = 1000;
        const TOTAL_DIM: u32 = 10;
        const TOP_K: u32 = 8;

        let temp_dir = TempDir::new().unwrap().path().to_str().unwrap().to_string();
        let_cxx_string!(index_path = temp_dir);
        ffi_create_index(&index_path);

        for row_id in 0..TOTAL_ROWS {
            let sparse_vector = create_simple_sparse_vector(TOTAL_DIM, row_id as f32);
            ffi_insert_sparse_vector(&index_path, row_id, &sparse_vector);
        }

        ffi_commit_index(&index_path);
        ffi_load_index_reader(&index_path);

        let query_vector = create_simple_sparse_vector(TOTAL_DIM, 1.0);

        let search_result = ffi_sparse_search(
            &index_path,
            &query_vector,
            &CxxVector::new(),
            false,
            TOP_K,
            true,
        );

        let expected: Vec<ScoredPointOffset> = (TOTAL_ROWS - TOP_K..TOTAL_ROWS)
            .rev()
            .map(|i| ScoredPointOffset {
                row_id: i,
                score: (i as f32) * (TOTAL_DIM as f32),
            })
            .collect();

        assert_eq!(search_result.result.len(), expected.len());
        for (actual, expected) in search_result.result.iter().zip(expected.iter()) {
            assert_eq!(actual.row_id, expected.row_id);
            assert!(
                (actual.score - expected.score).abs() < f32::EPSILON,
                "score not match: actual={}, expected={}",
                actual.score,
                expected.score
            );
        }
    }

    #[test]
    fn test_use_pruning_sparse_search() {
        const TOTAL_ROWS: u32 = 1000;
        const TOTAL_DIM: u32 = 10;
        const TOP_K: u32 = 8;

        let temp_dir = TempDir::new().unwrap().path().to_str().unwrap().to_string();
        let_cxx_string!(index_path = temp_dir);

        let_cxx_string!(
            parameter = "{\"inverted_index_config\": {\"storage\": \"compressed_mmap\", \"weight\": \"f32\", \"element_type\": \"extended\", \"quantized\": false}}"
        );
        ffi_create_index_with_parameter(&index_path, &parameter);

        for row_id in 0..TOTAL_ROWS {
            let sparse_vector = create_simple_sparse_vector(TOTAL_DIM, row_id as f32);
            ffi_insert_sparse_vector(&index_path, row_id, &sparse_vector);
        }

        ffi_commit_index(&index_path);
        ffi_load_index_reader(&index_path);

        let query_vector = create_simple_sparse_vector(TOTAL_DIM, 1.0);
        let search_result = ffi_sparse_search(
            &index_path,
            &query_vector,
            &CxxVector::new(),
            false,
            TOP_K,
            false,
        );

        let expected: Vec<ScoredPointOffset> = (TOTAL_ROWS - TOP_K..TOTAL_ROWS)
            .rev()
            .map(|i| ScoredPointOffset {
                row_id: i,
                score: (i as f32) * (TOTAL_DIM as f32),
            })
            .collect();

        assert_eq!(search_result.result.len(), expected.len());
        for (actual, expected) in search_result.result.iter().zip(expected.iter()) {
            assert_eq!(actual.row_id, expected.row_id);
            assert!(
                (actual.score - expected.score).abs() < f32::EPSILON,
                "score not match: actual={}, expected={}",
                actual.score,
                expected.score
            );
        }
    }
}
