use crate::{Metadata, VectorError, VectorId, VectorRecord};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Metric {
    Cosine,
    Euclidean,
    DotProduct,
}

#[derive(Debug)]
pub struct Collection {
    dimension: usize,
    metric: Metric,
}

impl Collection {
    pub fn new(dimension: usize, metric: Metric) -> Result<Self, VectorError> {
        if dimension == 0 {
            return Err(VectorError::ZeroDimension);
        }
        Ok(Self { dimension, metric })
    }

    pub fn dimension(&self) -> usize {
        self.dimension
    }

    pub fn metric(&self) -> Metric {
        self.metric
    }

    /// Validate stored vectors and queries using the same collection rules.
    pub fn validate(&self, values: &[f32]) -> Result<(), VectorError> {
        if values.len() != self.dimension {
            return Err(VectorError::DimensionMismatch {
                expected: self.dimension,
                actual: values.len(),
            });
        }
        let mut is_zero = true;
        for (index, &value) in values.iter().enumerate() {
            if !value.is_finite() {
                return Err(VectorError::NonFiniteComponent { index });
            }
            if value != 0.0 {
                is_zero = false;
            }
        }

        if self.metric == Metric::Cosine && is_zero {
            return Err(VectorError::ZeroCosineVector);
        }
        Ok(())
    }

    pub fn record(
        &self,
        id: VectorId,
        values: Vec<f32>,
        metadata: Metadata,
    ) -> Result<VectorRecord, VectorError> {
        self.validate(&values)?;
        Ok(VectorRecord {
            id,
            values,
            metadata,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dimensions_must_match_a_positive_size() {
        assert_eq!(
            Collection::new(0, Metric::Euclidean).unwrap_err(),
            VectorError::ZeroDimension
        );
        let collection = Collection::new(2, Metric::Euclidean).unwrap();
        for actual in [0, 1, 3] {
            assert_eq!(
                collection.validate(&vec![1.0; actual]),
                Err(VectorError::DimensionMismatch {
                    expected: 2,
                    actual
                })
            );
        }
    }

    #[test]
    fn record_rejects_non_finite_components() {
        let collection = Collection::new(2, Metric::DotProduct).unwrap();
        for value in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            assert_eq!(
                collection.record(1, vec![1.0, value], Metadata::new()),
                Err(VectorError::NonFiniteComponent { index: 1 })
            );
        }
    }

    #[test]
    fn only_cosine_rejects_zero_vectors() {
        let zero = [0.0, -0.0];
        for metric in [Metric::Euclidean, Metric::DotProduct] {
            assert!(Collection::new(2, metric).unwrap().validate(&zero).is_ok());
        }
        let cosine = Collection::new(2, Metric::Cosine).unwrap();
        assert_eq!(cosine.validate(&zero), Err(VectorError::ZeroCosineVector));
        assert!(cosine.validate(&[0.0, f32::MIN_POSITIVE]).is_ok());
    }
}
