mod collection;
mod vector;

pub use collection::{Collection, Metric};
pub use vector::{Metadata, MetadataValue, VectorId, VectorRecord};

#[derive(Debug, PartialEq, Eq)]
pub enum VectorError {
    ZeroDimension,
    DimensionMismatch { expected: usize, actual: usize },
    NonFiniteComponent { index: usize },
    ZeroCosineVector,
}
