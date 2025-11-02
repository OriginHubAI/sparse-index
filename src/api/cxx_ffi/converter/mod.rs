use crate::common::errors::CxxConvertError;
mod cxx_converter_strategy;

use cxx::private::VectorElement;
use cxx::{CxxString, CxxVector};
use once_cell::sync::Lazy;

use crate::api::cxx_ffi::converter::cxx_converter_strategy::{
    ConvertStrategy, CxxElementStrategy, CxxVectorStrategy, CxxVectorStringStrategy,
};

/// Convert 'CxxString' to 'String'
pub static CXX_STRING_CONVERTER: Lazy<Converter<CxxString, String, CxxElementStrategy>> =
    Lazy::new(|| Converter::new(CxxElementStrategy));

// Convert 'CxxVector<CxxString>' to 'Vec<String>'
#[allow(dead_code)]
pub static CXX_VECTOR_STRING_CONVERTER: Lazy<
    Converter<CxxVector<CxxString>, Vec<String>, CxxVectorStringStrategy>,
> = Lazy::new(|| Converter::new(CxxVectorStringStrategy));

/// Convert 'CxxVector<T> to Vec<T>'
pub fn cxx_vector_converter<T>() -> Converter<CxxVector<T>, Vec<T>, CxxVectorStrategy<T>>
where
    T: Clone + VectorElement,
{
    Converter::new(CxxVectorStrategy::new())
}

/// Generic converter
///
/// # Type Parameters
/// * `S` - Source type
/// * `T` - Target type
/// * `St` - Conversion strategy type
pub struct Converter<S, T, St>
where
    St: ConvertStrategy<S, T>,
{
    strategy: St,
    _marker_s: std::marker::PhantomData<S>,
    _marker_t: std::marker::PhantomData<T>,
}

impl<S, T, St> Converter<S, T, St>
where
    St: ConvertStrategy<S, T>,
{
    /// Create a new converter instance
    ///
    /// # Arguments
    /// * `strategy` - Conversion strategy instance
    pub fn new(strategy: St) -> Self {
        Self {
            strategy,
            _marker_s: std::marker::PhantomData,
            _marker_t: std::marker::PhantomData,
        }
    }

    /// Execute conversion
    ///
    /// # Arguments
    /// * `item` - Reference to source type
    ///
    /// # Returns
    /// * `Result<T, CxxConvertError>` - Conversion result
    pub fn convert(&self, item: &S) -> Result<T, CxxConvertError> {
        self.strategy.convert(item)
    }
}
