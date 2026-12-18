use std::collections::HashMap;

pub struct Collection {
    dimension: usize,
    vectors: HashMap<u64, Vec<f32>>,
}
