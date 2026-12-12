use std::sync::mpsc;

use ::wgpu::util::DeviceExt;

use crate::compute::api::{
    ComputeError,
    ComputeOperation,
    ComputeResult,
};

use super::super::ComputeBackend;

pub struct WgpuBackend {
    device: ::wgpu::Device,
    queue: ::wgpu::Queue,
    adapter_info: ::wgpu::AdapterInfo,
}

impl WgpuBackend {
    pub fn from_adapter(
        adapter: &::wgpu::Adapter,
    ) -> Result<Self, ComputeError> {
        let downlevel = adapter.get_downlevel_capabilities();

        if !downlevel
            .flags
            .contains(::wgpu::DownlevelFlags::COMPUTE_SHADERS)
        {
            return Err(ComputeError::GpuInitialization(
                "Adapter does not support compute shaders".into(),
            ));
        }

        let adapter_info = adapter.get_info();

        let (device, queue) = pollster::block_on(
            adapter.request_device(
                &::wgpu::DeviceDescriptor {
                    label: Some("Undertrace Compute Device"),
                    required_features: ::wgpu::Features::empty(),
                    required_limits: ::wgpu::Limits::downlevel_defaults(),
                    experimental_features: ::wgpu::ExperimentalFeatures::disabled(),
                    memory_hints: ::wgpu::MemoryHints::MemoryUsage,
                    trace: ::wgpu::Trace::Off,
                },
            ),
        )
        .map_err(|error| {
            ComputeError::GpuInitialization(error.to_string())
        })?;

        Ok(Self {
            device,
            queue,
            adapter_info,
        })
    }

    pub fn adapter_info(&self) -> &::wgpu::AdapterInfo {
        &self.adapter_info
    }

    fn execute_vector_add(
        &self,
        lhs: Vec<f32>,
        rhs: Vec<f32>,
    ) -> Result<ComputeResult, ComputeError> {
        if lhs.len() != rhs.len() {
            return Err(ComputeError::VectorLengthMismatch);
        }

        if lhs.is_empty() {
            return Ok(ComputeResult::Vector(Vec::new()));
        }

        let element_count = lhs.len();

        let lhs_bytes = encode_f32(&lhs);
        let rhs_bytes = encode_f32(&rhs);

        let buffer_size = lhs_bytes.len() as u64;

        let lhs_buffer = self.device.create_buffer_init(
            &::wgpu::util::BufferInitDescriptor {
                label: Some("Vector Add LHS"),
                contents: &lhs_bytes,
                usage: ::wgpu::BufferUsages::STORAGE,
            },
        );

        let rhs_buffer = self.device.create_buffer_init(
            &::wgpu::util::BufferInitDescriptor {
                label: Some("Vector Add RHS"),
                contents: &rhs_bytes,
                usage: ::wgpu::BufferUsages::STORAGE,
            },
        );

        let output_buffer = self.device.create_buffer(
            &::wgpu::BufferDescriptor {
                label: Some("Vector Add Output"),
                size: buffer_size,
                usage: ::wgpu::BufferUsages::STORAGE
                    | ::wgpu::BufferUsages::COPY_SRC,
                mapped_at_creation: false,
            },
        );

        let readback_buffer = self.device.create_buffer(
            &::wgpu::BufferDescriptor {
                label: Some("Vector Add Readback"),
                size: buffer_size,
                usage: ::wgpu::BufferUsages::COPY_DST
                    | ::wgpu::BufferUsages::MAP_READ,
                mapped_at_creation: false,
            },
        );

        let shader = self.device.create_shader_module(
            ::wgpu::ShaderModuleDescriptor {
                label: Some("Vector Add Shader"),
                source: ::wgpu::ShaderSource::Wgsl(
                    include_str!("shaders/vector_add.wgsl").into(),
                ),
            },
        );

        let pipeline = self.device.create_compute_pipeline(
            &::wgpu::ComputePipelineDescriptor {
                label: Some("Vector Add Pipeline"),
                layout: None,
                module: &shader,
                entry_point: Some("vector_add"),
                compilation_options: Default::default(),
                cache: None,
            },
        );

        let bind_group_layout = pipeline.get_bind_group_layout(0);

        let bind_group = self.device.create_bind_group(
            &::wgpu::BindGroupDescriptor {
                label: Some("Vector Add Bind Group"),
                layout: &bind_group_layout,
                entries: &[
                    ::wgpu::BindGroupEntry {
                        binding: 0,
                        resource: lhs_buffer.as_entire_binding(),
                    },
                    ::wgpu::BindGroupEntry {
                        binding: 1,
                        resource: rhs_buffer.as_entire_binding(),
                    },
                    ::wgpu::BindGroupEntry {
                        binding: 2,
                        resource: output_buffer.as_entire_binding(),
                    },
                ],
            },
        );

        let mut encoder = self.device.create_command_encoder(
            &::wgpu::CommandEncoderDescriptor {
                label: Some("Vector Add Encoder"),
            },
        );

        {
            let mut pass = encoder.begin_compute_pass(
                &::wgpu::ComputePassDescriptor {
                    label: Some("Vector Add Pass"),
                    timestamp_writes: None,
                },
            );

            pass.set_pipeline(&pipeline);
            pass.set_bind_group(0, &bind_group, &[]);

            let workgroup_count = element_count.div_ceil(64) as u32;

            pass.dispatch_workgroups(workgroup_count, 1, 1);
        }

        encoder.copy_buffer_to_buffer(
            &output_buffer,
            0,
            &readback_buffer,
            0,
            buffer_size,
        );

        self.queue.submit([encoder.finish()]);

        let slice = readback_buffer.slice(..);

        let (sender, receiver) = mpsc::channel();

        slice.map_async(::wgpu::MapMode::Read, move |result| {
            let _ = sender.send(result);
        });

        self.device
            .poll(::wgpu::PollType::wait_indefinitely())
            .map_err(|error| {
                ComputeError::GpuExecution(error.to_string())
            })?;

        receiver
            .recv()
            .map_err(|error| {
                ComputeError::GpuExecution(error.to_string())
            })?
            .map_err(|error| {
                ComputeError::GpuExecution(error.to_string())
            })?;

        let mapped = slice
            .get_mapped_range()
            .map_err(|error| {
                ComputeError::GpuExecution(error.to_string())
            })?;

        let result = decode_f32(&mapped, element_count);

        drop(mapped);
        readback_buffer.unmap();

        Ok(ComputeResult::Vector(result))
    }
}

impl ComputeBackend for WgpuBackend {
    fn name(&self) -> &'static str {
        "wgpu"
    }

    fn execute(
        &self,
        operation: ComputeOperation,
    ) -> Result<ComputeResult, ComputeError> {
        match operation {
            ComputeOperation::VectorAdd { lhs, rhs } => {
                self.execute_vector_add(lhs, rhs)
            }
        }
    }
}

fn encode_f32(values: &[f32]) -> Vec<u8> {
    values
        .iter()
        .flat_map(|value| value.to_ne_bytes())
        .collect()
}

fn decode_f32(bytes: &[u8], count: usize) -> Vec<f32> {
    bytes
        .chunks_exact(4)
        .take(count)
        .map(|chunk| {
            f32::from_ne_bytes([
                chunk[0],
                chunk[1],
                chunk[2],
                chunk[3],
            ])
        })
        .collect()
}
