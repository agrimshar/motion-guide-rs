//! Offscreen wgpu renderer: sky, optional shadows and scene into an RGBA8
//! target without sRGB conversion, read back through
//! 256-byte-aligned buffers and packed to RGB24.

use super::scene::{Camera, HEIGHT, Scene, Triangle, WIDTH};
use crate::error::{Code, Error, Result};
use std::{io::Write, sync::mpsc};

pub const SHADER: &str = include_str!("shader.wgsl");
const COLOR: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
const ROW_BYTES: u32 = WIDTH * 4;
/// Readback buffers in flight. Bounds memory: a frame is held until written.
const RING: usize = 3;
const MIN_TRIANGLES: u64 = 4096;
const TRIANGLE_BYTES: u64 = std::mem::size_of::<Triangle>() as u64;

struct Readback {
    buffer: wgpu::Buffer,
    ready: Option<mpsc::Receiver<std::result::Result<(), wgpu::BufferAsyncError>>>,
    /// The submission that fills this buffer, so a write waits for it alone.
    submission: Option<wgpu::SubmissionIndex>,
}

pub struct Renderer {
    device: wgpu::Device,
    queue: wgpu::Queue,
    background: wgpu::RenderPipeline,
    surface: wgpu::RenderPipeline,
    layout: wgpu::BindGroupLayout,
    color: wgpu::Texture,
    color_view: wgpu::TextureView,
    depth_view: wgpu::TextureView,
    sky_uniform: wgpu::Buffer,
    shadow_uniform: wgpu::Buffer,
    triangles: wgpu::Buffer,
    sky_group: wgpu::BindGroup,
    shadow_group: wgpu::BindGroup,
    readbacks: Vec<Readback>,
    /// Packed RGB24 of the frame being written.
    rgb: Vec<u8>,
    pub adapter: String,
}

fn gpu_error(what: &str, error: impl std::fmt::Display) -> Error {
    Error::coded(
        Code::MetalUnavailable,
        format!("Metal unavailable: {what}: {error}"),
    )
}

fn uniform(device: &wgpu::Device) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("camera"),
        size: std::mem::size_of::<Camera>() as u64,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

/// How many triangles to allocate room for when a frame needs `count` and a
/// storage buffer may hold `limit` bytes: the next power of two, but never
/// more than the limit allows, so a scene that fits is not refused for the
/// rounding. None when `count` itself does not fit.
fn triangle_capacity(count: u64, limit: u64) -> Option<u64> {
    let largest = limit / TRIANGLE_BYTES;
    (count <= largest).then(|| count.next_power_of_two().min(largest))
}

fn triangle_buffer(device: &wgpu::Device, capacity: u64) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("triangles"),
        size: capacity * TRIANGLE_BYTES,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

fn bind_group(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    camera: &wgpu::Buffer,
    triangles: &wgpu::Buffer,
) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: camera.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: triangles.as_entire_binding(),
            },
        ],
    })
}

fn target(
    device: &wgpu::Device,
    format: wgpu::TextureFormat,
    usage: wgpu::TextureUsages,
) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d {
            width: WIDTH,
            height: HEIGHT,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage,
        view_formats: &[],
        texture_binding_view_dimension: None,
    })
}

