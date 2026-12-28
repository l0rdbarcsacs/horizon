use std::cell::Cell;

use horizon_optics::{
    light::{radiance, tonemap},
    params,
    transfer::transfer,
    Params, Vec2, Vec4,
};
use wasm_bindgen::{Clamped, JsCast};
use web_sys::{
    CanvasRenderingContext2d, Document, Element, HtmlCanvasElement, ImageData, Performance,
    UrlSearchParams, Window,
};

use crate::{
    gpu::{self, same_geometry},
    state::State,
};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Engine {
    WebGpu,
    WebGl,
    Cpu,
}

// A device can initialize successfully and still fail on first submission. Don't
// let the controller's recovery loop keep selecting that device indefinitely.
thread_local! {
    static FIRST_AVAILABLE: Cell<Engine> = const { Cell::new(Engine::WebGpu) };
}

enum Backend {
    Gpu(Box<gpu::Renderer>, Engine),
    Cpu(Box<Cpu>),
    Unavailable,
}

pub struct Runtime {
    window: Window,
    stage: Element,
    canvas: HtmlCanvasElement,
    backend: Backend,
    scaler: Scaler,
    pending: bool,
}

pub async fn new() -> Runtime {
    let window = web_sys::window().expect("browser window");
    let document = window.document().expect("browser document");
    let stage = document.get_element_by_id("stage").expect("#stage");
    let mut canvas: HtmlCanvasElement = document
        .get_element_by_id("sky")
        .expect("#sky")
        .unchecked_into();
    let requested = window
        .location()
        .search()
        .ok()
        .and_then(|query| UrlSearchParams::new_with_str(&query).ok())
        .and_then(|query| query.get("engine"));
    let first = match requested.as_deref() {
        Some("cpu") => Engine::Cpu,
        Some("webgl" | "webgl2") => Engine::WebGl,
        _ => Engine::WebGpu,
    }
    .max(FIRST_AVAILABLE.get());

    let mut engine = first;
    let backend = loop {
        // Context types are exclusive for the lifetime of an element. Clone
        // shell attributes, not listeners: input is delegated to #stage.
        let fresh: HtmlCanvasElement = canvas.clone_node().expect("clone #sky").unchecked_into();
        let label = match engine {
            Engine::WebGpu => "webgpu",
            Engine::WebGl => "webgl",
            Engine::Cpu => "cpu",
        };
        let _ = fresh.set_attribute("data-engine", label);
        canvas
            .replace_with_with_node_1(&fresh)
            .expect("replace #sky");
        canvas = fresh;
        if engine == Engine::Cpu {
            break match Cpu::new(&document, &canvas, window.performance()) {
                Ok(cpu) => Backend::Cpu(Box::new(cpu)),
                Err(reason) => {
                    web_sys::console::error_1(&reason.into());
                    let _ = canvas.set_attribute("data-engine", "unavailable");
                    Backend::Unavailable
                }
            };
        }
        match gpu::new(canvas.clone(), engine == Engine::WebGl).await {
            Ok(renderer) => break Backend::Gpu(Box::new(renderer), engine),
            Err(reason) => {
                web_sys::console::warn_1(&format!("{label}: {reason}").into());
                engine = if engine == Engine::WebGpu {
                    Engine::WebGl
                } else {
                    Engine::Cpu
                };
            }
        }
    };
    Runtime {
        window,
        stage,
        canvas,
        backend,
        scaler: Scaler::default(),
        pending: true,
    }
}

impl Runtime {
    pub fn canvas(&self) -> HtmlCanvasElement {
        self.canvas.clone()
    }

