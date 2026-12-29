//! Native Vulkan execution of the same transfer and film shaders as the web renderer.
use std::cell::OnceCell;
use std::sync::{mpsc, Arc, OnceLock};

use horizon_optics::{catalog, Params};
use wgpu::util::{DeviceExt, TextureDataOrder};
use wgpu::BindingResource::TextureView as input;
use wgpu::{
    BindingResource, Extent3d, TextureFormat as Format, TextureUsages as Usage, TextureView,
};
use winit::window::Window;

use crate::Result;

const TILE: u32 = 8;
const RAY: Format = Format::Rgba32Float;
const HDR: Format = Format::Rgba16Float;
const UNIFORM_SIZE: u64 = size_of::<Params>() as u64;

pub(crate) struct Renderer {
    device: wgpu::Device,
    queue: wgpu::Queue,
    adapter: String,
    failure: Arc<OnceLock<String>>,
    display: Option<Display>,
    format: Format,
    transfer: wgpu::ComputePipeline,
    shade: wgpu::RenderPipeline,
    reduce: wgpu::RenderPipeline,
    resolve: wgpu::RenderPipeline,
    uniform: wgpu::Buffer,
    stars: TextureView,
    size: Extent3d,
    targets: OnceCell<Targets>,
    previous: Option<Params>,
    pending: [Option<wgpu::SubmissionIndex>; 2],
}

struct Display {
    surface: wgpu::Surface<'static>,
    window: Arc<Window>,
    config: wgpu::SurfaceConfiguration,
}

struct Targets {
    transfer: wgpu::BindGroup,
    shade: wgpu::BindGroup,
    scene: TextureView,
    direct: wgpu::BindGroup,
    glare: OnceCell<Pyramid>,
    offscreen: OnceCell<TextureView>,
}

struct Pyramid {
    levels: [TextureView; 4],
    sources: [wgpu::BindGroup; 4],
    resolve: wgpu::BindGroup,
}

impl Display {
    fn new(
        window: Arc<Window>,
        surface: wgpu::Surface<'static>,
        adapter: &wgpu::Adapter,
    ) -> Result<Self> {
        let caps = surface.get_capabilities(adapter);
        // resolve() already encodes sRGB. Prefer a UNORM swapchain, or request
        // its linear view explicitly if the compositor only offers sRGB.
        let can_reinterpret = adapter
            .get_downlevel_capabilities()
            .flags
            .contains(wgpu::DownlevelFlags::SURFACE_VIEW_FORMATS);
        let format = caps
            .formats
            .into_iter()
            .filter(|f| {
                matches!(
                    f.remove_srgb_suffix(),
                    Format::Bgra8Unorm | Format::Rgba8Unorm
                ) && (!f.is_srgb() || can_reinterpret)
            })
            .min_by_key(|f| f.is_srgb())
            .ok_or("Vulkan surface has no usable RGBA8 or BGRA8 view")?;
        let mut view_formats = Vec::new();
        if format.is_srgb() {
            view_formats.push(format.remove_srgb_suffix());
        }
        Ok(Self {
            surface,
            window,
            config: wgpu::SurfaceConfiguration {
                usage: Usage::RENDER_ATTACHMENT,
                format,
                view_formats,
                // Configure on acquisition, after the initial vsync choice and
                // once per resize burst, never for a minimized window.
                width: 0,
                height: 0,
                present_mode: wgpu::PresentMode::AutoNoVsync,
                desired_maximum_frame_latency: 2,
                alpha_mode: wgpu::CompositeAlphaMode::Auto,
            },
        })
    }

    fn acquire(&mut self, device: &wgpu::Device, size: Extent3d) -> Result<wgpu::SurfaceTexture> {
        if self.config.width != size.width || self.config.height != size.height {
            self.config.width = size.width;
            self.config.height = size.height;
            self.surface.configure(device, &self.config);
        }
        match self.surface.get_current_texture() {
            Ok(frame) => Ok(frame),
            Err(wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated) => {
                self.surface.configure(device, &self.config);
                Ok(self.surface.get_current_texture()?)
            }
            Err(e) => Err(e.into()),
        }
    }
}

