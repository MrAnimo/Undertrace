pub mod cpu;
pub mod gpu;

use crate::compute::api::{
    ComputeError,
    ComputeOperation,
    ComputeResult,
};

pub trait ComputeBackend {
    fn name(&self) -> &'static str;

    fn execute(
        &self,
        operation: ComputeOperation,
    ) -> Result<ComputeResult, ComputeError>;
}
