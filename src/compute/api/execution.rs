use super::result::ComputeResult;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ComputeBackendKind {
    Cpu,
    Gpu,
}

#[derive(Debug, Clone)]
pub enum ComputeFallbackReason {
    NoCompatibleAdapter,
    AdapterNotFound {
        adapter_id: String,
    },
    InitializationFailed {
        adapter_id: String,
        reason: String,
    },
    ExecutionFailed {
        adapter_id: String,
        reason: String,
    },
}

#[derive(Debug, Clone)]
pub struct ComputeExecution {
    pub result: ComputeResult,
    pub backend: ComputeBackendKind,
    pub adapter_id: Option<String>,
    pub fallback_reason: Option<ComputeFallbackReason>,
}

impl ComputeExecution {
    pub fn backend_name(&self) -> &'static str {
        match self.backend {
            ComputeBackendKind::Cpu => "CPU",
            ComputeBackendKind::Gpu => "GPU",
        }
    }

    pub fn used_fallback(&self) -> bool {
        self.fallback_reason.is_some()
    }
}