fn pitch(width: u32) -> u32 {
    (4 * width).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT)
}

fn extent(limits: &wgpu::Limits, width: u32, height: u32) -> Result<Extent3d> {
    let edge = width.max(height);
    if width == 0
        || height == 0
        || edge > limits.max_texture_dimension_2d
        || edge.div_ceil(TILE) > limits.max_compute_workgroups_per_dimension
        || u64::from(pitch(width)) * u64::from(height) > limits.max_buffer_size
    {
        return Err(
            format!("Unsupported Vulkan render or capture size: {width} × {height}").into(),
        );
    }
    Ok(Extent3d {
        width,
        height,
        depth_or_array_layers: 1,
    })
}

fn render_pipeline(
    device: &wgpu::Device,
    shader: &wgpu::ShaderModule,
    entry: &str,
    inputs: usize,
    format: Format,
) -> wgpu::RenderPipeline {
    // The transfer maps are loaded by integer coordinates. Do not require
    // optional float32 filtering support, even for the high quality path.
    let bindings: [_; 6] = std::array::from_fn(|i| wgpu::BindGroupLayoutEntry {
        binding: i as u32,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty: if i == 0 {
            wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: wgpu::BufferSize::new(UNIFORM_SIZE),
            }
        } else {
            wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Float { filterable: false },
                view_dimension: wgpu::TextureViewDimension::D2,
                multisampled: false,
            }
        },
        count: None,
    });
    let group = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some(entry),
        entries: &bindings[..=inputs],
    });
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: Some(entry),
        bind_group_layouts: &[&group],
        push_constant_ranges: &[],
    });
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some(entry),
        layout: Some(&layout),
        vertex: wgpu::VertexState {
            module: shader,
            entry_point: Some("vertex"),
            compilation_options: Default::default(),
            buffers: &[],
        },
        primitive: Default::default(),
        depth_stencil: None,
        multisample: Default::default(),
        fragment: Some(wgpu::FragmentState {
            module: shader,
            entry_point: Some(entry),
            compilation_options: Default::default(),
            targets: &[Some(format.into())],
        }),
        multiview: None,
        cache: None,
    })
}

fn render(
    encoder: &mut wgpu::CommandEncoder,
    pipeline: &wgpu::RenderPipeline,
    group: &wgpu::BindGroup,
    view: &TextureView,
) {
    let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view,
            depth_slice: None,
            resolve_target: None,
            ops: wgpu::Operations {
                load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                store: wgpu::StoreOp::Store,
            },
        })],
        ..Default::default()
    });
    pass.set_pipeline(pipeline);
    pass.set_bind_group(0, group, &[]);
    pass.draw(0..3, 0..1);
}

// A plane map stores geometric crossings and delays, so a new emission
// time only requires relighting. A volume map includes the emission itself.
fn same_transfer(a: &Params, b: &Params) -> bool {
    a.view.truncate() == b.view.truncate()
        && a.hole == b.hole
        && a.look == b.look
        && a.lens == b.lens
        && a.disk.x == b.disk.x
        && a.disk.y == b.disk.y
        && a.disk.w == b.disk.w
        && a.fx.y == b.fx.y
        && a.fx.z == b.fx.z
        && a.fx.w == b.fx.w
        && (a.disk.w <= 2.5 || (a.view.w == b.view.w && a.plasma == b.plasma))
}

