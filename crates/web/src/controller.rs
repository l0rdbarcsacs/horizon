use crate::{experiments, output, panel, runtime, state::State};
use horizon_physics::{ray, tg};
use leptos::{
    mount::mount_to,
    prelude::{ArcRwSignal, Get, GetUntracked, Set},
};
use std::{
    cell::{Cell, RefCell},
    collections::BTreeSet,
};
use wasm_bindgen::{closure::Closure, JsCast, UnwrapThrowExt};
use wasm_bindgen_futures::spawn_local;
use web_sys::{
    Document, Element, Event, EventTarget, HtmlDialogElement, HtmlElement, HtmlInputElement,
    HtmlSelectElement, KeyboardEvent, MediaQueryList, MouseEvent, Performance, PointerEvent,
    ResizeObserver, WheelEvent, Window,
};

thread_local! {
    static APP: RefCell<App> = RefCell::new(App::new());
    static FRAME: Closure<dyn Fn(f64)> = Closure::new(|now| APP.with_borrow_mut(|app| app.frame(now)));
    static NOTICE_TIMER: Cell<Option<i32>> = const { Cell::new(None) };
    static CLEAR_NOTICE: Closure<dyn Fn()> = Closure::new(|| {
        NOTICE_TIMER.set(None);
        element("notice").set_text_content(None);
    });
}

fn window() -> Window {
    web_sys::window().unwrap_throw()
}
fn document() -> Document {
    window().document().unwrap_throw()
}
fn element(id: &str) -> HtmlElement {
    document()
        .get_element_by_id(id)
        .unwrap_or_else(|| panic!("Missing #{id}"))
        .unchecked_into()
}
fn target(event: &Event) -> Option<Element> {
    event.target()?.dyn_into().ok()
}
fn closest(el: &Element, selector: &str) -> Option<Element> {
    el.closest(selector).unwrap_throw()
}
fn attr(el: &Element, key: &str) -> String {
    el.get_attribute(key).unwrap_or_default()
}
fn flag(el: &Element, key: &str, value: bool) {
    el.set_attribute(key, if value { "true" } else { "false" })
        .unwrap_throw();
}
fn class(el: &Element, key: &str, value: bool) {
    el.class_list().toggle_with_force(key, value).unwrap_throw();
}

/// Device loss can arrive after a paused scene has stopped scheduling frames.
pub(crate) fn request_frame() {
    APP.with_borrow_mut(App::request);
}

pub(crate) fn notice(message: &str) {
    if let Some(timer) = NOTICE_TIMER.take() {
        window().clear_timeout_with_handle(timer);
    }
    element("notice").set_text_content(Some(message));
    CLEAR_NOTICE.with(|clear| {
        NOTICE_TIMER.set(
            window()
                .set_timeout_with_callback_and_timeout_and_arguments_0(
                    clear.as_ref().unchecked_ref(),
                    4500,
                )
                .ok(),
        );
    });
}

// One CSR text node per instrument. The shell, canvas and native controls retain
// their identity through clock ticks and renderer replacements.
fn instrument<T: Copy + Send + Sync + 'static>(
    id: &str,
    initial: T,
    format: fn(T) -> String,
) -> ArcRwSignal<T> {
    let node = element(id);
    node.set_text_content(None);
    let signal = ArcRwSignal::new(initial);
    let read = signal.read_only();
    mount_to(node, move || move || format(read.get())).forget();
    signal
}

#[derive(Clone, Copy)]
struct Contact {
    id: i32,
    x: f64,
    y: f64,
}
impl Contact {
    fn distance(self, other: Self) -> f64 {
        (self.x - other.x).hypot(self.y - other.y)
    }
}

