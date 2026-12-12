use crate::compute::api::{
    ComputeError,
    ComputeOperation,
    ComputeResult,
};

use super::ComputeBackend;

pub struct CpuBackend;

impl CpuBackend {
    pub fn new() -> Self {
        Self
    }
}

impl ComputeBackend for CpuBackend {
    fn name(&self) -> &'static str {
        "CPU"
    }

    fn execute(
        &self,
        operation: ComputeOperation,
    ) -> Result<ComputeResult, ComputeError> {
        match operation {
            ComputeOperation::VectorAdd { lhs, rhs } => {
                if lhs.len() != rhs.len() {
                    return Err(ComputeError::VectorLengthMismatch);
                }

                let result = lhs
                    .iter()
                    .zip(rhs.iter())
                    .map(|(a, b)| a + b)
                    .collect();

                Ok(ComputeResult::Vector(result))
            }
        }
    }
}