impl Renderer {
    pub async fn new(window: Option<Arc<Window>>, width: u32, height: u32) -> Result<Self> {
        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
            backends: wgpu::Backends::VULKAN,
            ..Default::default()
        });
        let surface = window
            .as_ref()
            .map(|w| instance.create_surface(Arc::clone(w)))
            .transpose()?;
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                compatible_surface: surface.as_ref(),
                force_fallback_adapter: false,
            })
            .await
            .map_err(|e| format!("No compatible Vulkan adapter: {e}"))?;
        let name = adapter.get_info().name;
        let limits = adapter.limits();
        let required_limits = wgpu::Limits {
            max_texture_dimension_2d: limits.max_texture_dimension_2d,
            max_storage_textures_per_shader_stage: 2,
            max_sampled_textures_per_shader_stage: 5,
            max_compute_invocations_per_workgroup: TILE * TILE,
            max_compute_workgroup_size_x: TILE,
            max_compute_workgroup_size_y: TILE,
            max_compute_workgroup_size_z: 1,
            ..wgpu::Limits::downlevel_defaults().using_alignment(limits.clone())
        };
        let usages = |format| adapter.get_texture_format_features(format).allowed_usages;
        if !adapter
            .get_downlevel_capabilities()
            .flags
            .contains(wgpu::DownlevelFlags::COMPUTE_SHADERS)
            || !required_limits.check_limits(&limits)
            || limits.max_texture_dimension_2d < catalog::WIDTH.max(catalog::HEIGHT)
            || !usages(RAY).contains(Usage::STORAGE_BINDING | Usage::TEXTURE_BINDING)
            || !usages(HDR).contains(Usage::RENDER_ATTACHMENT | Usage::TEXTURE_BINDING)
        {
            return Err(format!(
                "{name} does not support the 8×8 Vulkan transfer and HDR pipeline"
            )
            .into());
        }
        let size = extent(&required_limits, width, height)?;
        let display = window
            .zip(surface)
            .map(|(w, s)| Display::new(w, s, &adapter))
            .transpose()?;
        let format = display
            .as_ref()
            .map_or(Format::Rgba8Unorm, |d| d.config.format.remove_srgb_suffix());
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                label: Some("HORIZON TITAN"),
                required_limits,
                ..Default::default()
            })
            .await?;
        let failure = Arc::new(OnceLock::new());
        let errors = Arc::clone(&failure);
        device.on_uncaptured_error(Box::new(move |e| {
            let _ = errors.set(e.to_string());
        }));
        let lost = Arc::clone(&failure);
        device.set_device_lost_callback(move |reason, detail| {
            let _ = lost.set(format!("Vulkan device lost ({reason:?}): {detail}"));
        });

        device.push_error_scope(wgpu::ErrorFilter::Validation);
        let transfer = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("Kerr transfer"),
            layout: None,
            module: &device
                .create_shader_module(wgpu::include_wgsl!("../../web/src/transfer.wgsl")),
            entry_point: Some("transfer_compute"),
            compilation_options: Default::default(),
            cache: None,
        });
        let shader = device.create_shader_module(wgpu::include_wgsl!("../../web/src/horizon.wgsl"));
        let shade = render_pipeline(&device, &shader, "shade", 3, HDR);
        let reduce = render_pipeline(&device, &shader, "reduce", 1, HDR);
        let resolve = render_pipeline(&device, &shader, "resolve", 5, format);
        if let Some(e) = device.pop_error_scope().await {
            return Err(format!("Vulkan optics pipeline: {e}").into());
        }
        let uniform = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Camera and plasma"),
            size: UNIFORM_SIZE,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let stars = device
            .create_texture_with_data(
                &queue,
                &wgpu::TextureDescriptor {
                    label: Some("HYG star catalog"),
                    size: Extent3d {
                        width: catalog::WIDTH,
                        height: catalog::HEIGHT,
                        depth_or_array_layers: 1,
                    },
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format: Format::Rgba8Unorm,
                    usage: Usage::TEXTURE_BINDING,
                    view_formats: &[],
                },
                TextureDataOrder::LayerMajor,
                catalog::pixels(),
            )
            .create_view(&Default::default());
        let renderer = Self {
            device,
            queue,
            adapter: name,
            failure,
            display,
            format,
            transfer,
            shade,
            reduce,
            resolve,
            uniform,
            stars,
            size,
            targets: OnceCell::new(),
            previous: None,
            pending: [None, None],
        };
        renderer.check()?;
        Ok(renderer)
    }

    pub fn adapter(&self) -> &str {
        &self.adapter
    }

    fn check(&self) -> Result<()> {
        if let Some(error) = self.failure.get() {
            return Err(error.clone().into());
        }
        Ok(())
    }

    pub fn wait(&self) -> Result<()> {
        self.device.poll(wgpu::PollType::Wait)?;
        self.check()
    }

    pub fn set_vsync(&mut self, vsync: bool) -> Result<()> {
        let display = self.display.as_mut().ok_or("Vsync requires a window")?;
        let mode = if vsync {
            wgpu::PresentMode::Fifo
        } else {
            wgpu::PresentMode::AutoNoVsync
        };
        if display.config.present_mode != mode {
            display.config.present_mode = mode;
            display.config.width = 0;
        }
        self.check()
    }

    pub fn resize(&mut self, width: u32, height: u32) -> Result<()> {
        if self.size.width == width && self.size.height == height {
            return Ok(());
        }
        let size = extent(&self.device.limits(), width, height)?;
        // Release the large old maps before allocating the next set, including
        // for headless jobs that have no implicit swapchain synchronization.
        if self.targets.get().is_some() {
            self.wait()?;
            self.pending = [None, None];
            self.targets = OnceCell::new();
            self.previous = None;
        }
        self.size = size;
        Ok(())
    }

    fn texture(&self, size: Extent3d, format: Format, usage: Usage) -> TextureView {
        self.device
            .create_texture(&wgpu::TextureDescriptor {
                label: Some("Titan target"),
                size,
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage,
                view_formats: &[],
            })
            .create_view(&Default::default())
    }

    fn bind<const N: usize>(
        &self,
        layout: &wgpu::BindGroupLayout,
        resources: [BindingResource<'_>; N],
    ) -> wgpu::BindGroup {
        let mut binding = 0;
        let entries = resources.map(|resource| {
            let entry = wgpu::BindGroupEntry { binding, resource };
            binding += 1;
            entry
        });
        self.device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout,
            entries: &entries,
        })
    }

    fn film(&self, scene: &TextureView, [a, b, c, d]: [&TextureView; 4]) -> wgpu::BindGroup {
        self.bind(
            &self.resolve.get_bind_group_layout(0),
            [
                self.uniform.as_entire_binding(),
                input(scene),
                input(a),
                input(b),
                input(c),
                input(d),
            ],
        )
    }

    fn hdr(&self, size: Extent3d) -> TextureView {
        self.texture(size, HDR, Usage::RENDER_ATTACHMENT | Usage::TEXTURE_BINDING)
    }

    fn targets(&self) -> &Targets {
        self.targets.get_or_init(|| {
            let ray = || {
                self.texture(
                    self.size,
                    RAY,
                    Usage::STORAGE_BINDING | Usage::TEXTURE_BINDING,
                )
            };
            let (hit, back) = (ray(), ray());
            let scene = self.hdr(self.size);
            let uniform = || self.uniform.as_entire_binding();
            Targets {
                transfer: self.bind(
                    &self.transfer.get_bind_group_layout(0),
                    [uniform(), input(&hit), input(&back)],
                ),
                shade: self.bind(
                    &self.shade.get_bind_group_layout(0),
                    [uniform(), input(&hit), input(&back), input(&self.stars)],
                ),
                // The direct resolve skips the four glare reads.
                direct: self.film(&scene, [&scene; 4]),
                scene,
                glare: OnceCell::new(),
                offscreen: OnceCell::new(),
            }
        })
    }

    fn offscreen<'a>(&self, targets: &'a Targets) -> &'a TextureView {
        targets.offscreen.get_or_init(|| {
            self.texture(
                self.size,
                self.format,
                Usage::RENDER_ATTACHMENT | Usage::COPY_SRC,
            )
        })
    }

    fn glare<'a>(&self, targets: &'a Targets, p: &Params) -> Option<&'a Pyramid> {
        if p.fx.x > 0.5 || p.fx.y < 0.5 {
            return None;
        }
        Some(targets.glare.get_or_init(|| {
            let mut size = self.size;
            let levels = std::array::from_fn(|_| {
                size.width = size.width.div_ceil(2);
                size.height = size.height.div_ceil(2);
                self.hdr(size)
            });
            let layout = self.reduce.get_bind_group_layout(0);
            let scene = &targets.scene;
            let sources = [scene, &levels[0], &levels[1], &levels[2]]
                .map(|view| self.bind(&layout, [self.uniform.as_entire_binding(), input(view)]));
            let resolve = self.film(scene, levels.each_ref());
            Pyramid {
                levels,
                sources,
                resolve,
            }
        }))
    }

    pub fn draw(&mut self, p: &Params) -> Result<()> {
        self.check()?;
        let size = self.size;
        if p.view.x != size.width as f32 || p.view.y != size.height as f32 {
            return Err("Camera dimensions do not match the Vulkan targets".into());
        }
        // Keep two submissions in flight, even offscreen where acquisition
        // would otherwise never throttle command buffers or uniform uploads.
        if let Some(oldest) = self.pending[0].take() {
            self.device
                .poll(wgpu::PollType::WaitForSubmissionIndex(oldest))?;
            self.check()?;
        }
        let frame = self
            .display
            .as_mut()
            .map(|d| d.acquire(&self.device, size))
            .transpose()?;
        let present = frame.as_ref().map(|f| {
            f.texture.create_view(&wgpu::TextureViewDescriptor {
                format: Some(self.format),
                ..Default::default()
            })
        });
        let targets = self.targets();
        let output = present.as_ref().unwrap_or_else(|| self.offscreen(targets));
        let glare = self.glare(targets, p);
        self.check()?;
        self.queue
            .write_buffer(&self.uniform, 0, bytemuck::bytes_of(p));
        let mut encoder = self.device.create_command_encoder(&Default::default());
        if self
            .previous
            .as_ref()
            .is_none_or(|old| !same_transfer(old, p))
        {
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor {
                label: Some("Kerr transfer"),
                timestamp_writes: None,
            });
            pass.set_pipeline(&self.transfer);
            pass.set_bind_group(0, &targets.transfer, &[]);
            pass.dispatch_workgroups(size.width.div_ceil(TILE), size.height.div_ceil(TILE), 1);
        }
        render(&mut encoder, &self.shade, &targets.shade, &targets.scene);
        let resolve = if let Some(pyramid) = glare {
            for (source, level) in pyramid.sources.iter().zip(&pyramid.levels) {
                render(&mut encoder, &self.reduce, source, level);
            }
            &pyramid.resolve
        } else {
            &targets.direct
        };
        render(&mut encoder, &self.resolve, resolve, output);
        let submitted = self.queue.submit([encoder.finish()]);
        self.pending = [self.pending[1].take(), Some(submitted)];
        self.check()?;
        if let (Some(display), Some(frame)) = (&self.display, frame) {
            display.window.pre_present_notify();
            frame.present();
        }
        self.previous = Some(*p);
        self.check()
    }

    pub fn pixels(&self) -> Result<Vec<u8>> {
        self.check()?;
        let p = self
            .previous
            .as_ref()
            .ok_or("No rendered frame to capture")?;
        let targets = self.targets();
        let source = self.offscreen(targets);
        let mut encoder = self.device.create_command_encoder(&Default::default());
        if self.display.is_some() {
            // The compositor already owns the presented image. Replay just
            // its final film pass from retained HDR, never a per-frame blit.
            let resolve = self
                .glare(targets, p)
                .map_or(&targets.direct, |g| &g.resolve);
            render(&mut encoder, &self.resolve, resolve, source);
        }
        let stride = pitch(self.size.width);
        let readback = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Titan capture"),
            size: u64::from(stride) * u64::from(self.size.height),
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        self.check()?;
        encoder.copy_texture_to_buffer(
            source.texture().as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &readback,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(stride),
                    rows_per_image: None,
                },
            },
            self.size,
        );
        self.queue.submit([encoder.finish()]);
        self.check()?;
        let slice = readback.slice(..);
        let (tx, rx) = mpsc::channel();
        slice.map_async(wgpu::MapMode::Read, move |result| {
            let _ = tx.send(result);
        });
        self.wait()?;
        rx.recv()??;
        let mapped = slice.get_mapped_range();
        let row = self.size.width as usize * 4;
        let mut rgba = Vec::with_capacity(row * self.size.height as usize);
        for line in mapped.chunks_exact(stride as usize) {
            rgba.extend_from_slice(&line[..row]);
        }
        drop(mapped);
        readback.unmap();
        if self.format == Format::Bgra8Unorm {
            for pixel in rgba.as_chunks_mut::<4>().0 {
                pixel.swap(0, 2);
            }
        }
        Ok(rgba)
    }
}
