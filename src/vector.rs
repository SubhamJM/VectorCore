use std::collections::HashMap;

pub type VectorId = u64;
pub type Metadata = HashMap<String, MetadataValue>;

#[derive(Debug, Clone, PartialEq)]
pub enum MetadataValue {
    Text(String),
    Integer(i64),
    Float(f64),
    Boolean(bool),
}

#[derive(Debug, Clone, PartialEq)]
pub struct VectorRecord {
    pub id: VectorId,
    pub values: Vec<f32>,
    pub metadata: Metadata,
}
