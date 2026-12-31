use std::{cell::Cell, rc::Rc};

use horizon_optics::{
    light::{radiance, tonemap},
    sample,
    transfer::transfer,
    Params, Vec2, Vec4,
};
use wasm_bindgen::{closure::Closure, Clamped, JsCast, UnwrapThrowExt};
use web_sys::{
    CanvasRenderingContext2d, Element, HtmlCanvasElement, ImageData, Performance, UrlSearchParams,
    Window,
};

use crate::{
    gpu::{self, same_camera, same_display, same_geometry, same_light, same_transfer_time},
    quality::{Device, Scaler, Viewport},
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

const SUBMISSION_TIMEOUT_MS: f64 = 5_000.0;

enum Next {
    Idle,
    Frame,
    Wake(f64),
}

// One cancellable alarm per runtime, allocated only when needed. A timer
// wakes the controller; only draw can decide whether the deadline still
// applies (new input, completion and tab visibility can all race the timer).
struct Alarm {
    id: Rc<Cell<Option<i32>>>,
    deadline: f64,
    callback: Closure<dyn Fn()>,
}

impl Alarm {
    fn new() -> Self {
        let id = Rc::new(Cell::new(None));
        let active = id.clone();
        let callback = Closure::new(move || {
            active.set(None);
            crate::controller::request_frame();
        });
        Self {
            id,
            deadline: 0.,
            callback,
        }
    }

    fn cancel(&self, window: &Window) {
        if let Some(id) = self.id.take() {
            window.clear_timeout_with_handle(id);
        }
    }

    fn arm(&mut self, window: &Window, now: f64, deadline: f64) {
        if self.id.get().is_some() && self.deadline == deadline {
            return;
        }
        self.cancel(window);
        self.deadline = deadline;
        self.id.set(Some(
            window
                .set_timeout_with_callback_and_timeout_and_arguments_0(
                    self.callback.as_ref().unchecked_ref(),
                    (deadline - now).ceil() as i32,
                )
                .unwrap_throw(),
        ));
    }
}

pub struct Runtime {
    window: Window,
    stage: Element,
    canvas: HtmlCanvasElement,
    backend: Backend,
    previous: Option<Params>,
    scaler: Scaler,
    pending: bool,
    refining: bool,
    submitted: bool,
    alarm: Option<Alarm>,
}

impl Drop for Runtime {
    fn drop(&mut self) {
        if let Some(alarm) = &self.alarm {
            alarm.cancel(&self.window);
        }
        self.set_refining(false);
    }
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
        let _ = fresh.set_attribute("data-refining", "false");
        canvas
            .replace_with_with_node_1(&fresh)
            .expect("replace #sky");
        canvas = fresh;
        if engine == Engine::Cpu {
            break match Cpu::new(&canvas, window.performance()) {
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
    let device = match &backend {
        Backend::Gpu(renderer, _) if renderer.software() => Device::Software,
        _ if window.navigator().max_touch_points() > 0 => Device::Touch,
        _ => Device::Desktop,
    };
    Runtime {
        window,
        stage,
        canvas,
        backend,
        previous: None,
        scaler: Scaler::new(device),
        pending: true,
        refining: false,
        submitted: false,
        alarm: None,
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

    pub(crate) fn submitted(&self) -> bool {
        self.submitted
    }

    fn set_refining(&mut self, active: bool) {
        if self.refining != active {
            self.refining = active;
            let _ = self
                .canvas
                .set_attribute("data-refining", if active { "true" } else { "false" });
        }
    }

    pub fn draw(&mut self, s: &State, now_ms: f64) -> Result<(), String> {
        let echoes = s.mode == "echoes";
        let map = echoes && s.echo_view == 0;
        // The flash moves on an overlay, not in the static observer sky.
        let playback = s.playing && !echoes;
        self.submitted = false;
        let next = self.render(s, now_ms, playback, map);
        self.pending = matches!(next, Ok(Next::Frame));
        if let Ok(Next::Wake(deadline)) = next {
            self.alarm
                .get_or_insert_with(Alarm::new)
                .arm(&self.window, now_ms, deadline);
        } else if let Some(alarm) = &self.alarm {
            alarm.cancel(&self.window);
        }
        self.set_refining(!playback && !map && matches!(next, Ok(Next::Frame | Next::Wake(_))));
        next.map(|_| ())
    }

    fn render(
        &mut self,
        s: &State,
        now_ms: f64,
        playback: bool,
        map: bool,
    ) -> Result<Next, String> {
        // Keep the last frame intact while software WebGPU is busy. The
        // completion callback will request a new frame with the latest state.
        if matches!(&self.backend, Backend::Gpu(renderer, _) if renderer.waiting()) {
            let deadline = self.scaler.last_ms + SUBMISSION_TIMEOUT_MS;
            if now_ms >= deadline {
                FIRST_AVAILABLE.set(Engine::WebGl);
                return Err("Software WebGPU submission timed out".into());
            }
            return Ok(Next::Wake(deadline));
        }
        let width = self.stage.client_width();
        let height = self.stage.client_height();
        if width <= 0 || height <= 0 {
            self.scaler.unmeasured();
            return Ok(Next::Idle);
        }
        let mut p = s.optics(width as u32, height as u32);
        let mut view = Viewport {
            width: width as u32,
            height: height as u32,
            dpr: self.window.device_pixel_ratio(),
            max_dimension: match &self.backend {
                Backend::Gpu(renderer, _) => renderer.max_dimension(),
                _ => 2560,
            },
        };
        let quality = s.quality.min(2) as usize;
        match &mut self.backend {
            Backend::Gpu(renderer, engine) => {
                // Distinguish camera and light changes from layout on the
                // CSS grid, before substituting the adaptive source size.
                let previous = self.previous.replace(p);
                let changed = previous.as_ref().is_some_and(|old| !same_camera(old, &p));
                let still = !changed && previous.as_ref().is_some_and(|old| same_light(old, &p));
                // The opaque trajectory map covers the canvas. Prime just one
                // observer preview for the switch to sky, keeping any better
                // image already presented. Still service loss and timeouts.
                if map {
                    if still && renderer.has_frame() {
                        self.scaler.unmeasured();
                        return Ok(Next::Idle);
                    }
                    view.max_dimension = view.max_dimension.min(256);
                }
                let size @ (w, h) = self.scaler.size(view, quality, now_ms, changed, playback);
                if !renderer.configured(size) {
                    if still && self.scaler.coalescing() && renderer.has_frame() {
                        return Ok(Next::Frame);
                    }
                    resize(&self.canvas, w, h);
                }
                let settle = if still && !playback && !map {
                    self.scaler.settle_at(quality, size)
                } else {
                    None
                };
                p.view.x = w as f32;
                p.view.y = h as f32;
                self.submitted = renderer
                    .draw(&p, s.perf.gpu_sink(), !map && settle.is_none())
                    .inspect_err(|_| {
                        FIRST_AVAILABLE.set(match engine {
                            Engine::WebGpu => Engine::WebGl,
                            _ => Engine::Cpu,
                        });
                    })?;
                if !self.submitted || still || map {
                    self.scaler.unmeasured();
                }
                if renderer.waiting() {
                    return Ok(Next::Wake(now_ms + SUBMISSION_TIMEOUT_MS));
                }
                if !self.submitted {
                    if renderer.needs_frame() && !renderer.has_frame() {
                        return Ok(Next::Frame);
                    }
                    if let Some(deadline) = settle {
                        return Ok(Next::Wake(deadline));
                    }
                    return Ok(Next::Idle);
                }
                Ok(if !map && renderer.needs_frame() {
                    Next::Frame
                } else {
                    Next::Idle
                })
            }
            Backend::Cpu(cpu) => {
                // Keep the playback map available for scrubbing and resume.
                let (w, h) = view.cpu_size(quality);
                p.view.x = w as f32;
                p.view.y = h as f32;
                if map && cpu.preview_ready(&p) {
                    return Ok(Next::Idle);
                }
                let still = (!playback && !map).then(|| view.cpu_still_size(quality));
                let update = cpu.draw(&self.canvas, p, still)?;
                self.submitted = update != CpuUpdate::Cached;
                Ok(if update == CpuUpdate::Pending {
                    Next::Frame
                } else {
                    Next::Idle
                })
            }
            Backend::Unavailable => Ok(Next::Idle),
        }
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

// Bound first-paint work in rays rather than making small displays start
// with only a handful of samples across the entire shadow.
const PREVIEW_RAYS: f32 = 3_072.0;
const SLICE_MS: f64 = 7.0;

#[derive(PartialEq, Eq)]
enum CpuUpdate {
    Cached,
    Pending,
    Presented,
}

struct Cpu {
    context: CanvasRenderingContext2d,
    clock: Performance,
    frozen: Option<Params>,
    first_stride: usize,
    stride: usize,
    cursor: usize,
    building: bool,
    disk_only: bool,
    map: Vec<(Vec4, Vec4)>,
    rgba: Vec<u8>,
    still: Option<Params>,
    still_rgba: Vec<u8>,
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
    fn new(canvas: &HtmlCanvasElement, clock: Option<Performance>) -> Result<Self, String> {
        Ok(Self {
            context: context(canvas)?,
            clock: clock.ok_or("Missing performance clock")?,
            frozen: None,
            first_stride: 1,
            stride: 1,
            cursor: 0,
            building: true,
            disk_only: false,
            map: Vec::new(),
            rgba: Vec::new(),
            still: None,
            still_rgba: Vec::new(),
        })
    }

    fn preview_in_flight(&self) -> bool {
        self.building && self.stride == self.first_stride && self.cursor != 0
    }

    fn preview_ready(&self, p: &Params) -> bool {
        !self.preview_in_flight()
            && self
                .frozen
                .as_ref()
                .is_some_and(|old| same_geometry(old, p) && same_light(old, p))
    }

    fn draw(
        &mut self,
        canvas: &HtmlCanvasElement,
        mut p: Params,
        still: Option<(u32, u32)>,
    ) -> Result<CpuUpdate, String> {
        let deadline = self.clock.now() + SLICE_MS;
        let update = self.draw_map(canvas, p, deadline, still.is_some())?;
        let playback_size = (p.view.x as u32, p.view.y as u32);
        let Some((w, h)) =
            still.filter(|&size| update != CpuUpdate::Pending && size != playback_size)
        else {
            self.still = None;
            return Ok(update);
        };

        // Only trace the extra still rays once the playback image is current.
        // Store color alone, not another 32 bytes of transfer data per ray.
        p.view.x = w as f32;
        p.view.y = h as f32;
        let (cols, rows) = (w as usize, h as usize);
        let count = cols * rows;
        if self
            .still
            .as_ref()
            .is_none_or(|old| !same_geometry(old, &p) || !same_light(old, &p))
        {
            self.still = Some(p);
            self.still_rgba.clear();
            self.still_rgba.reserve(count * 4);
        }
        let mut cursor = self.still_rgba.len() / 4;
        if cursor == count {
            return Ok(update);
        }
        let uv = image_plane(&p, cols, rows);
        while cursor < count {
            if self.clock.now() >= deadline {
                return Ok(CpuUpdate::Pending);
            }
            let end = (cursor + 16).min(count);
            for i in cursor..end {
                let rgb = sample(&p, uv(i)) * 255.0;
                self.still_rgba.extend_from_slice(&pixel(rgb));
            }
            cursor = end;
        }
        resize(canvas, w, h);
        upload(&self.context, &self.still_rgba, cols)?;
        Ok(CpuUpdate::Presented)
    }

    fn draw_map(
        &mut self,
        canvas: &HtmlCanvasElement,
        p: Params,
        deadline: f64,
        paused: bool,
    ) -> Result<CpuUpdate, String> {
        // On pause or seek, don't finish a long sweep of outdated plasma
        // before showing the requested instant. Playback advances at sweep
        // boundaries instead, even if every animation tick changes time.
        let changed = self
            .frozen
            .as_ref()
            .is_none_or(|old| !same_geometry(old, &p) || (paused && !same_transfer_time(old, &p)));
        // Finish the small preview even while dragging. Otherwise a stream of
        // camera events on slower devices can starve the display completely.
        let preview_in_flight =
            self.preview_in_flight() && self.frozen.is_some_and(|old| old.disk.w == p.disk.w);
        if changed && !preview_in_flight {
            self.first_stride =
                ((p.view.x * p.view.y / PREVIEW_RAYS).sqrt().round() as usize).max(1);
            self.stride = self.first_stride;
            self.cursor = 0;
            self.building = true;
        }
        if self.cursor == 0 {
            if !self.building {
                let previous = self.frozen.as_ref().expect("completed CPU frame");
                if same_light(previous, &p) {
                    return Ok(CpuUpdate::Cached);
                }
                self.building = !same_transfer_time(previous, &p);
                self.disk_only = same_display(previous, &p);
            }
            if self.building {
                // Even rays that were transparent can acquire emission in
                // the next volume epoch. Reuse allocation, not old hits.
                self.disk_only = false;
                self.map.clear();
                self.rgba.clear();
            }
            self.frozen = Some(p);
        }
        // Transfer and shading must see the same time for the whole sweep.
        let frame = self.frozen.expect("active CPU sweep");
        let (w, h) = (frame.view.x as usize, frame.view.y as usize);
        let cols = w.div_ceil(self.stride);
        let rows = h.div_ceil(self.stride);
        let count = cols * rows;
        let full = self.stride == 1;
        // Light filtering uses the angular footprint of this pass, not that
        // of the final grid. Keep the full field of view at every refinement.
        let mut optics = frame;
        optics.view.x = cols as f32;
        optics.view.y = rows as f32;
        if self.cursor == 0 && self.building {
            self.rgba.reserve(count * 4);
            if full {
                self.map.reserve(count);
            }
        }
        let position = image_plane(&frame, cols, rows);
        let chunk = if self.building { 16 } else { 64 };
        loop {
            let end = (self.cursor + chunk).min(count);
            for i in self.cursor..end {
                // Only plane relights can reuse the prior sky and shadow.
                if self.disk_only && self.map[i].0.x == 0.0 && self.map[i].1.w <= 0.0 {
                    continue;
                }
                let uv = position(i);
                let (hit, back) = if self.building {
                    let sample = transfer(&optics, uv);
                    if full {
                        self.map.push(sample);
                    }
                    sample
                } else {
                    self.map[i]
                };
                let rgb = tonemap(&optics, radiance(&optics, uv, hit, back)) * 255.0;
                let pixel = pixel(rgb);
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

        // Present whole lighting epochs, including the transition from a
        // preview to the final map. A resize must not erase the last good
        // view while the next frame is still in flight.
        if self.cursor < count {
            return Ok(CpuUpdate::Pending);
        }
        // Report the actual source grid to the HUD and benchmark; don't
        // stretch a coarse pass into a full-sized intermediate canvas.
        resize(canvas, cols as u32, rows as u32);
        upload(&self.context, &self.rgba, cols)?;
        if full {
            self.building = false;
        } else {
            self.stride = self.stride.div_ceil(2);
        }
        self.cursor = 0;
        Ok(
            if self.building || (changed && preview_in_flight) || !same_light(&frame, &p) {
                CpuUpdate::Pending
            } else {
                CpuUpdate::Presented
            },
        )
    }
}

fn image_plane(frame: &Params, cols: usize, rows: usize) -> impl Fn(usize) -> Vec2 {
    let dx = 2.0 * frame.view.x / (frame.view.y * cols as f32);
    let dy = 2.0 / rows as f32;
    let aspect = frame.view.x / frame.view.y;
    move |i| {
        Vec2::new(
            (i % cols) as f32 * dx + (0.5 * dx - aspect),
            1.0 - (i / cols) as f32 * dy - 0.5 * dy,
        )
    }
}

fn pixel(rgb: horizon_optics::Vec3) -> [u8; 4] {
    [
        (rgb.x + 0.5) as u8,
        (rgb.y + 0.5) as u8,
        (rgb.z + 0.5) as u8,
        255,
    ]
}

fn upload(ctx: &CanvasRenderingContext2d, bytes: &[u8], width: usize) -> Result<(), String> {
    let pixels = ImageData::new_with_u8_clamped_array(Clamped(bytes), width as u32)
        .map_err(|_| "Could not create CPU image")?;
    ctx.put_image_data(&pixels, 0.0, 0.0)
        .map_err(|_| "Could not present CPU image".to_owned())
}
