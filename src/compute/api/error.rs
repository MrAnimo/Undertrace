use thiserror::Error;

#[derive(Debug, Error)]
pub enum ComputeError {
    #[error("Input vectors have different lengths")]
    VectorLengthMismatch,

    #[error("No compatible compute backend is available")]
    NoBackendAvailable,

    #[error("GPU initialization failed: {0}")]
    GpuInitialization(String),

    #[error("GPU execution failed: {0}")]
    GpuExecution(String),

    #[error("Unsupported operation")]
    UnsupportedOperation,

    #[error("GPU adapter not found: {0}")]
    AdapterNotFound(String),

    #[error("No initialized GPU backend is available")]
    NoGpuBackendAvailable,
}
