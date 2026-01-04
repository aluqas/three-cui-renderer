use crate::core::HighSample;
use crate::render::types::{RenderContext, RenderLayer};
use futures::executor::block_on;
use std::borrow::Cow;
use std::sync::Mutex;
use wgpu::util::DeviceExt;

/// WGPUを使用したコンピュートシェーダーレイヤー。
pub struct GpuComputeLayer {
    state: Mutex<Option<GpuState>>,
    shader_source: String,
    vertical_super_sampling: u32,
}

struct GpuState {
    device: wgpu::Device,
    queue: wgpu::Queue,
    pipeline: wgpu::ComputePipeline,
    bind_group_layout: wgpu::BindGroupLayout,
}

#[repr(C)]
#[derive(Debug, Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
struct Uniforms {
    time: f32,
    width: f32,
    height: f32,
    _pad: f32,
}

impl GpuComputeLayer {
    pub fn new(shader_source: String, vertical_super_sampling: u32) -> Self {
        Self {
            state: Mutex::new(None),
            shader_source,
            vertical_super_sampling: vertical_super_sampling.max(1),
        }
    }

    fn init_state(&self) -> GpuState {
        block_on(async {
            let instance = wgpu::Instance::default();
            let adapter = instance
                .request_adapter(&wgpu::RequestAdapterOptions::default())
                .await
                .expect("Failed to find an appropriate adapter");

            let (device, queue) = adapter
                .request_device(
                    &wgpu::DeviceDescriptor {
                        label: Some("Compute Device"),
                        required_features: wgpu::Features::empty(),
                        required_limits: wgpu::Limits::downlevel_defaults(),
                        memory_hints: wgpu::MemoryHints::Performance,
                        ..Default::default()
                    },
                    // Argument removed
                )
                .await
                .expect("Failed to create device");

            let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
                label: Some("Compute Shader"),
                source: wgpu::ShaderSource::Wgsl(Cow::Borrowed(&self.shader_source)),
            });

            let bind_group_layout =
                device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                    label: Some("Compute Bind Group Layout"),
                    entries: &[
                        wgpu::BindGroupLayoutEntry {
                            binding: 0,
                            visibility: wgpu::ShaderStages::COMPUTE,
                            ty: wgpu::BindingType::Buffer {
                                ty: wgpu::BufferBindingType::Uniform,
                                has_dynamic_offset: false,
                                min_binding_size: None,
                            },
                            count: None,
                        },
                        wgpu::BindGroupLayoutEntry {
                            binding: 1,
                            visibility: wgpu::ShaderStages::COMPUTE,
                            ty: wgpu::BindingType::Buffer {
                                ty: wgpu::BufferBindingType::Storage { read_only: false },
                                has_dynamic_offset: false,
                                min_binding_size: None,
                            },
                            count: None,
                        },
                    ],
                });

            let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some("Compute Pipeline Layout"),
                bind_group_layouts: &[&bind_group_layout],
                push_constant_ranges: &[],
            });

            let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                label: Some("Compute Pipeline"),
                layout: Some(&pipeline_layout),
                module: &shader,
                entry_point: Some("main"),
                compilation_options: Default::default(),
                cache: None,
            });

            GpuState {
                device,
                queue,
                pipeline,
                bind_group_layout,
            }
        })
    }
}

impl RenderLayer for GpuComputeLayer {
    fn process(&self, ctx: &mut RenderContext) {
        let mut state_guard = self.state.lock().unwrap();
        if state_guard.is_none() {
            *state_guard = Some(self.init_state());
        }
        let state = state_guard.as_ref().unwrap();

        let width = ctx.area.width as u32;
        let height = ctx.area.height as u32 * self.vertical_super_sampling;
        let buffer_size = (width * height * std::mem::size_of::<HighSample>() as u32) as u64;

        if buffer_size == 0 {
            return;
        }

        let uniforms = Uniforms {
            time: ctx.time as f32,
            width: width as f32,
            height: height as f32,
            _pad: 0.0,
        };

        let uniform_buffer = state.device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Uniform Buffer"),
            contents: bytemuck::bytes_of(&uniforms),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let output_buffer = state.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Output Buffer"),
            size: buffer_size,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        });

        let staging_buffer = state.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Staging Buffer"),
            size: buffer_size,
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let bind_group = state.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Compute Bind Group"),
            layout: &state.bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: uniform_buffer.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: output_buffer.as_entire_binding(),
                },
            ],
        });

        let mut encoder = state.device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("Compute Encoder"),
        });

        {
            let mut cpass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                label: Some("Compute Pass"),
                timestamp_writes: None,
            });
            cpass.set_pipeline(&state.pipeline);
            cpass.set_bind_group(0, &bind_group, &[]);
            let x_groups = (width + 15) / 16;
            let y_groups = (height + 15) / 16;
            cpass.dispatch_workgroups(x_groups, y_groups, 1);
        }

        encoder.copy_buffer_to_buffer(&output_buffer, 0, &staging_buffer, 0, buffer_size);
        state.queue.submit(Some(encoder.finish()));

        let buffer_slice = staging_buffer.slice(..);
        let (sender, receiver) = futures::channel::oneshot::channel();
        buffer_slice.map_async(wgpu::MapMode::Read, move |v| sender.send(v).unwrap());

        // Corrected: Use PollType::Wait with fields
        state.device.poll(wgpu::PollType::Wait {
            submission_index: None,
            timeout: None,
        });

        if let Ok(Ok(())) = block_on(receiver) {
            let data = buffer_slice.get_mapped_range();
            let result: &[HighSample] = bytemuck::cast_slice(&data);

            ctx.buffer_width = width as usize;
            ctx.buffer_height = height as usize;
            ctx.working_buffer = result.to_vec();
        }
        staging_buffer.unmap();
    }
}
