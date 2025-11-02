#[cfg(test)]
mod test {
    use cxx::{let_cxx_string, CxxString};
    use sparse_index::ffi::TupleElement;
    use std::fs::File;
    use std::io::BufRead;
    use std::io::BufReader;

    #[allow(unused_imports)]
    use sparse_index::{
        ffi_commit_index, ffi_create_index, ffi_create_index_with_parameter,
        ffi_insert_sparse_vector, ffi_load_index_reader, ffi_sparse_search,
    };
    use std::path::Path;

    fn create_index(index_path: &CxxString) -> Result<(), String> {
        // ffi_create_index(index_path);

        let_cxx_string!(
            parameter = serde_json::json!({
                "inverted_index_config": {
                    "storage": "mmap",
                    "weight": "f32",
                    "element_type": "simple",
                    "quantized": false
                }
            })
            .to_string()
        );
        ffi_create_index_with_parameter(&index_path, &parameter);

        Ok(())
    }

    fn insert_sparse_vector(index_path: &CxxString, dataset_path: &Path) -> Result<(), String> {
        let file = File::open(dataset_path).map_err(|e| e.to_string())?;
        let reader = BufReader::new(file);

        for (i, line) in reader.lines().enumerate() {
            // 解析形如: 0,"[2001,27885]","[0.6482192277908325,0.8794968724250793]"
            let line = line.map_err(|e| e.to_string())?;

            // 先用引号分割，这样可以正确处理包含逗号的数组
            let parts: Vec<&str> = line.split('"').collect();

            // parts[0] 是 "0,"
            let row_id = parts[0]
                .trim_matches(',')
                .parse::<u32>()
                .map_err(|e| e.to_string())?;

            // parts[1] 是 dim_ids, 如 "[2001,27885]"
            let dim_ids_str = parts[1].trim_matches('[').trim_matches(']');
            let dim_ids: Vec<u32> = dim_ids_str
                .split(',')
                .map(|x| x.parse::<u32>())
                .collect::<Result<Vec<_>, _>>()
                .map_err(|e| e.to_string())?;

            // parts[3] 是 weights, 如 "[0.6482192277908325,0.8794968724250793]"
            let weights_str = parts[3].trim_matches('[').trim_matches(']');
            let weights: Vec<f32> = weights_str
                .split(',')
                .map(|x| x.parse::<f32>())
                .collect::<Result<Vec<_>, _>>()
                .map_err(|e| e.to_string())?;

            println!("insert row id: {}", row_id);
            // println!("Dimensions: {:?}", dim_ids);
            // println!("Weights: {:?}", weights);

            let mut sparse_vector = Vec::new();
            for (dim_id, weight) in dim_ids.iter().zip(weights.iter()) {
                sparse_vector.push(TupleElement {
                    dim_id: *dim_id,
                    weight_f32: *weight,
                    weight_u8: 0,
                    weight_u32: 0,
                    value_type: 0,
                });
            }

            ffi_insert_sparse_vector(&index_path, row_id, &sparse_vector);
        }

        Ok(())
    }

    #[test]
    fn test_ms_macro() {
        let dataset_path =
            Path::new("/home/libaoy/workspace/sparse-index/datasets/ms_macro_sparse_vector.csv");
        let sparse_store_path = Path::new("/home/libaoy/test/sparse-index/tmp");
        let_cxx_string!(index_path = sparse_store_path.to_str().unwrap());

        create_index(&index_path).unwrap();

        insert_sparse_vector(&index_path, dataset_path).unwrap();

        ffi_commit_index(&index_path);
        // ffi_load_index_reader(&index_path);
    }
}