    pub fn name(&self) -> &'static str {
        match &self.backend {
            Backend::Gpu(renderer, _) => renderer.name(),
            Backend::Cpu(_) => "WASM CPU",
            Backend::Unavailable => "Canvas unavailable",
        }
    }

    pub fn needs_frame(&self) -> bool {
        self.pending
    }

    pub fn draw(&mut self, s: &State, now_ms: f64) -> Result<(), String> {
        let width = self.stage.client_width();
        let height = self.stage.client_height();
        if width <= 0 || height <= 0 {
            self.pending = false;
            return Ok(());
        }
        let mut p = params(
            &s.cam,
            width as u32,
            height as u32,
            s.time,
            s.exposure,
            s.disk,
            s.scientific,
            s.quality,
        );
        let dpr = self.window.device_pixel_ratio();
        let quality = s.quality.min(2) as usize;
        match &mut self.backend {
            Backend::Gpu(renderer, engine) => {
                // Do not resize away the last presented frame or enqueue another
                // expensive ray map while a software submission is outstanding.
                if renderer.waiting() {
                    if now_ms - self.scaler.last_ms > 5_000.0 {
                        FIRST_AVAILABLE.set(Engine::WebGl);
                        return Err("Software WebGPU submission timed out".into());
                    }
                    self.pending = true;
                    return Ok(());
                }
                let first = self.scaler.previous.is_none();
                let moving = self.scaler.observe(&p, now_ms, s.playing);
                let refine = !moving && !s.playing;
                // Reserve the 4K working set for settled, high-quality desktop
                // views. Keep touch devices and software adapters at preview caps.
                let desktop_4k = refine
                    && quality == 2
                    && !renderer.software()
                    && self.window.navigator().max_touch_points() == 0;
                let budget = if renderer.software() {
                    // Prove the real optics path with a small visible frame
                    // before asking a fallback adapter for a larger image.
                    if first {
                        8_000.
                    } else if moving {
                        24_000.
                    } else if refine {
                        [50_000., 90_000., 150_000.][quality]
                    } else {
                        [36_000., 64_000., 100_000.][quality]
                    }
                } else if moving {
                    [260_000., 480_000., 800_000.][quality]
                } else if desktop_4k {
                    3840.0 * 2160.0
                } else if refine {
                    [1_000_000., 2_200_000., 3_600_000.][quality]
                } else {
                    [600_000., 1_500_000., 2_600_000.][quality]
                };
                let density = if refine { dpr.max(1.25) } else { dpr };
                let scale = if refine { 1.0 } else { self.scaler.scale() };
                let max_dimension = if desktop_4k {
                    renderer.max_dimension()
                } else {
                    renderer.max_dimension().min(2048)
                };
                fit(&mut p, density, budget, scale, max_dimension);
                resize(&self.canvas, p.view.x as u32, p.view.y as u32);
                if let Err(reason) = renderer.draw(&p) {
                    FIRST_AVAILABLE.set(match engine {
                        Engine::WebGpu => Engine::WebGl,
                        _ => Engine::Cpu,
                    });
                    return Err(reason);
                }
                self.pending = moving || renderer.waiting() || renderer.needs_frame();
            }
            Backend::Cpu(cpu) => {
                // Keep the same optical grid when stopping or scrubbing time.
                let budget = [100_000., 250_000., 500_000.][quality];
                fit(&mut p, dpr, budget, 1.0, 2048);
                self.pending = cpu.draw(&self.canvas, p)?;
            }
            Backend::Unavailable => self.pending = false,
        }
        Ok(())
    }
}

fn resize(canvas: &HtmlCanvasElement, width: u32, height: u32) {
    if canvas.width() != width {
        canvas.set_width(width);
    }
    if canvas.height() != height {
        canvas.set_height(height);
    }
}

fn fit(p: &mut Params, dpr: f64, budget: f64, scale: f64, max_dimension: u32) {
    let (w, h) = (f64::from(p.view.x), f64::from(p.view.y));
    let factor = dpr
        .min((budget / (w * h)).sqrt())
        .min(f64::from(max_dimension) / w.max(h))
        * scale;
    p.view.x = (w * factor).round().max(1.0) as f32;
    p.view.y = (h * factor).round().max(1.0) as f32;
}

#[derive(Default)]
struct Scaler {
    previous: Option<Params>,
    settle_at: f64,
    last_ms: f64,
    elapsed: f64,
    samples: u32,
    level: usize,
}