struct App {
    state: State,
    stage: HtmlElement,
    panel: HtmlElement,
    overlay: HtmlElement,
    timeline: HtmlInputElement,
    speed: HtmlSelectElement,
    clock: ArcRwSignal<f64>,
    proper: ArcRwSignal<f64>,
    readout: ArcRwSignal<(f64, f64)>,
    engine: ArcRwSignal<(&'static str, u32, u32)>,
    resolution: (u32, u32),
    motion: Option<MediaQueryList>,
    focus_return: Option<HtmlElement>,
    keys: BTreeSet<String>,
    contacts: Vec<Contact>,
    dragging: bool,
    renderer: Option<runtime::Runtime>,
    initializing: bool,
    pending: Option<i32>,
    timer: Performance,
    last_frame: Option<f64>,
    last_ui: f64,
    overlay_html: String,
    benchmark_time: f64,
}

impl App {
    fn new() -> Self {
        let motion = window()
            .match_media("(prefers-reduced-motion: reduce)")
            .ok()
            .flatten();
        let mut state = State::from_url();
        if motion.as_ref().is_some_and(MediaQueryList::matches) {
            state.playing = false;
        }
        Self {
            state,
            stage: element("stage"),
            panel: element("panel"),
            overlay: element("overlay"),
            timeline: element("timeline").unchecked_into(),
            speed: element("speed").unchecked_into(),
            clock: instrument("clock", 0., |t| format!("{t:.2} t_g")),
            proper: instrument("proper", 0_f64, |t| {
                if t != 0. && !(0.01..1e7).contains(&t) {
                    format!("{t:.2e} s")
                } else {
                    format!("{t:.2} s")
                }
            }),
            readout: instrument("readout", (0., 0.), |(r, fov)| {
                format!("r {r:.2} r_g  ·  FOV {fov:.1}°")
            }),
            engine: instrument("engine", ("Initializing", 0, 0), |(name, w, h)| {
                if w == 0 {
                    name.to_owned()
                } else {
                    format!("{name}  ·  {w} × {h}")
                }
            }),
            resolution: (0, 0),
            motion,
            focus_return: None,
            keys: BTreeSet::new(),
            contacts: Vec::new(),
            dragging: false,
            renderer: None,
            initializing: false,
            pending: None,
            timer: window().performance().unwrap_throw(),
            last_frame: None,
            last_ui: f64::NEG_INFINITY,
            overlay_html: String::new(),
            benchmark_time: 0.,
        }
    }

    fn playback(&self) {
        let playing = self.state.playing;
        class(&document().body().unwrap_throw(), "paused", !playing);
        let label = if playing { "Pause" } else { "Play" };
        let play = element("play");
        play.set_attribute("aria-label", label).unwrap_throw();
        play.set_attribute(
            "title",
            if playing {
                "Pause (Space)"
            } else {
                "Play (Space)"
            },
        )
        .unwrap_throw();
    }

    fn sheet(&self, open: bool) {
        let toggle = element("panel-toggle");
        let open = open && toggle.client_width() > 0;
        class(&document().body().unwrap_throw(), "panel-open", open);
        flag(&toggle, "aria-expanded", open);
    }

    fn focus_layout(&mut self, active: bool) {
        self.clear_input();
        let button = self
            .stage
            .query_selector("[data-action=focus]")
            .unwrap_throw()
            .unwrap_throw();
        flag(&button, "aria-pressed", active);
        let title = if active {
            "Exit focus view (F or Esc)"
        } else {
            "Enter focus view (F)"
        };
        button.set_attribute("title", title).unwrap_throw();
        class(&document().body().unwrap_throw(), "focus-view", active);
        self.resize();
    }

    fn toggle_focus(&mut self) {
        if let Some(previous) = self.focus_return.take() {
            self.focus_layout(false);
            // The panel can be rebuilt, or the canvas replaced on device loss.
            if previous.is_connected() && previous.offset_width() > 0 {
                let _ = previous.focus();
            } else {
                let _ = element("sky").focus();
            }
            return;
        }
        let previous = document()
            .active_element()
            .filter(|el| el.tag_name() != "BODY")
            .and_then(|el| el.dyn_into::<HtmlElement>().ok())
            .unwrap_or_else(|| element("sky"));
        let toggle = element("panel-toggle");
        self.focus_return = Some(
            if self.panel.contains(Some(&previous)) && toggle.client_width() > 0 {
                toggle
            } else {
                previous
            },
        );
        self.sheet(false);
        self.focus_layout(true);
        // Give Space and Enter to the live canvas, not a now-hidden control.
        let _ = element("sky").focus();
    }

    fn reveal_inspector(&mut self) {
        if self.focus_return.take().is_some() {
            self.focus_layout(false);
        }
        let _ = element("sky").focus();
    }

