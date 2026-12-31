mod post;
mod timing;
pub(crate) use timing::Sink;

use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, OnceLock, Weak,
};

use horizon_optics::{catalog, Params};
use js_sys::{Function, Object, Promise, Reflect};
use wasm_bindgen::{closure::Closure, JsCast, JsValue};
use wasm_bindgen_futures::{spawn_local, JsFuture};
use web_sys::{Event, EventTarget, HtmlCanvasElement, UrlSearchParams, WebGl2RenderingContext};
use wgpu::util::{DeviceExt, TextureDataOrder};
use wgpu::{self as gpu, BindingResource, TextureFormat, TextureUsages, TextureView};

const HISTORY: TextureFormat = TextureFormat::Rgba16Float;
const UNIFORM_SIZE: u64 = size_of::<Params>() as u64;
const TILE: u32 = 8;

pub struct Renderer {
    surface: gpu::Surface<'static>,
    config: gpu::SurfaceConfiguration,
    device: gpu::Device,
    queue: gpu::Queue,
    gl: Option<WebGl2RenderingContext>,
    timer: std::cell::OnceCell<Option<timing::Timer>>,
    failure: Arc<OnceLock<String>>,
    _events: DeviceEvents,
    software_busy: Option<Arc<AtomicBool>>,
    software_resolve: Option<gpu::Buffer>,
    max_dimension: u32,
    uniform: gpu::Buffer,
    stars: TextureView,
    map: Transfer,
    shade: Option<Kernel>,
    accumulate: Kernel,
    reduce: Kernel,
    resolve: Kernel,
    targets: Option<Targets>,
    previous: Option<Params>,
    samples: usize,
}

struct Kernel<P = gpu::RenderPipeline> {
    layout: gpu::BindGroupLayout,
    pipeline: P,
}

enum Transfer {
    Compute(Kernel<gpu::ComputePipeline>),
    Fragment {
        kernel: Kernel,
        format: TextureFormat,
    },
}

struct Targets {
    rays: [TextureView; 2],
    map_group: gpu::BindGroup,
    shade_group: gpu::BindGroup,
    post: post::Buffers,
}

fn fail(weak: &Weak<OnceLock<String>>, message: String) {
    if weak
        .upgrade()
        .is_some_and(|state| state.set(message).is_ok())
    {
        // Errors can arrive inside draw(). Never re-enter a borrowed controller,
        // and never wake it for a renderer it has already replaced.
        let weak = weak.clone();
        spawn_local(async move {
            if weak.upgrade().is_some() {
                crate::controller::request_frame();
            }
        });
    }
}

struct DeviceEvents {
    target: EventTarget,
    kind: &'static str,
    callback: Closure<dyn Fn(Event)>,
}

impl DeviceEvents {
    fn listen(
        target: EventTarget,
        kind: &'static str,
        failure: Weak<OnceLock<String>>,
    ) -> Result<Self, String> {
        let callback = Closure::<dyn Fn(Event)>::new(move |event: Event| {
            let message = if kind == "webglcontextlost" {
                "WebGL2 context lost".to_owned()
            } else {
                property(&event, "error")
                    .and_then(|error| property(&error, "message"))
                    .and_then(|value| value.as_string())
                    .unwrap_or_else(|| "Uncaptured WebGPU error".to_owned())
            };
            fail(&failure, message);
        });
        target
            .add_event_listener_with_callback(kind, callback.as_ref().unchecked_ref())
            .map_err(|_| format!("Cannot listen for {kind}"))?;
        Ok(Self {
            target,
            kind,
            callback,
        })
    }

