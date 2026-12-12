use crate::compute::{
    ComputeCapabilities,
    ComputeExecution,
};

use super::request::ComputeRequestId;

#[derive(Debug, Clone)]
pub enum ComputeRuntimeEvent {
    Initializing,

    Ready {
        capabilities: ComputeCapabilities,
        gpu_backend_count: usize,
    },

    ExecutionCompleted {
        request_id: ComputeRequestId,
        execution: ComputeExecution,
    },

    ExecutionFailed {
        request_id: ComputeRequestId,
        error: String,
    },

    Stopped,
}