    fn rebuild(&mut self, top: bool) {
        let s = &self.state;
        document()
            .body()
            .unwrap_throw()
            .set_attribute("data-mode", &s.mode)
            .unwrap_throw();
        let modes = document()
            .query_selector_all("[data-action=mode]")
            .unwrap_throw();
        for i in 0..modes.length() {
            let button: Element = modes.item(i).unwrap_throw().unchecked_into();
            let selected = attr(&button, "data-value") == s.mode;
            class(&button, "active", selected);
            flag(&button, "aria-pressed", selected);
        }
        self.timeline.set_max(&experiments::duration(s).to_string());
        self.speed.set_value(&s.speed.to_string());
        let scroll = if top { 0 } else { self.panel.scroll_top() };
        let old_details = (!top).then(|| self.panel.query_selector_all("details").unwrap_throw());
        self.panel.set_inner_html(&panel::html(s));
        if let Some(old) = old_details {
            let details = self.panel.query_selector_all("details").unwrap_throw();
            for i in 0..old.length().min(details.length()) {
                if old
                    .item(i)
                    .unwrap_throw()
                    .unchecked_into::<Element>()
                    .has_attribute("open")
                {
                    details
                        .item(i)
                        .unwrap_throw()
                        .unchecked_into::<Element>()
                        .set_attribute("open", "")
                        .unwrap_throw();
                }
            }
        }
        self.panel.set_scroll_top(scroll);
        self.playback();
        self.invalidate();
    }

    fn instruments(&mut self, now: f64) {
        let s = &self.state;
        // Read geometry before changing any controls. The optical overlay
        // still tracks the camera when the instrument panels are hidden.
        let aspect = self.stage.client_width() as f64 / self.stage.client_height().max(1) as f64;
        let html = panel::overlay(s, aspect);
        if self.focus_return.is_none() {
            self.timeline.set_value_as_number(s.time);
            self.clock.set(s.time);
            self.proper.set(s.proper * tg(s.mass));
            let readout = (s.cam.radius, s.cam.fov.to_degrees());
            if self.readout.get_untracked() != readout {
                self.readout.set(readout);
            }
            panel::update(s);
        }
        if html != self.overlay_html {
            self.overlay.set_inner_html(&html);
            self.overlay_html = html;
        }
        self.last_ui = now;
    }

    fn request(&mut self) {
        if self.pending.is_none() && !document().hidden() {
            self.pending = Some(FRAME.with(|cb| {
                window()
                    .request_animation_frame(cb.as_ref().unchecked_ref())
                    .unwrap_throw()
            }));
        }
    }

    fn invalidate(&mut self) {
        self.last_ui = f64::NEG_INFINITY;
        self.request();
    }

    fn resize(&mut self) {
        experiments::fit_flash(&mut self.state);
        self.invalidate();
    }

    fn initialize(&mut self) {
        if self.initializing || document().hidden() {
            return;
        }
        self.initializing = true;
        spawn_local(async {
            let renderer = runtime::new().await;
            APP.with_borrow_mut(|app| {
                if attr(&renderer.canvas(), "data-engine") == "unavailable" {
                    app.cancel_run();
                    app.state.playing = false;
                    app.playback();
                    app.engine.set(("Canvas unavailable", 0, 0));
                    notice(
                        "Canvas unavailable. Enable browser graphics and reload to render the sky.",
                    );
                } else {
                    app.renderer = Some(renderer);
                }
                app.initializing = false;
                app.last_frame = None;
                app.invalidate();
            });
        });
    }

    fn clear_input(&mut self) {
        self.keys.clear();
        self.contacts.clear();
        self.dragging = false;
    }

    fn visibility(&mut self) {
        self.last_frame = None;
        if document().hidden() {
            self.clear_input();
            self.state.perf.suspend();
            if let Some(id) = self.pending.take() {
                let _ = window().cancel_animation_frame(id);
            }
        } else {
            if self.renderer.is_none() {
                self.initialize();
            }
            self.invalidate();
        }
    }

