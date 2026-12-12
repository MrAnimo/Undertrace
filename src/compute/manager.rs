use std::collections::HashMap;

use crate::compute::api::{
    ComputeBackendKind,
    ComputeError,
    ComputeExecution,
    ComputeFallbackReason,
    ComputeOperation,
};

use crate::compute::backend::{
    ComputeBackend,
    cpu::CpuBackend,
    gpu::{
        AdapterRegistry,
        WgpuBackend,
    },
};

use crate::compute::capabilities::{
    ComputeAdapterCapabilities,
    ComputeCapabilities,
    ComputeDeviceType,
};

use crate::compute::policy::ComputePolicy;

pub struct ComputeManager {
    cpu_backend: CpuBackend,
    _registry: AdapterRegistry,
    capabilities: ComputeCapabilities,
    gpu_backends: HashMap<String, WgpuBackend>,
    gpu_initialization_errors: HashMap<String, String>,
}

impl ComputeManager {
    pub fn new() -> Self {
        let registry = AdapterRegistry::discover();
        let capabilities = registry.capabilities();

        let mut gpu_backends = HashMap::new();
        let mut gpu_initialization_errors = HashMap::new();

        for adapter_capabilities in &capabilities.adapters {
            if !is_gpu_eligible(adapter_capabilities) {
                continue;
            }

            let adapter_id = adapter_capabilities.id.clone();

            let Some(adapter) = registry.get_adapter(&adapter_id) else {
                continue;
            };

            match WgpuBackend::from_adapter(adapter) {
                Ok(backend) => {
                    gpu_backends.insert(adapter_id, backend);
                }
                Err(error) => {
                    gpu_initialization_errors.insert(
                        adapter_id,
                        error.to_string(),
                    );
                }
            }
        }

        Self {
            cpu_backend: CpuBackend::new(),
            _registry: registry,
            capabilities,
            gpu_backends,
            gpu_initialization_errors,
        }
    }

    pub fn capabilities(&self) -> &ComputeCapabilities {
        &self.capabilities
    }

    pub fn gpu_backend_count(&self) -> usize {
        self.gpu_backends.len()
    }

    pub fn execute(
        &self,
        operation: ComputeOperation,
        policy: ComputePolicy,
        adapter_id: Option<&str>,
    ) -> Result<ComputeExecution, ComputeError> {
        match policy {
            ComputePolicy::CpuOnly => {
                let result = self.cpu_backend.execute(operation)?;

                Ok(ComputeExecution {
                    result,
                    backend: ComputeBackendKind::Cpu,
                    adapter_id: None,
                    fallback_reason: None,
                })
            }

            ComputePolicy::GpuOnly => {
                let (selected_id, backend) =
                    self.select_gpu_backend(adapter_id)
                        .map_err(fallback_to_error)?;

                let result = backend.execute(operation)?;

                Ok(ComputeExecution {
                    result,
                    backend: ComputeBackendKind::Gpu,
                    adapter_id: Some(selected_id.clone()),
                    fallback_reason: None,
                })
            }

            ComputePolicy::Auto => {
                match self.select_gpu_backend(adapter_id) {
                    Ok((selected_id, backend)) => {
                        match backend.execute(operation.clone()) {
                            Ok(result) => {
                                Ok(ComputeExecution {
                                    result,
                                    backend: ComputeBackendKind::Gpu,
                                    adapter_id: Some(selected_id.clone()),
                                    fallback_reason: None,
                                })
                            }

                            Err(error) => {
                                let fallback_reason =
                                    ComputeFallbackReason::ExecutionFailed {
                                        adapter_id: selected_id.clone(),
                                        reason: error.to_string(),
                                    };

                                let result =
                                    self.cpu_backend.execute(operation)?;

                                Ok(ComputeExecution {
                                    result,
                                    backend: ComputeBackendKind::Cpu,
                                    adapter_id: None,
                                    fallback_reason: Some(fallback_reason),
                                })
                            }
                        }
                    }

                    Err(fallback_reason) => {
                        let result =
                            self.cpu_backend.execute(operation)?;

                        Ok(ComputeExecution {
                            result,
                            backend: ComputeBackendKind::Cpu,
                            adapter_id: None,
                            fallback_reason: Some(fallback_reason),
                        })
                    }
                }
            }
        }
    }

    fn select_gpu_backend(
        &self,
        adapter_id: Option<&str>,
    ) -> Result<(&String, &WgpuBackend), ComputeFallbackReason> {
        if let Some(adapter_id) = adapter_id {
            if let Some(backend) =
                self.gpu_backends.get_key_value(adapter_id)
            {
                return Ok(backend);
            }

            if let Some(reason) =
                self.gpu_initialization_errors.get(adapter_id)
            {
                return Err(
                    ComputeFallbackReason::InitializationFailed {
                        adapter_id: adapter_id.to_string(),
                        reason: reason.clone(),
                    },
                );
            }

            let adapter_exists = self
                .capabilities
                .adapters
                .iter()
                .any(|adapter| adapter.id == adapter_id);

            if !adapter_exists {
                return Err(
                    ComputeFallbackReason::AdapterNotFound {
                        adapter_id: adapter_id.to_string(),
                    },
                );
            }

            return Err(
                ComputeFallbackReason::NoCompatibleAdapter,
            );
        }

        let selected_adapter = self
            .capabilities
            .adapters
            .iter()
            .filter(|adapter| {
                is_gpu_eligible(adapter)
                    && self.gpu_backends.contains_key(&adapter.id)
            })
            .max_by_key(|adapter| {
                adapter_priority(adapter.device_type)
            });

        if let Some(adapter) = selected_adapter {
            if let Some(backend) =
                self.gpu_backends.get_key_value(&adapter.id)
            {
                return Ok(backend);
            }
        }

        if let Some((adapter_id, reason)) =
            self.gpu_initialization_errors.iter().next()
        {
            return Err(
                ComputeFallbackReason::InitializationFailed {
                    adapter_id: adapter_id.clone(),
                    reason: reason.clone(),
                },
            );
        }

        Err(ComputeFallbackReason::NoCompatibleAdapter)
    }
}

fn fallback_to_error(
    reason: ComputeFallbackReason,
) -> ComputeError {
    match reason {
        ComputeFallbackReason::NoCompatibleAdapter => {
            ComputeError::NoGpuBackendAvailable
        }

        ComputeFallbackReason::AdapterNotFound { adapter_id } => {
            ComputeError::AdapterNotFound(adapter_id)
        }

        ComputeFallbackReason::InitializationFailed {
            reason,
            ..
        } => {
            ComputeError::GpuInitialization(reason)
        }

        ComputeFallbackReason::ExecutionFailed {
            reason,
            ..
        } => {
            ComputeError::GpuExecution(reason)
        }
    }
}

fn is_gpu_eligible(
    adapter: &ComputeAdapterCapabilities,
) -> bool {
    adapter.compute_supported
        && adapter.device_type.is_gpu_accelerator()
}

fn adapter_priority(
    device_type: ComputeDeviceType,
) -> u8 {
    match device_type {
        ComputeDeviceType::DiscreteGpu => 3,
        ComputeDeviceType::IntegratedGpu => 2,
        ComputeDeviceType::VirtualGpu => 1,
        ComputeDeviceType::Cpu | ComputeDeviceType::Other => 0,
    }
}
