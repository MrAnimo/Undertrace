
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ComputeDeviceType {
    DiscreteGpu,
    IntegratedGpu,
    VirtualGpu,
    Cpu,
    Other,
}

impl ComputeDeviceType {
    pub fn is_gpu_accelerator(self) -> bool {
        matches!(
            self,
            Self::DiscreteGpu | Self::IntegratedGpu | Self::VirtualGpu
        )
    }
}

#[derive(Debug, Clone)]
pub struct ComputeCapabilities {
    pub cpu_available: bool,
    pub adapters: Vec<ComputeAdapterCapabilities>,
}

impl ComputeCapabilities {
    pub fn cpu_only() -> Self {
        Self {
            cpu_available: true,
            adapters: Vec::new(),
        }
    }

    pub fn has_gpu(&self) -> bool {
        self.adapters.iter().any(|adapter| {
            adapter.compute_supported
                && adapter.device_type.is_gpu_accelerator()
        })
    }

    pub fn adapter_count(&self) -> usize {
        self.adapters.len()
    }

    pub fn accelerator_adapter_count(&self) -> usize {
        self.adapters
            .iter()
            .filter(|adapter| {
                adapter.compute_supported
                    && adapter.device_type.is_gpu_accelerator()
            })
            .count()
    }
}

#[derive(Debug, Clone)]
pub struct ComputeAdapterCapabilities {
    /// Identidad de este adaptador dentro de Undertrace.
    pub id: String,

    pub name: String,

    /// Identidad física compartida entre APIs cuando está disponible.
    /// Por ejemplo, el PCI bus ID.
    pub physical_device_id: Option<String>,

    pub vendor_id: u32,
    pub device_id: u32,

    pub device_type: ComputeDeviceType,
    pub backend: String,

    pub driver: String,
    pub driver_info: String,

    pub features: String,

    pub max_buffer_size: u64,
    pub max_storage_buffer_binding_size: u64,

    pub max_compute_workgroup_size_x: u32,
    pub max_compute_workgroup_size_y: u32,
    pub max_compute_workgroup_size_z: u32,
    pub max_compute_invocations_per_workgroup: u32,
    pub max_compute_workgroups_per_dimension: u32,

    pub dedicated_vram_bytes: Option<u64>,

    pub compute_supported: bool,
}