    fn frame(&mut self, now: f64) {
        self.pending = None;
        if document().hidden() {
            return;
        }
        if self.renderer.is_none() {
            self.instruments(now);
            return;
        }
        let dt = self
            .last_frame
            .replace(now)
            .map_or(0., |last| ((now - last) * 0.001).max(0.));
        let playing = self.state.playing;
        let running = self.state.perf.running();
        if playing && dt > 0. {
            self.state.tick(dt);
        }
        if running {
            // A reproducible moving view exercises the geodesic pass, not just the cached shade pass.
            self.benchmark_time += dt;
            let pan = 0.14 * (self.benchmark_time * 1.2).sin();
            self.state
                .adjust("yaw", (self.state.cam.velocity.asin() + pan).to_degrees());
        } else if !self.keys.is_empty() {
            self.fly(dt.min(0.1));
        }
        let renderer = self.renderer.as_mut().unwrap_throw();
        let start = self.timer.now();
        if let Err(message) = renderer.draw(&self.state, now) {
            self.renderer = None;
            self.resolution = (0, 0);
            self.engine.set(("Reconnecting", 0, 0));
            self.state.perf.suspend();
            notice(&format!("Renderer interrupted: {message}. Reconnecting…"));
            self.initialize();
            return;
        }
        let cpu_ms = self.timer.now() - start;
        let canvas = renderer.canvas();
        let (w, h) = (canvas.width(), canvas.height());
        let name = renderer.name();
        let refining = renderer.needs_frame();
        if (w, h) != self.resolution {
            self.engine.set((name, w, h));
            self.resolution = (w, h);
        }
        self.state.perf.record(now, cpu_ms, w, h, name);
        if running && !self.state.perf.running() {
            self.state.playing = false;
            self.rebuild(false);
            notice("Benchmark complete. Export JSON to save the measurements.");
        }
        if playing != self.state.playing {
            self.playback();
            self.last_ui = f64::NEG_INFINITY;
        }
        // Update the HUD at a readable cadence; input always bypasses this throttle.
        if self.last_ui.is_infinite()
            || ((playing || running || !self.keys.is_empty()) && now - self.last_ui >= 40.)
        {
            self.instruments(now);
        }
        if self.state.playing || self.state.perf.running() || !self.keys.is_empty() || refining {
            self.request();
        } else {
            self.last_frame = None;
            self.state.perf.suspend();
        }
    }

    fn cancel_run(&mut self) {
        if self.state.perf.running() {
            self.state.perf = output::Perf::default();
            self.state.playing = false;
            self.rebuild(false);
            notice("Benchmark stopped.");
        }
    }

    fn toggle(&mut self) {
        if self.state.perf.running() {
            self.cancel_run();
            return;
        }
        self.state.playing = !self.state.playing;
        self.last_frame = None;
        self.playback();
        self.invalidate();
    }

    fn set_control(&mut self, el: &Element, key: &str, value: &str, rebuild: bool) {
        if key == "sample" {
            panel::project(&self.state);
            return;
        }
        self.cancel_run();
        let was_playing = self.state.playing;
        self.state.set(key, value);
        if key == "rotation" || key == "reference_radius" {
            panel::update(&self.state);
            return;
        }
        let preset = matches!(key, "mode" | "experiment");
        if preset && self.motion.as_ref().is_some_and(MediaQueryList::matches) {
            self.state.playing = false;
        }
        if preset || rebuild {
            let restore =
                self.panel.contains(Some(el)) && document().active_element().as_ref() == Some(el);
            self.rebuild(preset);
            if restore {
                let mut selector = format!("[data-key='{key}']");
                if el.has_attribute("data-value") {
                    selector.push_str(&format!("[data-value='{value}']"));
                }
                if let Ok(Some(next)) = self.panel.query_selector(&selector) {
                    let _ = next.unchecked_into::<HtmlElement>().focus();
                }
            }
        } else {
            if was_playing != self.state.playing {
                self.playback();
            }
            self.invalidate();
        }
    }