impl Renderer {
    pub fn new() -> Result<Renderer> {
        // Only the Metal backend is compiled in; WGPU_BACKEND may exclude it,
        // which is how the tests make Metal unavailable.
        let instance =
            wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
        let adapter =
            pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default()))
                .map_err(|e| gpu_error("no Metal adapter", e))?;
        let info = adapter.get_info();
        let (device, queue) =
            pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default()))
                .map_err(|e| gpu_error("no Metal device", e))?;

        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("guide"),
            source: wgpu::ShaderSource::Wgsl(SHADER.into()),
        });
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::VERTEX,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Storage { read_only: true },
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
            ],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let pipeline = |vertex: &str, fragment: &str, depth_write: bool| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(vertex),
                layout: Some(&pipeline_layout),
                vertex: wgpu::VertexState {
                    module: &module,
                    entry_point: Some(vertex),
                    compilation_options: Default::default(),
                    buffers: &[],
                },
                primitive: wgpu::PrimitiveState {
                    cull_mode: None,
                    ..Default::default()
                },
                // Reverse depth: the camera writes 0.035 / distance, the clear is 0.
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: DEPTH,
                    depth_write_enabled: Some(depth_write),
                    depth_compare: Some(if depth_write {
                        wgpu::CompareFunction::Greater
                    } else {
                        wgpu::CompareFunction::Always
                    }),
                    stencil: Default::default(),
                    bias: Default::default(),
                }),
                multisample: Default::default(),
                fragment: Some(wgpu::FragmentState {
                    module: &module,
                    entry_point: Some(fragment),
                    compilation_options: Default::default(),
                    targets: &[Some(COLOR.into())],
                }),
                multiview_mask: None,
                cache: None,
            })
        };
        let background = pipeline("background_vertex", "background_pixel", false);
        let surface = pipeline("scene_vertex", "scene_pixel", true);

        let color = target(
            &device,
            COLOR,
            wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        );
        let color_view = color.create_view(&Default::default());
        let depth_view = target(&device, DEPTH, wgpu::TextureUsages::RENDER_ATTACHMENT)
            .create_view(&Default::default());
        let (sky_uniform, shadow_uniform) = (uniform(&device), uniform(&device));
        let triangles = triangle_buffer(&device, MIN_TRIANGLES);
        let readbacks = (0..RING)
            .map(|_| Readback {
                buffer: device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("readback"),
                    size: u64::from(ROW_BYTES) * u64::from(HEIGHT),
                    usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                }),
                ready: None,
                submission: None,
            })
            .collect();
        Ok(Renderer {
            sky_group: bind_group(&device, &layout, &sky_uniform, &triangles),
            shadow_group: bind_group(&device, &layout, &shadow_uniform, &triangles),
            device,
            queue,
            background,
            surface,
            layout,
            color,
            color_view,
            depth_view,
            sky_uniform,
            shadow_uniform,
            triangles,
            readbacks,
            rgb: vec![0; (WIDTH * HEIGHT * 3) as usize],
            adapter: format!("Metal / {}", info.name),
        })
    }

    fn reserve(&mut self, count: u64) -> Result<()> {
        let limit = self.device.limits().max_storage_buffer_binding_size;
        let Some(capacity) = triangle_capacity(count, limit) else {
            return Err(Error::coded(
                Code::SceneTooLarge,
                format!("{count} triangles do not fit the {limit} byte buffer limit"),
            ));
        };
        if count * TRIANGLE_BYTES > self.triangles.size() {
            self.triangles = triangle_buffer(&self.device, capacity);
            self.sky_group = bind_group(
                &self.device,
                &self.layout,
                &self.sky_uniform,
                &self.triangles,
            );
            self.shadow_group = bind_group(
                &self.device,
                &self.layout,
                &self.shadow_uniform,
                &self.triangles,
            );
        }
        Ok(())
    }

    /// Queue one frame's drawing and its copy into readback `slot`.
    pub fn submit(&mut self, scene: &Scene, slot: usize) -> Result<()> {
        self.submit_layer(scene, slot, 0)
    }

    pub fn submit_layer(&mut self, scene: &Scene, slot: usize, layer: u32) -> Result<()> {
        let mut camera = scene
            .camera_uniform()
            .map_err(|reason| Error::coded(Code::InvalidCamera, reason))?;
        camera.settings[0] = layer;
        let shadows = camera.sun[3] > 0.0 && layer == 0;
        let count = scene.triangles.len() as u64;
        self.reserve(count)?;
        self.queue
            .write_buffer(&self.sky_uniform, 0, bytemuck::bytes_of(&camera));
        let mut shadow = camera;
        shadow.settings[1] = 1;
        self.queue
            .write_buffer(&self.shadow_uniform, 0, bytemuck::bytes_of(&shadow));
        if count > 0 {
            self.queue
                .write_buffer(&self.triangles, 0, bytemuck::cast_slice(&scene.triangles));
        }

        let mut encoder = self.device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &self.color_view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(0.0),
                        store: wgpu::StoreOp::Discard,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(&self.background);
            pass.set_bind_group(0, &self.sky_group, &[]);
            pass.draw(0..3, 0..1);
            if count > 0 {
                let vertices = count as u32 * 3;
                pass.set_pipeline(&self.surface);
                if shadows {
                    pass.set_bind_group(0, &self.shadow_group, &[]);
                    pass.draw(0..vertices, 0..1);
                }
                pass.set_bind_group(0, &self.sky_group, &[]);
                pass.draw(0..vertices, 0..1);
            }
        }
        let readback = &mut self.readbacks[slot];
        encoder.copy_texture_to_buffer(
            self.color.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &readback.buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(ROW_BYTES),
                    rows_per_image: Some(HEIGHT),
                },
            },
            wgpu::Extent3d {
                width: WIDTH,
                height: HEIGHT,
                depth_or_array_layers: 1,
            },
        );
        readback.submission = self.queue.submit([encoder.finish()]);
        let (sender, receiver) = mpsc::channel();
        readback
            .buffer
            .slice(..)
            .map_async(wgpu::MapMode::Read, move |result| {
                let _ = sender.send(result);
            });
        readback.ready = Some(receiver);
        Ok(())
    }

    /// Wait for readback `slot` and write its frame as packed RGB24.
    pub fn write(&mut self, slot: usize, out: &mut impl Write) -> Result<()> {
        let ready = self.readbacks[slot]
            .ready
            .take()
            .expect("slot was submitted");
        let submission = self.readbacks[slot].submission.take();
        // Check this slot first: its frame may be done while newer ones still draw.
        loop {
            match ready.try_recv() {
                Ok(result) => {
                    result.map_err(|e| gpu_error("reading the frame", e))?;
                    break;
                }
                Err(mpsc::TryRecvError::Empty) => {
                    self.device
                        .poll(wgpu::PollType::Wait {
                            submission_index: submission.clone(),
                            timeout: None,
                        })
                        .map_err(|e| gpu_error("waiting for the GPU", e))?;
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    return Err(Error::coded(
                        Code::MetalUnavailable,
                        "Metal unavailable: frame readback was lost",
                    ));
                }
            }
        }
        let buffer = &self.readbacks[slot].buffer;
        {
            let mapped = buffer
                .slice(..)
                .get_mapped_range()
                .map_err(|e| gpu_error("reading the frame", e))?;
            pack_rgb(&mapped, &mut self.rgb);
        }
        buffer.unmap();
        out.write_all(&self.rgb)?;
        Ok(())
    }
}

