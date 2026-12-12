use crate::compute::capabilities::{
    ComputeAdapterCapabilities,
    ComputeCapabilities,
    ComputeDeviceType,
};

struct RegisteredAdapter {
    capabilities: ComputeAdapterCapabilities,
    adapter: ::wgpu::Adapter,
}

pub struct AdapterRegistry {
    // Conservamos la instancia durante toda la vida del registro.
    _instance: ::wgpu::Instance,
    adapters: Vec<RegisteredAdapter>,
}

impl AdapterRegistry {
    pub fn discover() -> Self {
        let instance = ::wgpu::Instance::new(
            ::wgpu::InstanceDescriptor::new_without_display_handle(),
        );

        let adapters = pollster::block_on(
            instance.enumerate_adapters(::wgpu::Backends::all()),
        );

        let adapters = adapters
            .into_iter()
            .enumerate()
            .map(|(index, adapter)| {
                let capabilities =
                    adapter_capabilities(&adapter, index);

                RegisteredAdapter {
                    capabilities,
                    adapter,
                }
            })
            .collect();

        Self {
            _instance: instance,
            adapters,
        }
    }

    pub fn capabilities(&self) -> ComputeCapabilities {
        ComputeCapabilities {
            cpu_available: true,
            adapters: self
                .adapters
                .iter()
                .map(|registered| registered.capabilities.clone())
                .collect(),
        }
    }

    pub fn get_adapter(
        &self,
        id: &str,
    ) -> Option<&::wgpu::Adapter> {
        self.adapters
            .iter()
            .find(|registered| registered.capabilities.id == id)
            .map(|registered| &registered.adapter)
    }

    pub fn get_adapter_capabilities(
        &self,
        id: &str,
    ) -> Option<&ComputeAdapterCapabilities> {
        self.adapters
            .iter()
            .find(|registered| registered.capabilities.id == id)
            .map(|registered| &registered.capabilities)
    }
}

pub fn discover_capabilities() -> ComputeCapabilities {
    AdapterRegistry::discover().capabilities()
}

fn adapter_capabilities(
    adapter: &::wgpu::Adapter,
    index: usize,
) -> ComputeAdapterCapabilities {
    let info = adapter.get_info();
    let features = adapter.features();
    let limits = adapter.limits();
    let downlevel = adapter.get_downlevel_capabilities();

    let pci_bus_id = info.device_pci_bus_id.clone();

    let physical_device_id = if pci_bus_id.is_empty() {
        None
    } else {
        Some(pci_bus_id.clone())
    };

    let id = match &physical_device_id {
        Some(pci_id) => {
            format!("{:?}:{pci_id}", info.backend)
        }
        None => {
            format!(
                "{:?}:{:04x}:{:04x}:{}:{index}",
                info.backend,
                info.vendor,
                info.device,
                info.name,
            )
        }
    };

    let device_type = match info.device_type {
        ::wgpu::DeviceType::DiscreteGpu => {
            ComputeDeviceType::DiscreteGpu
        }
        ::wgpu::DeviceType::IntegratedGpu => {
            ComputeDeviceType::IntegratedGpu
        }
        ::wgpu::DeviceType::VirtualGpu => {
            ComputeDeviceType::VirtualGpu
        }
        ::wgpu::DeviceType::Cpu => {
            ComputeDeviceType::Cpu
        }
        ::wgpu::DeviceType::Other => {
            ComputeDeviceType::Other
        }
    };

    let compute_supported = downlevel
        .flags
        .contains(::wgpu::DownlevelFlags::COMPUTE_SHADERS);

    ComputeAdapterCapabilities {
        id,
        name: info.name,
        physical_device_id,
        vendor_id: info.vendor,
        device_id: info.device,
        device_type,
        backend: format!("{:?}", info.backend),
        driver: info.driver,
        driver_info: info.driver_info,
        features: format!("{:?}", features),
        max_buffer_size: limits.max_buffer_size,
        max_storage_buffer_binding_size:
            limits.max_storage_buffer_binding_size,
        max_compute_workgroup_size_x:
            limits.max_compute_workgroup_size_x,
        max_compute_workgroup_size_y:
            limits.max_compute_workgroup_size_y,
        max_compute_workgroup_size_z:
            limits.max_compute_workgroup_size_z,
        max_compute_invocations_per_workgroup:
            limits.max_compute_invocations_per_workgroup,
        max_compute_workgroups_per_dimension:
            limits.max_compute_workgroups_per_dimension,
        dedicated_vram_bytes: None,
        compute_supported,
    }
}