    fn webgpu(canvas: &HtmlCanvasElement, failure: Weak<OnceLock<String>>) -> Result<Self, String> {
        let context = canvas
            .get_context("webgpu")
            .ok()
            .flatten()
            .ok_or("WebGPU context unavailable")?;
        let device = property(&context, "getConfiguration")
            .and_then(|get| get.dyn_into::<Function>().ok())
            .and_then(|get| get.call0(&context).ok())
            .and_then(|config| property(&config, "device"))
            .and_then(|device| device.dyn_into::<EventTarget>().ok())
            .ok_or("Cannot inspect the configured WebGPU device")?;
        let lost = property(&device, "lost")
            .and_then(|value| value.dyn_into::<Promise>().ok())
            .ok_or("WebGPU device loss reporting unavailable")?;
        // wgpu 26 drops its JS lost callback immediately and forgets the
        // uncaptured-error closure. Own the listener and await the device's
        // promise directly, without retaining the device in the future.
        let events = Self::listen(device, "uncapturederror", failure.clone())?;
        spawn_local(async move {
            let message = match JsFuture::from(lost).await {
                Ok(info) => {
                    let field = |key| property(&info, key).and_then(|value| value.as_string());
                    let reason = field("reason").unwrap_or_else(|| "unknown".to_owned());
                    let detail = field("message").unwrap_or_default();
                    format!("WebGPU device lost ({reason}): {detail}")
                }
                Err(err) => format!("WebGPU device loss notification failed: {err:?}"),
            };
            fail(&failure, message);
        });
        Ok(events)
    }
}

impl Drop for DeviceEvents {
    fn drop(&mut self) {
        let _ = self
            .target
            .remove_event_listener_with_callback(self.kind, self.callback.as_ref().unchecked_ref());
    }
}

fn property(obj: &JsValue, key: &str) -> Option<JsValue> {
    Reflect::get(obj, &key.into()).ok()
}

// Some browsers expose only the masked renderer. Keep hardware budgets
// unless the context itself identifies a software implementation.
fn software_webgl(gl: &WebGl2RenderingContext) -> bool {
    const UNMASKED_RENDERER_WEBGL: u32 = 0x9246;
    let renderer = if gl
        .get_extension("WEBGL_debug_renderer_info")
        .ok()
        .flatten()
        .is_some()
    {
        UNMASKED_RENDERER_WEBGL
    } else {
        WebGl2RenderingContext::RENDERER
    };
    gl.get_parameter(renderer)
        .ok()
        .and_then(|value| value.as_string())
        .is_some_and(|name| {
            let name = name.to_ascii_lowercase();
            [
                "swiftshader",
                "llvmpipe",
                "softpipe",
                "lavapipe",
                "software rasterizer",
                "microsoft basic render driver",
            ]
            .iter()
            .any(|driver| name.contains(*driver))
        })
}

// wgpu 26 reports DeviceType::Other on the browser backend. Check the browser's
// public fallback flag before choosing software WebGPU over hardware WebGL2.
async fn accelerated_webgpu() -> Option<bool> {
    let window = web_sys::window()?;
    let api = property(&window.navigator(), "gpu")?;
    let request = property(&api, "requestAdapter")?
        .dyn_into::<Function>()
        .ok()?;
    let options = Object::new();
    Reflect::set(
        &options,
        &"powerPreference".into(),
        &"high-performance".into(),
    )
    .ok()?;
    let promise = request
        .call1(&api, &options)
        .ok()?
        .dyn_into::<Promise>()
        .ok()?;
    let adapter = JsFuture::from(promise).await.ok()?;
    let fallback = |obj: &JsValue| property(obj, "isFallbackAdapter")?.as_bool();
    let info = property(&adapter, "info")?;
    if property(&info, "architecture")
        .and_then(|value| value.as_string())
        .is_some_and(|arch| arch.eq_ignore_ascii_case("swiftshader"))
    {
        return Some(false);
    }
    Some(!fallback(&info).or_else(|| fallback(&adapter))?)
}