impl Scaler {
    fn scale(&self) -> f64 {
        [1.0, 0.82, 0.67, 0.54, 0.44][self.level]
    }

    fn observe(&mut self, p: &Params, now: f64, playing: bool) -> bool {
        let was_moving = self.last_ms < self.settle_at;
        let previous = self.previous.replace(*p);
        if previous
            .as_ref()
            .is_some_and(|last| !same_geometry(last, p))
        {
            self.settle_at = now + 240.0;
        }
        let moving = now < self.settle_at;
        let dt = now - self.last_ms;
        self.last_ms = now;
        // Ignore idle tabs and don't compare cached shading with camera motion.
        // Lower resolution faster than we raise it, with a wide neutral band.
        if previous.is_none()
            || (!playing && !moving)
            || moving != was_moving
            || !(0.0..=2_000.0).contains(&dt)
        {
            self.elapsed = 0.0;
            self.samples = 0;
        } else {
            self.elapsed += dt;
            self.samples += 1;
            if self.elapsed >= 700.0 && self.elapsed > 30.0 * f64::from(self.samples) {
                self.level = (self.level + 1).min(4);
                self.elapsed = 0.0;
                self.samples = 0;
            } else if self.elapsed >= 2_500.0 {
                if self.elapsed < 19.0 * f64::from(self.samples) {
                    self.level = self.level.saturating_sub(1);
                }
                self.elapsed = 0.0;
                self.samples = 0;
            }
        }
        moving
    }
}

const PREVIEW: usize = 27;
const SLICE_MS: f64 = 7.0;

struct Cpu {
    context: CanvasRenderingContext2d,
    preview: HtmlCanvasElement,
    preview_context: CanvasRenderingContext2d,
    clock: Performance,
    frozen: Option<Params>,
    stride: usize,
    cursor: usize,
    building: bool,
    disk_only: bool,
    map: Vec<(Vec4, Vec4)>,
    rgba: Vec<u8>,
}

fn context(canvas: &HtmlCanvasElement) -> Result<CanvasRenderingContext2d, String> {
    canvas
        .get_context("2d")
        .ok()
        .flatten()
        .and_then(|ctx| ctx.dyn_into().ok())
        .ok_or_else(|| "Canvas 2D is unavailable".to_owned())
}

impl Cpu {
    fn new(
        document: &Document,
        canvas: &HtmlCanvasElement,
        clock: Option<Performance>,
    ) -> Result<Self, String> {
        let preview: HtmlCanvasElement = document
            .create_element("canvas")
            .map_err(|_| "Cannot allocate preview canvas")?
            .unchecked_into();
        Ok(Self {
            context: context(canvas)?,
            preview_context: context(&preview)?,
            preview,
            clock: clock.ok_or("Missing performance clock")?,
            frozen: None,
            stride: PREVIEW,
            cursor: 0,
            building: true,
            disk_only: false,
            map: Vec::new(),
            rgba: Vec::new(),
        })
    }