    fn action(&mut self, button: &Element, action: &str) {
        let value = attr(button, "data-value");
        match action {
            "play" => self.toggle(),
            "focus" => self.toggle_focus(),
            "scene" => {
                close_dialog(button);
                self.clear_input();
                self.last_frame = None;
                if self.state.perf.running() {
                    self.state.perf = output::Perf::default();
                    self.state.playing = false;
                }
                self.state.scene(&value);
                if self.motion.as_ref().is_some_and(MediaQueryList::matches) {
                    self.state.playing = false;
                }
                self.rebuild(true);
            }
            "panel" => self.sheet(
                !document()
                    .body()
                    .unwrap_throw()
                    .class_list()
                    .contains("panel-open"),
            ),
            "mode" => {
                self.set_control(button, "mode", &value, true);
                self.sheet(matches!(
                    value.as_str(),
                    "experiments" | "benchmark" | "observatory"
                ));
            }
            "set" => self.set_control(button, &attr(button, "data-key"), &value, true),
            "reset" => {
                let mode = std::mem::take(&mut self.state.mode);
                let experiment = self.state.experiment;
                self.state = State {
                    experiment,
                    ..State::default()
                };
                self.state.set("mode", &mode);
                if self.motion.as_ref().is_some_and(MediaQueryList::matches) {
                    self.state.playing = false;
                }
                self.last_frame = None;
                self.clear_input();
                self.rebuild(true);
            }
            "inspect" => {
                self.cancel_run();
                self.state.playing = false;
                if self.state.mode != "experiments" {
                    self.state.mode = "lab".into();
                }
                self.sheet(false);
                self.rebuild(true);
                self.reveal_inspector();
                notice("Tap a photon to trace its path, or press Enter for the center.");
            }
            "benchmark" => {
                if self.renderer.is_none() {
                    notice("A running renderer is required to measure performance.");
                    return;
                }
                self.clear_input();
                self.benchmark_time = 0.;
                self.last_frame = None;
                self.state.set("observer", "orbit");
                self.state.set("time", "0");
                self.state.selected = None;
                self.state.trace = None;
                self.state.playing = true;
                self.state.perf.start();
                self.rebuild(false);
            }
            "help" | "export" | "views" => {
                self.clear_input();
                if action == "views" {
                    self.sheet(false);
                }
                // Pin the native dialog's return target even on platforms
                // where a pointer click does not focus the invoking button.
                let _ = button.unchecked_ref::<HtmlElement>().focus();
                let dialog: HtmlDialogElement =
                    element(&format!("{action}-dialog")).unchecked_into();
                if dialog.show_modal().is_err() {
                    notice("Unable to open this dialog.");
                }
            }
            "close" => close_dialog(button),
            "share" | "copy" | "png" | "exr" | "json" | "csv" => {
                close_dialog(button);
                if self.renderer.is_none() && matches!(action, "png" | "exr") {
                    notice("Wait for the renderer to start before exporting an image.");
                    return;
                }
                let canvas = element("sky").unchecked_into();
                let command = if action == "copy" { "share" } else { action };
                match output::perform(command, &self.state, &canvas) {
                    Ok(message) | Err(message) => notice(&message),
                }
            }
            _ => {}
        }
    }

    fn pick(&mut self, u: f64, v: f64) {
        self.cancel_run();
        self.state.playing = false;
        // Entering the inspector must not apply a mode preset: the ray belongs to the displayed camera.
        if self.state.mode != "experiments" {
            self.state.mode = "lab".into();
        }
        self.state.selected = Some([u, v]);
        self.state.trace = Some(ray::trace(&self.state.cam, u, v));
        // Resolve the ray before changing aspect; auto-fit must not move it.
        self.reveal_inspector();
        self.rebuild(true);
        self.sheet(true);
    }

    fn zoom(&mut self, factor: f64) {
        let angle = (factor * (self.state.cam.fov * 0.5).tan()).atan() * 2.;
        self.state.adjust("fov", angle.to_degrees());
    }

    fn fly(&mut self, seconds: f64) {
        let axis = |positive: &str, negative: &str| {
            (i8::from(self.keys.contains(positive)) - i8::from(self.keys.contains(negative))) as f64
                * seconds
        };
        let radial = axis("KeyS", "KeyW");
        let orbit = axis("KeyD", "KeyA");
        let yaw = axis("ArrowRight", "ArrowLeft");
        let pitch = axis("ArrowUp", "ArrowDown");
        let zoom = axis("Minus", "Equal");
        let cam = self.state.cam;
        if radial != 0. {
            self.state
                .adjust("radius", cam.radius * (radial * 0.6).exp());
        }
        if orbit != 0. {
            self.state
                .adjust("azimuth", wrap(cam.azimuth.to_degrees() + orbit * 55.));
        }
        if yaw != 0. {
            self.state
                .adjust("yaw", wrap(cam.yaw.to_degrees() + yaw * 45.));
        }
        if pitch != 0. {
            self.state
                .adjust("pitch", cam.pitch.to_degrees() + pitch * 45.);
        }
        if zoom != 0. {
            self.zoom(zoom.exp());
        }
    }

