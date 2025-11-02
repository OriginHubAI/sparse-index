use crate::common::errors::CxxConvertError;
use cxx::{vector::VectorElement, CxxString, CxxVector};

/// Trait for type conversion strategy
///
/// # Type Parameters
/// * `S` - Source type
/// * `T` - Target type
pub trait ConvertStrategy<S, T> {
    /// Convert source type to target type
    ///
    /// # Arguments
    /// * `item` - Reference to source type
    ///
    /// # Returns
    /// * `Result<T, CxxConvertError>` - Conversion result
    fn convert(&self, item: &S) -> Result<T, CxxConvertError>;
}

/// Basic element conversion strategy
///
/// Handles basic type conversions like u8->u8, u32->u32
#[derive(Default)]
pub struct CxxElementStrategy;

impl<T> ConvertStrategy<T, T> for CxxElementStrategy
where
    T: Clone,
{
    fn convert(&self, item: &T) -> Result<T, CxxConvertError> {
        Ok(item.clone())
    }
}

impl ConvertStrategy<CxxString, String> for CxxElementStrategy {
    fn convert(&self, item: &CxxString) -> Result<String, CxxConvertError> {
        item.to_str()
            .map(|t| t.to_string())
            .map_err(CxxConvertError::Utf8Error)
    }
}

/// Strategy for converting C++ Vector to Rust Vec
///
/// # Type Parameters
/// * `T` - Vector element type
pub struct CxxVectorStrategy<T>
where
    T: Clone + VectorElement,
{
    _marker: std::marker::PhantomData<T>,
}

impl<T> CxxVectorStrategy<T>
where
    T: Clone + VectorElement,
{
    /// Create a new conversion strategy instance
    pub fn new() -> Self {
        Self {
            _marker: std::marker::PhantomData,
        }
    }
}

impl<T> ConvertStrategy<CxxVector<T>, Vec<T>> for CxxVectorStrategy<T>
where
    T: Clone + VectorElement,
{
    fn convert(&self, items: &CxxVector<T>) -> Result<Vec<T>, CxxConvertError> {
        Ok(items.iter().map(|item| item.clone()).collect())
    }
}

/// Strategy for converting C++ String Vector to Rust String Vec
#[derive(Default)]
pub struct CxxVectorStringStrategy;

impl ConvertStrategy<CxxVector<CxxString>, Vec<String>> for CxxVectorStringStrategy {
    fn convert(&self, items: &CxxVector<CxxString>) -> Result<Vec<String>, CxxConvertError> {
        items
            .iter()
            .map(|item| {
                item.to_str()
                    .map(|t| t.to_string())
                    .map_err(CxxConvertError::Utf8Error)
            })
            .collect()
    }
}
