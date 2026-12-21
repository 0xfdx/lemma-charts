//! Draws a scene on the graphics card.
//!
//! This crate uses `wgpu`, a library that talks to the graphics card. In a
//! browser `wgpu` draws with WebGPU. On a desktop it uses the graphics system
//! of that computer.
//!
//! Browsers with no WebGPU draw with WebGL2. That path is in [`webgl2`]. It
//! is written by hand and does not use `wgpu`, to keep the browser file small.
//!
//! Everything in a scene is a filled rectangle. All rectangles of one frame
//! are sent to the card in one go and drawn with one draw call.

use bytemuck::{Pod, Zeroable};
use chart_core::{Color, Rect, Scene};

pub use wgpu;

#[cfg(target_arch = "wasm32")]
pub mod webgl2;

const SHADER: &str = include_str!("rects.wgsl");

/// Values the drawing program needs for the whole frame.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Globals {
    size: [f32; 2],
    to_linear: f32,
    unused: f32,
}

/// Web colors are stored in a curved form. Some targets want the straight form.
pub(crate) fn web_to_linear(c: f32) -> f64 {
    let c = c as f64;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

/// Draws scenes into any target the graphics card can draw to.
pub struct Renderer {
    device: wgpu::Device,
    queue: wgpu::Queue,
    pipeline: wgpu::RenderPipeline,
    globals: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
    rects: wgpu::Buffer,
    /// How many rectangles fit in `rects` right now.
    capacity: usize,
    /// True when the target converts colors itself, so we must hand it straight colors.
    to_linear: bool,
}

impl Renderer {
    /// `format` is the pixel format of the target this renderer will draw into.
    pub fn new(device: wgpu::Device, queue: wgpu::Queue, format: wgpu::TextureFormat) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("rects"),
            source: wgpu::ShaderSource::Wgsl(SHADER.into()),
        });

        let globals = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("globals"),
            size: size_of::<Globals>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        let bind_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("globals"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("globals"),
            layout: &bind_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: globals.as_entire_binding(),
            }],
        });

        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("rects"),
            bind_group_layouts: &[Some(&bind_layout)],
            immediate_size: 0,
        });

        // One `Rect` is two groups of four numbers: position and size, then color.
        let rect_attributes = wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x4];
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("rects"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs"),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: size_of::<Rect>() as u64,
                    step_mode: wgpu::VertexStepMode::Instance,
                    attributes: &rect_attributes,
                })],
            },
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleStrip,
                ..Default::default()
            },
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });

        let capacity = 4096;
        let rects = Self::make_rect_buffer(&device, capacity);

        Renderer {
            device,
            queue,
            pipeline,
            globals,
            bind_group,
            rects,
            capacity,
            to_linear: format.is_srgb(),
        }
    }

    fn make_rect_buffer(device: &wgpu::Device, capacity: usize) -> wgpu::Buffer {
        device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("rects"),
            size: (capacity * size_of::<Rect>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        })
    }

    pub fn device(&self) -> &wgpu::Device {
        &self.device
    }

    pub fn queue(&self) -> &wgpu::Queue {
        &self.queue
    }

    fn clear_color(&self, c: Color) -> wgpu::Color {
        if self.to_linear {
            wgpu::Color {
                r: web_to_linear(c[0]),
                g: web_to_linear(c[1]),
                b: web_to_linear(c[2]),
                a: c[3] as f64,
            }
        } else {
            wgpu::Color {
                r: c[0] as f64,
                g: c[1] as f64,
                b: c[2] as f64,
                a: c[3] as f64,
            }
        }
    }

    /// Draw `scene` into `target`. `width` and `height` are the size of the target in pixels.
    pub fn draw(&mut self, target: &wgpu::TextureView, width: u32, height: u32, scene: &Scene) {
        let count = scene.rects.len();
        if count > self.capacity {
            // Grow in big steps so this happens rarely.
            self.capacity = count.next_power_of_two();
            self.rects = Self::make_rect_buffer(&self.device, self.capacity);
        }
        let globals = Globals {
            size: [width.max(1) as f32, height.max(1) as f32],
            to_linear: if self.to_linear { 1.0 } else { 0.0 },
            unused: 0.0,
        };
        self.queue
            .write_buffer(&self.globals, 0, bytemuck::bytes_of(&globals));
        if count > 0 {
            self.queue
                .write_buffer(&self.rects, 0, bytemuck::cast_slice(&scene.rects));
        }

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("frame"),
            });
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("frame"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(self.clear_color(scene.background)),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            if count > 0 {
                pass.set_pipeline(&self.pipeline);
                pass.set_bind_group(0, &self.bind_group, &[]);
                pass.set_vertex_buffer(0, self.rects.slice(..(count * size_of::<Rect>()) as u64));
                pass.draw(0..4, 0..count as u32);
            }
        }
        self.queue.submit([encoder.finish()]);
    }
}

/// A renderer tied to something on screen: a canvas in the browser, or a window.
pub struct SurfaceRenderer<'window> {
    surface: wgpu::Surface<'window>,
    config: wgpu::SurfaceConfiguration,
    renderer: Renderer,
    backend: wgpu::Backend,
}