    fn pointer(&mut self, event: &PointerEvent) {
        let point = Contact {
            id: event.pointer_id(),
            x: event.client_x() as f64,
            y: event.client_y() as f64,
        };
        let kind = event.type_();
        if kind == "pointerdown" {
            if event.button() != 0
                || self.contacts.len() == 2
                || !target(event).is_some_and(|el| el.id() == "sky")
            {
                return;
            }
            self.cancel_run();
            self.dragging = !self.contacts.is_empty();
            let _ = self.stage.set_pointer_capture(point.id);
            self.contacts.push(point);
            return;
        }
        let Some(i) = self.contacts.iter().position(|p| p.id == point.id) else {
            return;
        };
        let old = self.contacts[i];
        if kind == "pointermove" {
            if !self.dragging && old.distance(point) < 5. {
                return;
            }
            self.dragging = true;
            if self.contacts.len() == 2 {
                let other = self.contacts[1 - i];
                self.zoom(old.distance(other).max(5.) / point.distance(other).max(5.));
            } else {
                let unit = 150. / self.stage.client_height().max(1) as f64;
                let cam = self.state.cam;
                if old.x != point.x {
                    self.state.adjust(
                        "azimuth",
                        wrap(cam.azimuth.to_degrees() + (old.x - point.x) * unit),
                    );
                }
                if old.y != point.y {
                    self.state.adjust(
                        "inclination",
                        cam.inclination.to_degrees() + (old.y - point.y) * unit,
                    );
                }
            }
            self.contacts[i] = point;
            self.invalidate();
        } else {
            self.contacts.swap_remove(i);
            if kind != "pointerup" || self.dragging || old.distance(point) >= 5. {
                return;
            }
            let rect = element("sky").get_bounding_client_rect();
            let x = point.x - rect.left();
            let y = point.y - rect.top();
            if x >= 0. && x < rect.width() && y >= 0. && y < rect.height() {
                self.pick(
                    (2. * x - rect.width()) / rect.height(),
                    1. - 2. * y / rect.height(),
                );
            }
        }
    }
}

fn wrap(degrees: f64) -> f64 {
    (degrees + 180.).rem_euclid(360.) - 180.
}
fn close_dialog(el: &Element) {
    if let Some(dialog) = closest(el, "dialog") {
        dialog.unchecked_into::<HtmlDialogElement>().close();
    }
}

fn click(event: Event) {
    let Some(el) = target(&event) else {
        return;
    };
    if let Some(button) = closest(&el, "[data-action]") {
        let action = attr(&button, "data-action");
        APP.with_borrow_mut(|app| app.action(&button, &action));
    } else if let Some(dialog) = el.dyn_ref::<HtmlDialogElement>() {
        let rect = dialog.get_bounding_client_rect();
        let mouse = event.unchecked_into::<MouseEvent>();
        let (x, y) = (mouse.client_x() as f64, mouse.client_y() as f64);
        if x < rect.left() || x > rect.right() || y < rect.top() || y > rect.bottom() {
            dialog.close();
        }
    }
}

fn control(event: Event) {
    let Some(el) = target(&event) else {
        return;
    };
    let Some(key) = el.get_attribute("data-key") else {
        return;
    };
    if let Some(select) = el.dyn_ref::<HtmlSelectElement>() {
        if event.type_() == "change" {
            APP.with_borrow_mut(|app| app.set_control(&el, &key, &select.value(), key != "speed"));
        }
    } else if let Some(input) = el.dyn_ref::<HtmlInputElement>() {
        if event.type_() == "change" {
            if key == "mass" && input.type_() == "number" {
                APP.with_borrow(|app| input.set_value_as_number(app.state.mass));
            }
            return;
        }
        let toggle = input.type_() == "checkbox";
        let value = if toggle {
            u8::from(input.checked()).to_string()
        } else {
            input.value()
        };
        if !value.is_empty() {
            APP.with_borrow_mut(|app| app.set_control(&el, &key, &value, toggle));
        }
    }
}

fn keyboard(event: Event) {
    let event = event.unchecked_into::<KeyboardEvent>();
    let mut code = event.code();
    match code.as_str() {
        "NumpadAdd" => code = "Equal".into(),
        "NumpadSubtract" => code = "Minus".into(),
        _ => {}
    }
    if event.type_() == "keyup" {
        APP.with_borrow_mut(|app| {
            if app.keys.remove(&code) {
                app.invalidate();
            }
        });
        return;
    }
    if event.ctrl_key()
        || event.alt_key()
        || event.meta_key()
        || event.is_composing()
        || event.default_prevented()
    {
        return;
    }
    let Some(el) = target(&event) else {
        return;
    };
    if closest(&el, "dialog, input, select, textarea, [contenteditable]").is_some() {
        return;
    }
    let native = closest(&el, "button, a").is_some();
    match code.as_str() {
        "Space" if !native => {
            event.prevent_default();
            if !event.repeat() {
                APP.with_borrow_mut(App::toggle);
            }
        }
        "Enter" if matches!(el.id().as_str(), "stage" | "sky") && !event.repeat() => {
            APP.with_borrow_mut(|app| app.pick(0., 0.))
        }
        "KeyF" => {
            event.prevent_default();
            if !event.repeat() {
                APP.with_borrow_mut(App::toggle_focus);
            }
        }
        "Escape" if !event.repeat() => APP.with_borrow_mut(|app| {
            if app.focus_return.is_some() {
                app.toggle_focus();
            } else {
                app.sheet(false);
            }
        }),
        "KeyW" | "KeyA" | "KeyS" | "KeyD" | "ArrowLeft" | "ArrowRight" | "ArrowUp"
        | "ArrowDown" | "Equal" | "Minus" => {
            event.prevent_default();
            if !event.repeat() {
                APP.with_borrow_mut(|app| {
                    app.cancel_run();
                    app.keys.insert(code);
                    app.fly(1. / 60.);
                    app.invalidate();
                });
            }
        }
        _ => {}
    }
}

fn wheel(event: Event) {
    if !target(&event).is_some_and(|el| el.id() == "sky") {
        return;
    }
    let wheel = event.unchecked_into::<WheelEvent>();
    wheel.prevent_default();
    let scale = match wheel.delta_mode() {
        1 => 16.,
        2 => 500.,
        _ => 1.,
    };
    APP.with_borrow_mut(|app| {
        app.cancel_run();
        app.zoom((wheel.delta_y() * scale * 0.0015).clamp(-0.5, 0.5).exp());
        app.invalidate();
    });
}

// All registrations have page lifetime; no new closures are allocated per frame or panel render.
fn listen(target: &EventTarget, events: &[&str], handler: fn(Event)) {
    let cb = Closure::<dyn Fn(Event)>::new(handler);
    for event in events {
        target
            .add_event_listener_with_callback(event, cb.as_ref().unchecked_ref())
            .unwrap_throw();
    }
    cb.forget();
}

pub fn start() {
    console_error_panic_hook::set_once();
    let doc = document();
    listen(&doc, &["click"], click);
    listen(&doc, &["input", "change"], control);
    listen(&doc, &["keydown", "keyup"], keyboard);
    listen(&doc, &["visibilitychange"], |_| {
        APP.with_borrow_mut(App::visibility)
    });
    listen(&window(), &["blur"], |_| {
        APP.with_borrow_mut(App::clear_input)
    });
    listen(&window(), &["resize"], |_| APP.with_borrow_mut(App::resize));
    APP.with_borrow_mut(|app| {
        app.rebuild(true);
        listen(&app.stage, &["wheel"], wheel);
        listen(
            &app.stage,
            &[
                "pointerdown",
                "pointermove",
                "pointerup",
                "pointercancel",
                "lostpointercapture",
            ],
            |e| {
                APP.with_borrow_mut(|app| app.pointer(e.unchecked_ref()));
            },
        );
        if let Some(motion) = &app.motion {
            listen(motion, &["change"], |_| {
                APP.with_borrow_mut(|app| {
                    if app.motion.as_ref().is_some_and(MediaQueryList::matches) {
                        app.cancel_run();
                        app.state.playing = false;
                        app.playback();
                        app.invalidate();
                    }
                })
            });
        }
        let resize = Closure::<dyn Fn()>::new(|| APP.with_borrow_mut(App::resize));
        if let Ok(observer) = ResizeObserver::new(resize.as_ref().unchecked_ref()) {
            observer.observe(&app.stage);
            resize.forget();
        }
        app.initialize();
    });
}