/// Drop the alpha byte of each RGBA pixel.
pub fn pack_rgb(rgba: &[u8], rgb: &mut [u8]) {
    let (pixels, _) = rgba.as_chunks::<4>();
    let (out, _) = rgb.as_chunks_mut::<3>();
    for (src, dst) in pixels.iter().zip(out) {
        dst.copy_from_slice(&src[..3]);
    }
}

pub const RING_SIZE: usize = RING;

#[cfg(test)]
mod tests {
    use super::*;

    // Intent: growing the triangle buffer rounds up but never past the
    // device limit, so a scene that fits is drawn and one that does not is
    // refused as scene.too-large.
    #[test]
    fn triangle_room_rounds_up_but_stays_within_the_buffer_limit() {
        let limit = 1000 * TRIANGLE_BYTES;
        assert_eq!(triangle_capacity(0, limit), Some(1));
        assert_eq!(triangle_capacity(300, limit), Some(512));
        assert_eq!(triangle_capacity(512, limit), Some(512));
        assert_eq!(triangle_capacity(513, limit), Some(1000));
        assert_eq!(triangle_capacity(1000, limit), Some(1000));
        assert_eq!(triangle_capacity(1001, limit), None);
        // 2,097,153 triangles in a 128 MiB binding: rounding to a power of two
        // would be 4,194,304 triangles (176 MiB), so room stops at the limit.
        let binding = 128 * 1024 * 1024;
        assert_eq!(
            triangle_capacity(2_097_153, binding),
            Some(binding / TRIANGLE_BYTES)
        );
    }

    #[test]
    fn rgba_readback_loses_only_alpha() {
        let mut rgb = [0u8; 6];
        pack_rgb(&[1, 2, 3, 255, 4, 5, 6, 0], &mut rgb);
        assert_eq!(rgb, [1, 2, 3, 4, 5, 6]);
    }

    #[test]
    fn rows_meet_the_256_byte_copy_alignment() {
        assert_eq!(ROW_BYTES % 256, 0);
    }
}
