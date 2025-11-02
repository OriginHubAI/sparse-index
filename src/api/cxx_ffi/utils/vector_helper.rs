use crate::ffi::TupleElement;

/// Dump sparse vector to string
///
/// Only for debug and test
#[allow(dead_code)]
pub fn dump_sparse_vector(elements: &[TupleElement]) -> String {
    let mut result = String::new();
    result.push_str("[");

    for (i, element) in elements.iter().enumerate() {
        let weight = match element.value_type {
            0 => format!("{}: {}", element.dim_id, element.weight_f32),
            1 => format!("{}: {}", element.dim_id, element.weight_u8),
            2 => format!("{}: {}", element.dim_id, element.weight_u32),
            _ => "unknown".to_string(),
        };

        result.push_str(&weight);
        if i < elements.len() - 1 {
            result.push_str(", ");
        }
    }

    result.push_str("]");
    result
}

/// Create a simple sparse vector with given dimension count and weight
///
/// Such as: [0: weight, 1: weight, ..., (dim_count - 1): weight]
#[allow(dead_code)]
pub fn create_simple_sparse_vector(dim_count: u32, weight: f32) -> Vec<TupleElement> {
    (0..dim_count)
        .map(|dim_id| TupleElement {
            dim_id,
            weight_f32: weight,
            weight_u8: 0,
            weight_u32: 0,
            value_type: 0,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dump_sparse_vector() {
        let elements = vec![
            TupleElement {
                dim_id: 1,
                weight_f32: 0.5,
                weight_u8: 0,
                weight_u32: 0,
                value_type: 0,
            },
            TupleElement {
                dim_id: 2,
                weight_f32: 1.0,
                weight_u8: 0,
                weight_u32: 0,
                value_type: 0,
            },
            TupleElement {
                dim_id: 3,
                weight_f32: 1000.0,
                weight_u8: 0,
                weight_u32: 0,
                value_type: 0,
            },
        ];

        let expected = "[1: 0.5, 2: 1, 3: 1000]";
        assert_eq!(dump_sparse_vector(&elements), expected);
    }
}