pub async fn new(canvas: HtmlCanvasElement, webgl: bool) -> Result<Renderer, String> {
    let software = !webgl && !accelerated_webgpu().await.unwrap_or(false);
    if software {
        let requested = web_sys::window()
            .and_then(|window| window.location().search().ok())
            .and_then(|query| UrlSearchParams::new_with_str(&query).ok())
            .and_then(|query| query.get("engine"));
        if requested.as_deref() != Some("webgpu") {
            return Err("No accelerated WebGPU adapter reported".into());
        }
    }
    let instance = gpu::Instance::new(&gpu::InstanceDescriptor {
        backends: if webgl {
            gpu::Backends::GL
        } else {
            gpu::Backends::BROWSER_WEBGPU
        },
        ..Default::default()
    });
    let surface = instance
        .create_surface(gpu::SurfaceTarget::Canvas(canvas.clone()))
        .map_err(|err| err.to_string())?;
    // Reuse wgpu's context: on WebGL, surface acquisition alone does not detect loss.
    let gl = if webgl {
        Some(
            canvas
                .get_context("webgl2")
                .ok()
                .flatten()
                .and_then(|ctx| ctx.dyn_into::<WebGl2RenderingContext>().ok())
                .ok_or("WebGL2 context unavailable")?,
        )
    } else {
        None
    };
    let adapter = instance
        .request_adapter(&gpu::RequestAdapterOptions {
            power_preference: gpu::PowerPreference::HighPerformance,
            compatible_surface: Some(&surface),
            force_fallback_adapter: false,
        })
        .await
        .map_err(|err| err.to_string())?;

    let limits = adapter.limits();
    let render = TextureUsages::RENDER_ATTACHMENT | TextureUsages::TEXTURE_BINDING;
    let usages = |format| adapter.get_texture_format_features(format).allowed_usages;
    if limits.max_color_attachments < 2
        || limits.max_color_attachment_bytes_per_sample < 16
        || limits.max_sampled_textures_per_shader_stage < 5
        || limits.max_texture_dimension_2d < catalog::WIDTH.max(catalog::HEIGHT)
        || !usages(HISTORY).contains(render)
    {
        return Err("Floating-point render targets unavailable".into());
    }
    let rgba32 = usages(TextureFormat::Rgba32Float);
    let fragment_format =
        if limits.max_color_attachment_bytes_per_sample >= 32 && rgba32.contains(render) {
            TextureFormat::Rgba32Float
        } else {
            HISTORY
        };
    let max_dimension = limits.max_texture_dimension_2d;
    let groups = max_dimension.div_ceil(TILE);
    let can_compute = !webgl
        && adapter
            .get_downlevel_capabilities()
            .flags
            .contains(gpu::DownlevelFlags::COMPUTE_SHADERS)
        && rgba32.contains(TextureUsages::STORAGE_BINDING | TextureUsages::TEXTURE_BINDING)
        && limits.max_storage_textures_per_shader_stage >= 2
        && limits.max_compute_invocations_per_workgroup >= TILE * TILE
        && limits.max_compute_workgroup_size_x >= TILE
        && limits.max_compute_workgroup_size_y >= TILE
        && limits.max_compute_workgroup_size_z >= 1
        && limits.max_compute_workgroups_per_dimension >= groups;
    // The shader already encodes sRGB. An sRGB view would encode it a second time.
    let format = surface
        .get_capabilities(&adapter)
        .formats
        .into_iter()
        .find(|f| matches!(f, TextureFormat::Bgra8Unorm | TextureFormat::Rgba8Unorm))
        .ok_or("Canvas requires an unsupported color encoding")?;
    let mut required_limits = gpu::Limits::downlevel_webgl2_defaults();
    required_limits.max_texture_dimension_2d = max_dimension;
    required_limits.max_color_attachments = 2;
    required_limits.max_sampled_textures_per_shader_stage = 5;
    required_limits.max_color_attachment_bytes_per_sample =
        if fragment_format == HISTORY { 16 } else { 32 };
    if can_compute {
        required_limits.max_storage_textures_per_shader_stage = 2;
        required_limits.max_compute_invocations_per_workgroup = TILE * TILE;
        required_limits.max_compute_workgroup_size_x = TILE;
        required_limits.max_compute_workgroup_size_y = TILE;
        required_limits.max_compute_workgroup_size_z = 1;
        required_limits.max_compute_workgroups_per_dimension = groups;
    }
    let (device, queue) = adapter
        .request_device(&gpu::DeviceDescriptor {
            label: Some("HORIZON"),
            required_features: adapter.features() & gpu::Features::TIMESTAMP_QUERY,
            required_limits: required_limits.using_alignment(limits),
            ..Default::default()
        })
        .await
        .map_err(|err| err.to_string())?;

    let failure = Arc::new(OnceLock::new());
    let config = gpu::SurfaceConfiguration {
        usage: TextureUsages::RENDER_ATTACHMENT,
        format,
        width: 1,
        height: 1,
        present_mode: gpu::PresentMode::Fifo,
        desired_maximum_frame_latency: 2,
        alpha_mode: gpu::CompositeAlphaMode::Opaque,
        view_formats: Vec::new(),
    };
    let events = if webgl {
        let errors = Arc::downgrade(&failure);
        device.on_uncaptured_error(Box::new(move |err| fail(&errors, err.to_string())));
        DeviceEvents::listen(canvas.into(), "webglcontextlost", Arc::downgrade(&failure))?
    } else {
        // getConfiguration() exposes the exact device selected by wgpu only
        // after configure. Listen once, not on every subsequent canvas resize.
        surface.configure(&device, &config);
        DeviceEvents::webgpu(&canvas, Arc::downgrade(&failure))?
    };

    device.push_error_scope(gpu::ErrorFilter::Validation);
    let shader = device.create_shader_module(gpu::include_wgsl!("horizon.wgsl"));
    let uniform_buffer = |label| {
        device.create_buffer(&gpu::BufferDescriptor {
            label: Some(label),
            size: UNIFORM_SIZE,
            usage: gpu::BufferUsages::UNIFORM | gpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        })
    };
    let uniform = uniform_buffer("Optics parameters");
    // WebGL software needs the smaller working set too, but only WebGPU
    // supports the completion callback used to pace software submissions.
    let software_resolve = (software || gl.as_ref().is_some_and(software_webgl))
        .then(|| uniform_buffer("Software display parameters"));
    let stars = device
        .create_texture_with_data(
            &queue,
            &gpu::TextureDescriptor {
                label: Some("HYG star catalog"),
                size: gpu::Extent3d {
                    width: catalog::WIDTH,
                    height: catalog::HEIGHT,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: gpu::TextureDimension::D2,
                format: TextureFormat::Rgba8Unorm,
                usage: TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            },
            TextureDataOrder::LayerMajor,
            catalog::pixels(),
        )
        .create_view(&Default::default());
    let bindings = [
        uniform_binding(gpu::ShaderStages::FRAGMENT),
        texture_binding(1),
        texture_binding(2),
        texture_binding(3),
        texture_binding(4),
        texture_binding(5),
    ];
    let compute = if can_compute {
        compute_transfer(&device, software).await
    } else {
        None
    };
    let map = match compute {
        Some(kernel) => Transfer::Compute(kernel),
        None => Transfer::Fragment {
            kernel: Kernel::new(
                &device,
                &shader,
                if software_resolve.is_some() {
                    "map_software"
                } else {
                    "map"
                },
                &bindings[..1],
                [fragment_format; 2],
            ),
            format: fragment_format,
        },
    };
    let shade = software_resolve
        .is_none()
        .then(|| Kernel::new(&device, &shader, "shade", &bindings[..4], [HISTORY]));
    let accumulate = Kernel::new(&device, &shader, "accumulate", &bindings[..5], [HISTORY]);
    let reduce = Kernel::new(&device, &shader, "reduce", &bindings[..2], [HISTORY]);
    let resolve = Kernel::new(&device, &shader, "resolve", &bindings, [format]);
    let renderer = Renderer {
        surface,
        config,
        device,
        queue,
        gl,
        failure,
        _events: events,
        timer: std::cell::OnceCell::new(),
        software_busy: software.then(|| Arc::new(AtomicBool::new(false))),
        software_resolve,
        max_dimension,
        uniform,
        stars,
        map,
        shade,
        accumulate,
        reduce,
        resolve,
        targets: None,
        previous: None,
        samples: 0,
    };
    if let Some(err) = renderer.device.pop_error_scope().await {
        return Err(format!("Optics pipeline: {err}"));
    }
    renderer.check_device()?;
    Ok(renderer)
}

fn uniform_binding(visibility: gpu::ShaderStages) -> gpu::BindGroupLayoutEntry {
    gpu::BindGroupLayoutEntry {
        binding: 0,
        visibility,
        ty: gpu::BindingType::Buffer {
            ty: gpu::BufferBindingType::Uniform,
            has_dynamic_offset: false,
            min_binding_size: gpu::BufferSize::new(UNIFORM_SIZE),
        },
        count: None,
    }
}

async fn compute_transfer(
    device: &gpu::Device,
    software: bool,
) -> Option<Kernel<gpu::ComputePipeline>> {
    // Isolate the optional shader from the enclosing, mandatory render scope.
    device.push_error_scope(gpu::ErrorFilter::Validation);
    let shader = device.create_shader_module(gpu::include_wgsl!("transfer.wgsl"));
    let output = |binding| gpu::BindGroupLayoutEntry {
        binding,
        visibility: gpu::ShaderStages::COMPUTE,
        ty: gpu::BindingType::StorageTexture {
            access: gpu::StorageTextureAccess::WriteOnly,
            format: TextureFormat::Rgba32Float,
            view_dimension: gpu::TextureViewDimension::D2,
        },
        count: None,
    };
    let entry = if software {
        "transfer_software"
    } else {
        "transfer_compute"
    };
    let (layout, pipeline_layout) = layouts(
        device,
        entry,
        &[
            uniform_binding(gpu::ShaderStages::COMPUTE),
            output(1),
            output(2),
        ],
    );
    let pipeline = device.create_compute_pipeline(&gpu::ComputePipelineDescriptor {
        label: Some(entry),
        layout: Some(&pipeline_layout),
        module: &shader,
        entry_point: Some(entry),
        compilation_options: Default::default(),
        cache: None,
    });
    if let Some(err) = device.pop_error_scope().await {
        web_sys::console::warn_1(&format!("WebGPU compute disabled: {err}").into());
        return None;
    }
    Some(Kernel { layout, pipeline })
}

fn texture_binding(binding: u32) -> gpu::BindGroupLayoutEntry {
    gpu::BindGroupLayoutEntry {
        binding,
        visibility: gpu::ShaderStages::FRAGMENT,
        ty: gpu::BindingType::Texture {
            sample_type: gpu::TextureSampleType::Float { filterable: false },
            view_dimension: gpu::TextureViewDimension::D2,
            multisampled: false,
        },
        count: None,
    }
}

fn attachment(view: &TextureView) -> Option<gpu::RenderPassColorAttachment<'_>> {
    Some(gpu::RenderPassColorAttachment {
        view,
        depth_slice: None,
        resolve_target: None,
        ops: gpu::Operations {
            load: gpu::LoadOp::Clear(gpu::Color::TRANSPARENT),
            store: gpu::StoreOp::Store,
        },
    })
}

