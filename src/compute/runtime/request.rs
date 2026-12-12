use crate::compute::{
    ComputeOperation,
    ComputePolicy,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ComputeRequestId(pub u64);

#[derive(Debug, Clone)]
pub struct ComputeRequest {
    pub id: ComputeRequestId,
    pub operation: ComputeOperation,
    pub policy: ComputePolicy,
    pub adapter_id: Option<String>,
}