impl<'window> SurfaceRenderer<'window> {
    /// Set up drawing for `surface`. `width` and `height` are in real pixels.
    pub async fn new(
        instance: &wgpu::Instance,
        surface: wgpu::Surface<'window>,
        width: u32,
        height: u32,
    ) -> Result<Self, String> {
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                compatible_surface: Some(&surface),
                ..Default::default()
            })
            .await
            .map_err(|e| format!("no usable graphics adapter: {e}"))?;

        // Ask only for what a small graphics card can do, so the same code runs everywhere.
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                label: Some("lemma-charts"),
                required_limits: wgpu::Limits::downlevel_webgl2_defaults()
                    .using_resolution(adapter.limits()),
                ..Default::default()
            })
            .await
            .map_err(|e| format!("could not open the graphics device: {e}"))?;

        let config = surface
            .get_default_config(&adapter, width.max(1), height.max(1))
            .ok_or("this surface does not work with the graphics adapter")?;
        surface.configure(&device, &config);

        let renderer = Renderer::new(device, queue, config.format);
        Ok(SurfaceRenderer {
            surface,
            config,
            renderer,
            backend: adapter.get_info().backend,
        })
    }

    /// Name of the graphics system in use, for example "WebGPU" or "WebGL".
    pub fn backend_name(&self) -> &'static str {
        match self.backend {
            wgpu::Backend::BrowserWebGpu => "WebGPU",
            wgpu::Backend::Gl => "WebGL",
            wgpu::Backend::Metal => "Metal",
            wgpu::Backend::Vulkan => "Vulkan",
            wgpu::Backend::Dx12 => "DirectX 12",
            _ => "other",
        }
    }

    /// The drawing area changed size. Sizes are in real pixels.
    pub fn resize(&mut self, width: u32, height: u32) {
        let (width, height) = (width.max(1), height.max(1));
        if width != self.config.width || height != self.config.height {
            self.config.width = width;
            self.config.height = height;
            self.surface.configure(self.renderer.device(), &self.config);
        }
    }

    /// Draw `scene` and show it. Returns false if this frame had to be skipped.
    pub fn render(&mut self, scene: &Scene) -> bool {
        let frame = match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(frame)
            | wgpu::CurrentSurfaceTexture::Suboptimal(frame) => frame,
            wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                // The surface must be set up again. The next frame will work.
                self.surface.configure(self.renderer.device(), &self.config);
                return false;
            }
            _ => return false,
        };
        let view = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        self.renderer
            .draw(&view, self.config.width, self.config.height, scene);
        self.renderer.queue().present(frame);
        true
    }
}

/// Drawing into memory instead of onto a screen. This is used for picture
/// tests. It is not built for the browser.
#[cfg(not(target_arch = "wasm32"))]
pub mod offscreen {
    use super::*;

    const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

    /// Open the graphics card of this computer, without a window.
    pub async fn open_device() -> Result<(wgpu::Device, wgpu::Queue, String), String> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions::default())
            .await
            .map_err(|e| format!("no usable graphics adapter: {e}"))?;
        let info = adapter.get_info();
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor::default())
            .await
            .map_err(|e| format!("could not open the graphics device: {e}"))?;
        Ok((device, queue, format!("{} ({:?})", info.name, info.backend)))
    }

    /// Draws scenes into memory.
    pub struct Offscreen {
        renderer: Renderer,
    }

    impl Offscreen {
        pub fn new(device: wgpu::Device, queue: wgpu::Queue) -> Self {
            Offscreen {
                renderer: Renderer::new(device, queue, FORMAT),
            }
        }

        /// Draw `scene` and return the picture as rows of red, green, blue,
        /// opacity bytes. The result holds `width * height * 4` bytes.
        pub fn render(
            &mut self,
            scene: &Scene,
            width: u32,
            height: u32,
        ) -> Result<Vec<u8>, String> {
            let device = self.renderer.device().clone();
            let texture = device.create_texture(&wgpu::TextureDescriptor {
                label: Some("offscreen"),
                size: wgpu::Extent3d {
                    width,
                    height,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: FORMAT,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
                view_formats: &[],
            });
            let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
            self.renderer.draw(&view, width, height, scene);

            // The card wants each row of the copy to be a multiple of 256 bytes long.
            let row = width as usize * 4;
            let padded_row = row.div_ceil(256) * 256;
            let buffer = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("offscreen copy"),
                size: (padded_row * height as usize) as u64,
                usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
                mapped_at_creation: false,
            });
            let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("copy"),
            });
            encoder.copy_texture_to_buffer(
                wgpu::TexelCopyTextureInfo {
                    texture: &texture,
                    mip_level: 0,
                    origin: wgpu::Origin3d::ZERO,
                    aspect: wgpu::TextureAspect::All,
                },
                wgpu::TexelCopyBufferInfo {
                    buffer: &buffer,
                    layout: wgpu::TexelCopyBufferLayout {
                        offset: 0,
                        bytes_per_row: Some(padded_row as u32),
                        rows_per_image: Some(height),
                    },
                },
                wgpu::Extent3d {
                    width,
                    height,
                    depth_or_array_layers: 1,
                },
            );
            self.renderer.queue().submit([encoder.finish()]);

            buffer.map_async(wgpu::MapMode::Read, .., |_| {});
            device
                .poll(wgpu::PollType::wait_indefinitely())
                .map_err(|e| format!("waiting for the card failed: {e}"))?;
            let mapped = buffer
                .get_mapped_range(..)
                .map_err(|e| format!("could not read the picture back: {e}"))?;

            let mut pixels = Vec::with_capacity(row * height as usize);
            for y in 0..height as usize {
                pixels.extend_from_slice(&mapped[y * padded_row..y * padded_row + row]);
            }
            Ok(pixels)
        }
    }
}
