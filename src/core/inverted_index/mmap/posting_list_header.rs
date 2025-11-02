use crate::core::{ElementType, QuantizedParam};

#[derive(Debug, Default, Clone)]
pub struct PostingListHeader {
    // offset for postings
    pub start: usize,
    pub end: usize,

    // Fix sized: header for compressed posting
    pub quantized_params: Option<QuantizedParam>,

    pub element_type: ElementType,

    // TODO: refine these vars.
    #[allow(dead_code)]
    pub row_ids_count: u32,
    #[allow(dead_code)]
    pub max_row_id: u32,
}

pub const POSTING_HEADER_SIZE: usize = std::mem::size_of::<PostingListHeader>();
