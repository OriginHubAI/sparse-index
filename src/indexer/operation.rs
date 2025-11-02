use crate::core::SparseRowContent;
use crate::Opstamp;

/// Timestamped Delete operation.
#[allow(dead_code)]
pub struct DeleteOperation {
    pub opstamp: Opstamp,
    // pub target: Box<dyn Weight>,
}

/// Timestamped Add operation.
#[derive(Eq, PartialEq, Debug)]
pub struct AddOperation {
    pub opstamp: Opstamp,
    pub row_content: SparseRowContent,
}

/// UserOperation is an enum type that encapsulates other operation types.
#[derive(Eq, PartialEq, Debug)]
#[allow(dead_code)]
pub enum UserOperation {
    Add(SparseRowContent),
    // Delete(RowId),
}