fn layouts(
    device: &gpu::Device,
    entry: &str,
    entries: &[gpu::BindGroupLayoutEntry],
) -> (gpu::BindGroupLayout, gpu::PipelineLayout) {
    let layout = device.create_bind_group_layout(&gpu::BindGroupLayoutDescriptor {
        label: Some(entry),
        entries,
    });
    let pipeline_layout = device.create_pipeline_layout(&gpu::PipelineLayoutDescriptor {
        label: Some(entry),
        bind_group_layouts: &[&layout],
        push_constant_ranges: &[],
    });
    (layout, pipeline_layout)
}

impl Kernel {
    fn new<const N: usize>(
        device: &gpu::Device,
        shader: &gpu::ShaderModule,
        entry: &str,
        entries: &[gpu::BindGroupLayoutEntry],
        formats: [TextureFormat; N],
    ) -> Self {
        let (layout, pipeline_layout) = layouts(device, entry, entries);
        let pipeline = device.create_render_pipeline(&gpu::RenderPipelineDescriptor {
            label: Some(entry),
            layout: Some(&pipeline_layout),
            vertex: gpu::VertexState {
                module: shader,
                entry_point: Some("vertex"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            fragment: Some(gpu::FragmentState {
                module: shader,
                entry_point: Some(entry),
                compilation_options: Default::default(),
                targets: &formats.map(|format| {
                    Some(gpu::ColorTargetState {
                        format,
                        blend: None,
                        write_mask: gpu::ColorWrites::ALL,
                    })
                }),
            }),
            multiview: None,
            cache: None,
        });
        Self { layout, pipeline }
    }
}

impl<P> Kernel<P> {
    fn bind<const N: usize>(
        &self,
        device: &gpu::Device,
        resources: [BindingResource<'_>; N],
    ) -> gpu::BindGroup {
        let mut binding = 0;
        let entries = resources.map(|resource| {
            let entry = gpu::BindGroupEntry { binding, resource };
            binding += 1;
            entry
        });
        device.create_bind_group(&gpu::BindGroupDescriptor {
            label: None,
            layout: &self.layout,
            entries: &entries,
        })
    }
}

impl Kernel {
    fn run<const N: usize>(
        &self,
        encoder: &mut gpu::CommandEncoder,
        group: &gpu::BindGroup,
        targets: [&TextureView; N],
        timestamp_writes: Option<gpu::RenderPassTimestampWrites<'_>>,
    ) {
        let mut pass = encoder.begin_render_pass(&gpu::RenderPassDescriptor {
            color_attachments: &targets.map(attachment),
            timestamp_writes,
            ..Default::default()
        });
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, group, &[]);
        pass.draw(0..3, 0..1);
    }
}

fn target(
    device: &gpu::Device,
    (width, height): (u32, u32),
    format: TextureFormat,
    write_usage: TextureUsages,
) -> TextureView {
    device
        .create_texture(&gpu::TextureDescriptor {
            label: Some("Optics target"),
            size: gpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: gpu::TextureDimension::D2,
            format,
            usage: write_usage | TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        })
        .create_view(&Default::default())
}

pub(crate) fn same_geometry(a: &Params, b: &Params) -> bool {
    a.view.x == b.view.x && a.view.y == b.view.y && same_camera(a, b)
}

pub(super) fn same_camera(a: &Params, b: &Params) -> bool {
    a.view.z == b.view.z
        && a.hole == b.hole
        && a.look == b.look
        && a.lens == b.lens
        && a.disk.x == b.disk.x
        && a.disk.y == b.disk.y
        && a.disk.w == b.disk.w
        && a.fx.y == b.fx.y
        && a.fx.z == b.fx.z
        && a.fx.w == b.fx.w
}

// Compare these only after matching geometry. A plane map stores crossings
// for later relighting; a volume map already contains the retarded emission.
pub(super) fn same_transfer_time(a: &Params, b: &Params) -> bool {
    a.disk.w <= 2.5 || a.view.w == b.view.w
}

pub(super) fn same_display(a: &Params, b: &Params) -> bool {
    a.disk.z == b.disk.z && a.fx.x == b.fx.x
}

pub(super) fn same_light(a: &Params, b: &Params) -> bool {
    same_display(a, b) && (a.disk.w == 0.0 || a.view.w == b.view.w)
}

// Each seed contributes a quartet of quarter-turns around the center ray.
// Every axis visits each of N strata exactly once; the 9- and 25-ray sets
// also hit every cell of their 3x3 and 5x5 grids. Opposite pairs cancel
// drift during refinement, even if the user moves before it completes.
struct Pattern(&'static [(i8, i8)]);

impl Pattern {
    fn new(p: &Params) -> Self {
        if p.fx.y < 0.5 {
            Self(&[(2, 1)])
        } else if p.fx.y < 1.5 {
            Self(&[(4, 2), (3, -1)])
        } else {
            Self(&[(11, 3), (4, -6), (12, 8), (5, -1), (9, -7), (10, -2)])
        }
    }

    fn count(&self) -> usize {
        1 + 4 * self.0.len()
    }

    fn jitter(&self, sample: usize, p: &mut Params) {
        if sample == 0 {
            return;
        }
        let (x, y) = self.0[(sample - 1) / 4];
        let (dx, dy) = match (sample - 1) % 4 {
            0 => (x, y),
            1 => (-x, -y),
            2 => (-y, x),
            _ => (y, -x),
        };
        let step = 1.0 / self.count() as f32;
        p.fx.z += f32::from(dx) * step;
        p.fx.w += f32::from(dy) * step;
    }
}

impl Drop for Renderer {
    fn drop(&mut self) {
        // Settle pending browser promises even when retiring a healthy device.
        if self.gl.is_none() {
            self.device.destroy();
        }
    }
}

impl Renderer {
    pub(super) fn max_dimension(&self) -> u32 {
        self.max_dimension
    }

    pub(super) fn software(&self) -> bool {
        self.software_resolve.is_some()
    }

    pub(super) fn waiting(&self) -> bool {
        self.failure.get().is_none()
            && self
                .software_busy
                .as_ref()
                .is_some_and(|busy| busy.load(Ordering::Relaxed))
    }

    pub fn name(&self) -> &'static str {
        if self.gl.is_some() {
            "WebGL2"
        } else if matches!(self.map, Transfer::Compute(_)) {
            "WebGPU compute"
        } else {
            "WebGPU fragment"
        }
    }

    pub(super) fn has_frame(&self) -> bool {
        self.previous.is_some() && self.check_device().is_ok()
    }

    pub(super) fn configured(&self, size: (u32, u32)) -> bool {
        self.targets.is_some() && size == (self.config.width, self.config.height)
    }

    pub fn needs_frame(&self) -> bool {
        self.previous
            .as_ref()
            .is_none_or(|p| self.samples < Pattern::new(p).count())
    }

    fn check_device(&self) -> Result<(), String> {
        if let Some(err) = self.failure.get() {
            return Err(err.clone());
        }
        if self
            .gl
            .as_ref()
            .is_some_and(WebGl2RenderingContext::is_context_lost)
        {
            return Err("WebGL2 context lost".into());
        }
        Ok(())
    }

    fn resize(&mut self, width: u32, height: u32) -> Result<(), String> {
        if width.max(height) > self.max_dimension {
            return Err(format!(
                "Canvas exceeds device limit of {} px",
                self.max_dimension
            ));
        }
        self.targets = None;
        self.previous = None;
        self.samples = 0;
        self.config.width = width;
        self.config.height = height;
        self.surface.configure(&self.device, &self.config);
        let pair = |format, usage| -> [TextureView; 2] {
            std::array::from_fn(|_| target(&self.device, (width, height), format, usage))
        };
        let uniform = self.uniform.as_entire_binding();
        let (rays, map_group) = match &self.map {
            Transfer::Compute(kernel) => {
                let rays = pair(TextureFormat::Rgba32Float, TextureUsages::STORAGE_BINDING);
                let group = kernel.bind(
                    &self.device,
                    [
                        uniform,
                        BindingResource::TextureView(&rays[0]),
                        BindingResource::TextureView(&rays[1]),
                    ],
                );
                (rays, group)
            }
            Transfer::Fragment { kernel, format } => (
                pair(*format, TextureUsages::RENDER_ATTACHMENT),
                kernel.bind(&self.device, [uniform]),
            ),
        };
        let uniform = self.uniform.as_entire_binding();
        let shade_group = if let Some(shade) = &self.shade {
            shade.bind(
                &self.device,
                [
                    uniform,
                    BindingResource::TextureView(&rays[0]),
                    BindingResource::TextureView(&rays[1]),
                    BindingResource::TextureView(&self.stars),
                ],
            )
        } else {
            // The unjittered sample starts a new history, so the previous
            // history binding is unused. Alias a read-only input for that slot.
            self.accumulate.bind(
                &self.device,
                [
                    uniform,
                    BindingResource::TextureView(&rays[0]),
                    BindingResource::TextureView(&rays[1]),
                    BindingResource::TextureView(&self.stars),
                    BindingResource::TextureView(&rays[1]),
                ],
            )
        };
        self.targets = Some(Targets {
            rays,
            map_group,
            shade_group,
            post: post::Buffers::default(),
        });
        self.check_device()
    }

    // Report actual queue submissions, not successful calls that reused
    // history or couldn't acquire a surface. Always service loss first.
    pub fn draw(
        &mut self,
        p: &Params,
        measure: Option<&Sink>,
        refine: bool,
    ) -> Result<bool, String> {
        self.check_device()?;
        let (width, height) = (p.view.x as u32, p.view.y as u32);
        if width == 0 || height == 0 {
            return Ok(false);
        }
        if !self.configured((width, height)) {
            self.resize(width, height)?;
        }
        let previous = self.previous.as_ref().filter(|old| same_geometry(old, p));
        let still = previous.is_some_and(|old| same_light(old, p));
        if still && (!refine || !self.needs_frame()) {
            return Ok(false);
        }
        let sample = if still { self.samples } else { 0 };
        let frame = match self.surface.get_current_texture() {
            Ok(frame) => frame,
            Err(gpu::SurfaceError::Timeout) => {
                self.previous = None;
                self.samples = 0;
                return Ok(false);
            }
            Err(gpu::SurfaceError::Outdated | gpu::SurfaceError::Lost) => {
                self.surface.configure(&self.device, &self.config);
                self.surface
                    .get_current_texture()
                    .map_err(|err| err.to_string())?
            }
            Err(err) => return Err(err.to_string()),
        };
        let display = frame.texture.create_view(&Default::default());
        let targets = self.targets.as_ref().ok_or("Unconfigured optics targets")?;
        let mut encoder = self.device.create_command_encoder(&Default::default());
        let mut params = *p;
        Pattern::new(p).jitter(sample, &mut params);
        self.queue
            .write_buffer(&self.uniform, 0, bytemuck::bytes_of(&params));

        // Jitter moves the map off-center. On resume restore the center ray,
        // then reuse it only while the transfer itself is time-independent.
        let rays = &targets.rays;
        let trace = sample != 0
            || self.samples > 1
            || previous.is_none_or(|old| !same_transfer_time(old, p));
        // Compare like with like: sample only frames with a fresh geodesic pass.
        let timer = measure.filter(|_| trace).and_then(|sink| {
            let timer = self
                .timer
                .get_or_init(|| timing::Timer::new(&self.device, self.gl.as_ref()))
                .as_ref()?;
            timer.ready().then_some((timer, sink))
        });
        let queries = timer.and_then(|(timer, _)| timer.timestamps());
        if trace {
            match &self.map {
                Transfer::Compute(kernel) => {
                    let mut pass = encoder.begin_compute_pass(&gpu::ComputePassDescriptor {
                        label: Some("Transfer map"),
                        timestamp_writes: queries.map(|query_set| {
                            gpu::ComputePassTimestampWrites {
                                query_set,
                                beginning_of_pass_write_index: Some(0),
                                end_of_pass_write_index: None,
                            }
                        }),
                    });
                    pass.set_pipeline(&kernel.pipeline);
                    pass.set_bind_group(0, &targets.map_group, &[]);
                    pass.dispatch_workgroups(width.div_ceil(TILE), height.div_ceil(TILE), 1);
                }
                Transfer::Fragment { kernel, .. } => {
                    kernel.run(
                        &mut encoder,
                        &targets.map_group,
                        [&rays[0], &rays[1]],
                        queries.map(|query_set| gpu::RenderPassTimestampWrites {
                            query_set,
                            beginning_of_pass_write_index: Some(0),
                            end_of_pass_write_index: None,
                        }),
                    );
                }
            }
        }
        self.render_scene(&mut encoder, targets, &display, &params, sample, queries);
        if let Some((timer, _)) = timer {
            timer.resolve(&mut encoder);
        }
        self.queue.submit([encoder.finish()]);
        if let Some((timer, sink)) = timer {
            timer.collect(&self.queue, sink);
        }
        if let Some(busy) = &self.software_busy {
            busy.store(true, Ordering::Relaxed);
            let busy = Arc::downgrade(busy);
            self.queue.on_submitted_work_done(move || {
                // A retired device can settle promises during destruction.
                // Wake only its live owner, outside any controller borrow.
                spawn_local(async move {
                    if let Some(busy) = busy.upgrade() {
                        busy.store(false, Ordering::Relaxed);
                        crate::controller::request_frame();
                    }
                });
            });
        }
        frame.present();
        self.previous = Some(*p);
        self.samples = sample + 1;
        self.check_device()?;
        Ok(true)
    }
}