    fn draw(&mut self, canvas: &HtmlCanvasElement, p: Params) -> Result<bool, String> {
        let deadline = self.clock.now() + SLICE_MS;
        let changed = self
            .frozen
            .as_ref()
            .is_none_or(|old| !same_geometry(old, &p));
        // Finish the small preview even while dragging. Otherwise a stream of
        // camera events on slower devices can starve the display completely.
        if changed && (self.cursor == 0 || self.stride != PREVIEW) {
            resize(canvas, p.view.x as u32, p.view.y as u32);
            self.stride = PREVIEW;
            self.cursor = 0;
            self.building = true;
            self.disk_only = false;
            self.map.clear();
        }
        if self.cursor == 0 {
            if self.building {
                self.rgba.clear();
            } else {
                let previous = self.frozen.as_ref().expect("completed CPU frame");
                if same_light(previous, &p) {
                    return Ok(false);
                }
                self.disk_only = same_display(previous, &p);
            }
            self.frozen = Some(p);
        }
        // One lighting epoch per sweep. Time, exposure and display mode never
        // invalidate the map, including while its first sweep is in flight.
        let frame = self.frozen.expect("active CPU sweep");
        let (w, h) = (frame.view.x as usize, frame.view.y as usize);
        let cols = w.div_ceil(self.stride);
        let rows = h.div_ceil(self.stride);
        let count = cols * rows;
        let full = self.stride == 1;
        let first_row = self.cursor / cols;
        if self.cursor == 0 && self.building {
            self.rgba.reserve(count * 4);
            if full {
                self.map.reserve(count);
            }
        }
        let dx = 2.0 * frame.view.x / (frame.view.y * cols as f32);
        let dy = 2.0 / rows as f32;
        let aspect = frame.view.x / frame.view.y;
        let chunk = if self.building { 16 } else { 128 };
        loop {
            let end = (self.cursor + chunk).min(count);
            for i in self.cursor..end {
                // Only disk emission evolves with coordinate time. Preserve
                // the prior sky and shadow pixels when merely advancing time.
                if self.disk_only && self.map[i].0.x == 0.0 && self.map[i].1.w <= 0.0 {
                    continue;
                }
                let uv = Vec2::new(
                    (i % cols) as f32 * dx + (0.5 * dx - aspect),
                    1.0 - (i / cols) as f32 * dy - 0.5 * dy,
                );
                let (hit, back) = if self.building {
                    let sample = transfer(&frame, uv);
                    if full {
                        self.map.push(sample);
                    }
                    sample
                } else {
                    self.map[i]
                };
                let rgb = tonemap(&frame, radiance(&frame, uv, hit, back)) * 255.0;
                let pixel = [
                    (rgb.x + 0.5) as u8,
                    (rgb.y + 0.5) as u8,
                    (rgb.z + 0.5) as u8,
                    255,
                ];
                if self.building {
                    self.rgba.extend_from_slice(&pixel);
                } else {
                    self.rgba[4 * i..4 * i + 4].copy_from_slice(&pixel);
                }
            }
            self.cursor = end;
            if end == count || self.clock.now() >= deadline {
                break;
            }
        }

        // Stream only newly finished rows of the expensive full map. During
        // playback publish complete relights atomically to avoid temporal seams.
        if full && self.building {
            let last_row = self.cursor / cols;
            if first_row < last_row {
                upload(
                    &self.context,
                    &self.rgba[4 * cols * first_row..4 * cols * last_row],
                    cols,
                    first_row,
                )?;
            }
        }
        if self.cursor < count {
            return Ok(true);
        }
        if !full {
            resize(&self.preview, cols as u32, rows as u32);
            upload(&self.preview_context, &self.rgba, cols, 0)?;
            self.context
                .draw_image_with_html_canvas_element_and_dw_and_dh(
                    &self.preview,
                    0.0,
                    0.0,
                    w as f64,
                    h as f64,
                )
                .map_err(|_| "Could not display CPU preview")?;
            self.stride /= 3;
        } else if self.building {
            self.building = false;
        } else {
            upload(&self.context, &self.rgba, cols, 0)?;
        }
        self.cursor = 0;
        Ok(self.building || !same_light(&frame, &p))
    }
}

fn same_display(a: &Params, b: &Params) -> bool {
    a.disk.z == b.disk.z && a.fx.x == b.fx.x
}

fn same_light(a: &Params, b: &Params) -> bool {
    same_display(a, b) && (a.disk.w == 0.0 || a.view.w == b.view.w)
}

fn upload(
    ctx: &CanvasRenderingContext2d,
    bytes: &[u8],
    width: usize,
    y: usize,
) -> Result<(), String> {
    let pixels = ImageData::new_with_u8_clamped_array(Clamped(bytes), width as u32)
        .map_err(|_| "Could not create CPU image tile")?;
    ctx.put_image_data(&pixels, 0.0, y as f64)
        .map_err(|_| "Could not present CPU image tile".to_owned())
}
