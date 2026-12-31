use crate::{experiments, output, panel, radio, runtime, state::State};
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
    static HUD_UNTIL: Cell<Option<f64>> = const { Cell::new(None) };
    static HUD_TIMER: Closure<dyn Fn()> = Closure::new(|| {
        if APP.with_borrow(|app| app.moving() || !app.contacts.is_empty()) {
            wake_hud();
        }
        let remaining = HUD_UNTIL.get().unwrap_throw() - js_sys::Date::now();
        if remaining > 0. {
            schedule_idle(remaining.ceil() as i32);
        } else {
            HUD_UNTIL.set(None);
            class(&document().body().unwrap_throw(), "hud-idle", true);
        }
    });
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

// One timeout, even on a stationary, paused canvas. Pointer motion updates
// the deadline without churning timers or starting a render loop.
fn schedule_idle(delay: i32) {
    HUD_TIMER.with(|cb| {
        window()
            .set_timeout_with_callback_and_timeout_and_arguments_0(
                cb.as_ref().unchecked_ref(),
                delay,
            )
            .unwrap_throw();
    });
}

fn wake_hud() {
    const DELAY: i32 = 3000;
    let until = js_sys::Date::now() + f64::from(DELAY);
    if HUD_UNTIL.replace(Some(until)).is_none() {
        class(&document().body().unwrap_throw(), "hud-idle", false);
        schedule_idle(DELAY);
    }
}

fn export_options(s: &State) {
    element("export-dialog")
        .query_selector("[data-action=png]")
        .unwrap_throw()
        .unwrap_throw()
        .unchecked_into::<HtmlElement>()
        .set_hidden(s.mode == "echoes" && s.echo_view == 1);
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

// Only timed feedback belongs to the previous interaction. Leave persistent
// render and instrument status alone.
fn dismiss_notice() {
    if let Some(timer) = NOTICE_TIMER.take() {
        window().clear_timeout_with_handle(timer);
        element("notice").set_text_content(None);
    }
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

// A thrust can be held by several independent fingers or by a focused
// button's activation key. Releasing one must not release another.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Press {
    Pointer(i32),
    Space,
    Enter,
}

impl Press {
    fn activation(code: &str) -> Option<Self> {
        match code {
            "Space" => Some(Self::Space),
            "Enter" => Some(Self::Enter),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
struct Ruler {
    max: f64,
    separation: Option<f64>,
}

struct App {
    state: State,
    stage: HtmlElement,
    panel: HtmlElement,
    overlay: HtmlElement,
    timeline: HtmlInputElement,
    ruler: Option<Ruler>,
    speed: HtmlSelectElement,
    clock: ArcRwSignal<f64>,
    proper: ArcRwSignal<f64>,
    readout: ArcRwSignal<(f64, f64)>,
    attitude: ArcRwSignal<Option<(f64, f64, f64)>>,
    engine: ArcRwSignal<(&'static str, u32, u32)>,
    resolution: (u32, u32),
    motion: Option<MediaQueryList>,
    focus_return: Option<(HtmlElement, bool)>,
    keys: BTreeSet<String>,
    thrust: Vec<(Press, String)>,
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
            ruler: None,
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
            attitude: instrument("attitude", None, |angles| {
                angles.map_or_else(String::new, |(yaw, pitch, roll)| {
                    format!("Yaw {yaw:.1}° · Pitch {pitch:.1}° · Roll {roll:.1}°")
                })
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
            thrust: Vec::new(),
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

    fn sheet_open(&self) -> bool {
        document()
            .body()
            .unwrap_throw()
            .class_list()
            .contains("panel-open")
    }

    fn sheet(&mut self, open: bool) {
        if !open
            && document()
                .active_element()
                .is_some_and(|el| self.panel.contains(Some(&el)))
        {
            let _ = element("panel-toggle").focus();
        }
        class(&document().body().unwrap_throw(), "panel-open", open);
        flag(&element("panel-toggle"), "aria-expanded", open);
        self.resize();
    }

    fn mode_sheet(&mut self) {
        let full_width = document().document_element().unwrap_throw().client_width() > 960;
        self.sheet(
            matches!(
                self.state.mode.as_str(),
                "lab" | "experiments" | "benchmark" | "sky"
            ) || (self.state.is_radio() && full_width),
        );
    }

    fn toggle_sheet(&mut self) {
        if self.focus_return.is_some() {
            self.toggle_focus();
            self.sheet(true);
        } else {
            self.sheet(!self.sheet_open());
        }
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
        dismiss_notice();
        if let Some((previous, open)) = self.focus_return.take() {
            self.focus_layout(false);
            self.sheet(open);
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
        self.focus_return = Some((previous, self.sheet_open()));
        self.sheet(false);
        self.focus_layout(true);
        // Give Space and Enter to the live canvas, not a now-hidden control.
        let _ = element("sky").focus();
    }

    fn reveal_inspector(&mut self) {
        self.clear_input();
        if self.focus_return.take().is_some() {
            self.focus_layout(false);
        }
        self.state.inspect();
        self.rebuild(true);
        self.sheet(true);
        let _ = element("sky").focus();
    }

    // The slider measures coordinate time, not the detector's proper seconds.
    // Its calibration is independent of playback, mass and the camera.
    fn calibrate_timeline(&mut self) {
        let max = experiments::duration(&self.state);
        let separation = (self.state.mode == "echoes").then_some(self.state.separation);
        let previous = self.ruler.replace(Ruler { max, separation });
        if previous == self.ruler {
            return;
        }
        if previous.is_none_or(|old| old.max != max) {
            self.timeline.set_max(&max.to_string());
            self.timeline.set_value_as_number(self.state.time);
            let quarter = max / 4.;
            let digits = if quarter.fract() == 0. { 0 } else { 2 };
            element("time-labels").set_inner_html(&format!(
                "<span>0</span><span>{quarter:.digits$}</span><span>{:.digits$}</span>\
                 <span>{:.digits$}</span><span>{max:.digits$} t_g</span>",
                2. * quarter,
                3. * quarter,
            ));
        }
        if previous.is_none_or(|old| old.separation.is_some() != separation.is_some()) {
            element("arrival-marks").set_hidden(separation.is_none());
        }
        if separation.is_some() {
            let flash = self.state.flash();
            for (id, travel) in [
                ("arrival-mark-a", flash.a.travel),
                ("arrival-mark-b", flash.b.travel),
            ] {
                element(id)
                    .set_attribute("style", &format!("left: {}%", 100. * travel / max))
                    .unwrap_throw();
            }
        }
    }

    fn rebuild(&mut self, top: bool) {
        self.calibrate_timeline();
        let s = &self.state;
        document()
            .body()
            .unwrap_throw()
            .set_attribute("data-mode", &s.mode)
            .unwrap_throw();
        let modes = document()
            .query_selector_all("#modes [data-action=mode]")
            .unwrap_throw();
        for i in 0..modes.length() {
            let button: Element = modes.item(i).unwrap_throw().unchecked_into();
            let selected = attr(&button, "data-value")
                == match s.mode.as_str() {
                    "oracle" | "sky" => "observatory",
                    mode => mode,
                };
            class(&button, "active", selected);
            flag(&button, "aria-pressed", selected);
        }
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
        class(&document().body().unwrap_throw(), "free-flight", s.free);
        let flight = document()
            .query_selector_all("button[data-key=free]")
            .unwrap_throw();
        for i in 0..flight.length() {
            let button: Element = flight.item(i).unwrap_throw().unchecked_into();
            flag(
                &button,
                "aria-pressed",
                (attr(&button, "data-value") == "1") == s.free,
            );
        }
        if top {
            export_options(s);
            let export = document()
                .query_selector(".export-button")
                .unwrap_throw()
                .unwrap_throw();
            let label = if s.is_radio() {
                "Export visibility JSON"
            } else {
                "Export"
            };
            export.set_attribute("aria-label", label).unwrap_throw();
            export.set_attribute("title", label).unwrap_throw();
            if s.is_radio() {
                export.remove_attribute("aria-haspopup").unwrap_throw();
                export.remove_attribute("aria-controls").unwrap_throw();
                element("radio-stage").set_scroll_top(0);
            } else {
                export
                    .set_attribute("aria-haspopup", "dialog")
                    .unwrap_throw();
                export
                    .set_attribute("aria-controls", "export-dialog")
                    .unwrap_throw();
            }
        }
        self.playback();
        self.invalidate();
    }

    fn instruments(&mut self, now: f64) {
        let s = &self.state;
        // Read geometry before changing any controls. The optical overlay
        // still tracks the camera when the instrument panels are hidden.
        let aspect = self.stage.client_width() as f64 / self.stage.client_height().max(1) as f64;
        let html = panel::overlay(s, aspect);
        if s.mode == "echoes" {
            crate::echoes::update(s);
        }
        if self.focus_return.is_none() {
            self.timeline.set_value_as_number(s.time);
            self.clock.set(s.time);
            self.proper.set(s.proper * tg(s.mass));
            let readout = (s.cam.radius, s.cam.fov.to_degrees());
            if self.readout.get_untracked() != readout {
                self.readout.set(readout);
            }
            let attitude = s.free.then(|| {
                (
                    s.cam.yaw.to_degrees(),
                    s.cam.pitch.to_degrees(),
                    s.cam.roll.to_degrees(),
                )
            });
            if self.attitude.get_untracked() != attitude {
                self.attitude.set(attitude);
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
        if self.initializing || document().hidden() || self.state.is_radio() {
            return;
        }
        self.initializing = true;
        spawn_local(async {
            let renderer = runtime::new().await;
            APP.with_borrow_mut(|app| {
                if attr(&renderer.canvas(), "data-engine") == "unavailable" {
                    app.cancel_run();
                    if app.state.mode != "echoes" {
                        app.state.playing = false;
                        app.playback();
                    }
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

    fn moving(&self) -> bool {
        !self.keys.is_empty() || !self.thrust.is_empty()
    }

    fn clear_input(&mut self) {
        self.keys.clear();
        self.thrust.clear();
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
        // The interferometer reads the scientific kernel on the CPU. Do not
        // allocate a swapchain or continuously redraw an invisible sky.
        if self.state.is_radio() {
            radio::update(&self.state);
            return;
        }
        // The SVG trajectory and clocks remain interactive independently of
        // a sky renderer that is still starting or recovering a lost device.
        if self.renderer.is_none() && self.state.mode != "echoes" {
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
        } else if self.moving() {
            self.fly(dt.min(0.1));
        }
        let mut refining = false;
        if let Some(renderer) = &mut self.renderer {
            let start = self.timer.now();
            if let Err(message) = renderer.draw(&self.state, now) {
                self.renderer = None;
                self.resolution = (0, 0);
                self.engine.set(("Reconnecting", 0, 0));
                self.state.perf.suspend();
                notice(&format!("Renderer interrupted: {message}. Reconnecting…"));
                self.initialize();
                self.invalidate();
                return;
            }
            let cpu_ms = self.timer.now() - start;
            let canvas = renderer.canvas();
            let (w, h) = (canvas.width(), canvas.height());
            let name = renderer.name();
            refining = renderer.needs_frame();
            if (w, h) != self.resolution {
                self.engine.set((name, w, h));
                self.resolution = (w, h);
            }
            if renderer.submitted() {
                self.state.perf.record(now, cpu_ms, w, h, name);
            }
        }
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
            || ((playing || running || self.moving()) && now - self.last_ui >= 40.)
        {
            self.instruments(now);
        }
        if self.state.playing || self.state.perf.running() || self.moving() || refining {
            self.request();
        } else {
            self.last_frame = None;
            self.state.perf.suspend();
        }
    }

    fn cancel_run(&mut self) {
        if self.state.perf.running() {
            self.state.perf.cancel();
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
        self.set_playing(!self.state.playing);
    }

    fn set_playing(&mut self, playing: bool) {
        self.state.playing = playing;
        self.last_frame = None;
        self.playback();
        self.invalidate();
    }

    fn restore_control(&self, el: &Element, key: &str, value: &str) {
        let find = |selector: &str| self.panel.query_selector(selector).ok().flatten();
        let next = if let Some(step) = el.get_attribute("data-step") {
            // The destination value changes with every step. At a boundary
            // the disabled arrow is no longer a focus target.
            find(&format!(
                "button[data-key=experiment][data-step='{step}']:enabled"
            ))
            .or_else(|| find("select[data-key=experiment]"))
        } else if el.has_attribute("data-value") {
            find(&format!(
                "button[data-key='{key}'][data-value='{value}']:not([data-step])"
            ))
        } else {
            find(&format!("{}[data-key='{key}']", el.local_name()))
        };
        if let Some(next) = next {
            let _ = next.unchecked_into::<HtmlElement>().focus();
        }
    }

    fn set_control(&mut self, el: &Element, key: &str, value: &str, rebuild: bool) {
        if key == "sample" {
            if self.state.trace.is_none() {
                return;
            }
            self.state.ray_sample = value.parse().ok();
            if el.has_attribute("data-value") {
                element("dial-sample")
                    .unchecked_into::<HtmlInputElement>()
                    .set_value(value);
            }
            panel::project(&self.state);
            return;
        }
        let preset = matches!(key, "mode" | "experiment");
        if preset || matches!(key, "free" | "echo_view" | "radio_reset") {
            dismiss_notice();
        }
        self.cancel_run();
        let was_playing = self.state.playing;
        let was_free = self.state.free;
        let was_radio = self.state.is_radio();
        self.state.set(key, value);
        if was_radio && key == "radio_reset" {
            radio::action("radio-reset", &self.state);
        }
        if was_radio && !self.state.is_radio() {
            radio::leave();
            if self.renderer.is_none() {
                self.initialize();
            }
        }
        if (key == "rotation" && self.state.mode != "echoes") || key == "reference_radius" {
            panel::update(&self.state);
            return;
        }
        if preset || was_free != self.state.free || key == "echo_view" {
            self.clear_input();
            self.last_frame = None;
        }
        if key == "separation" {
            self.calibrate_timeline();
        }
        if key == "echo_view" {
            export_options(&self.state);
        }
        if preset && self.motion.as_ref().is_some_and(MediaQueryList::matches) {
            self.state.playing = false;
        }
        if preset || rebuild {
            let restore = self.panel.contains(Some(el))
                && (el.has_attribute("data-step")
                    || document().active_element().as_ref() == Some(el));
            self.rebuild(preset);
            if preset {
                self.mode_sheet();
            }
            if restore {
                self.restore_control(el, key, value);
            }
        } else {
            if was_playing != self.state.playing {
                self.playback();
            }
            self.invalidate();
        }
    }

    fn action(&mut self, button: &Element, action: &str) {
        if action == "cancel-render" {
            output::cancel_render();
            return;
        }
        let value = attr(button, "data-value");
        match action {
            "export" if self.state.is_radio() => radio::action("radio-observation", &self.state),
            "share" | "copy" if self.state.is_radio() && radio::imported() => {
                notice("Imported observations stay on this device. Export visibility JSON to share the data.");
            }
            name if self.state.is_radio() && name.starts_with("radio-") => {
                radio::action(name, &self.state);
            }
            "play" => self.toggle(),
            "emit" if self.state.mode == "echoes" => {
                self.state.set("time", "0");
                self.set_playing(true);
            }
            "focus" => self.toggle_focus(),
            "scene" => {
                close_dialog(button);
                dismiss_notice();
                self.clear_input();
                self.last_frame = None;
                if self.state.perf.running() {
                    self.state.perf.cancel();
                    self.state.playing = false;
                }
                self.state.scene(&value);
                if self.motion.as_ref().is_some_and(MediaQueryList::matches) {
                    self.state.playing = false;
                }
                self.rebuild(true);
            }
            "panel" => self.toggle_sheet(),
            "mode" => self.set_control(button, "mode", &value, true),
            "set" => {
                let key = attr(button, "data-key");
                self.set_control(button, &key, &value, key != "time");
                if key == "free" && self.stage.contains(Some(button)) {
                    let _ = element("sky").focus();
                }
            }
            "reset" => {
                dismiss_notice();
                let mode = std::mem::take(&mut self.state.mode);
                let experiment = self.state.experiment;
                self.state.perf.cancel();
                self.state = State {
                    experiment,
                    perf: std::mem::take(&mut self.state.perf),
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
            "inspect" if self.state.mode != "echoes" => {
                self.cancel_run();
                self.state.playing = false;
                self.reveal_inspector();
                notice("Tap a photon to trace its path, or press Enter for the center.");
            }
            "benchmark" => {
                if self.renderer.is_none() {
                    notice("A running renderer is required to measure performance.");
                    return;
                }
                dismiss_notice();
                self.clear_input();
                self.benchmark_time = 0.;
                self.last_frame = None;
                self.state.set("observer", "orbit");
                self.state.set("time", "0");
                self.state.selected = None;
                self.state.trace = None;
                self.state.ray_sample = None;
                self.state.playing = true;
                self.state.perf.start();
                self.rebuild(false);
            }
            "help" | "export" | "views" => {
                self.clear_input();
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
                if self.renderer.is_none()
                    && self.state.mode != "echoes"
                    && matches!(action, "png" | "exr")
                {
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
        if self.state.mode == "echoes" {
            return;
        }
        dismiss_notice();
        self.cancel_run();
        self.state.playing = false;
        self.state.selected = Some([u, v]);
        self.state.ray_sample = None;
        self.state.trace = Some(ray::trace(&self.state.cam, u, v));
        // Resolve the ray before changing aspect; auto-fit must not move it.
        self.reveal_inspector();
    }

    fn zoom(&mut self, factor: f64) {
        let angle = (factor * (self.state.cam.fov * 0.5).tan()).atan() * 2.;
        self.state.adjust("fov", angle.to_degrees());
    }

    fn press_thrust(&mut self, source: Press, button: &Element) {
        if self.state.free && !self.thrust.iter().any(|(id, _)| *id == source) {
            self.thrust.push((source, attr(button, "data-thrust")));
            self.fly(1. / 60.);
            self.invalidate();
        }
    }

    fn release_thrust(&mut self, source: Press) {
        if let Some(i) = self.thrust.iter().position(|(id, _)| *id == source) {
            self.thrust.swap_remove(i);
            self.invalidate();
        }
    }

    fn rotate_map(&mut self, dx: f64, dy: f64) {
        if dx != 0. {
            self.state
                .adjust("rotation", wrap(self.state.rotation + dx));
        }
        if dy != 0. {
            self.state.adjust("tilt", self.state.tilt + dy);
        }
    }

    fn look(&mut self, yaw: f64, pitch: f64) {
        let cam = self.state.cam;
        if yaw != 0. {
            self.state.adjust("yaw", wrap(cam.yaw.to_degrees() + yaw));
        }
        if pitch != 0. {
            self.state.adjust("pitch", cam.pitch.to_degrees() + pitch);
        }
    }

    fn fly(&mut self, seconds: f64) {
        let held =
            |key: &str| self.keys.contains(key) || self.thrust.iter().any(|(_, code)| code == key);
        let axis = |positive: &str, negative: &str| {
            f64::from(i8::from(held(positive)) - i8::from(held(negative))) * seconds
        };
        let yaw = axis("ArrowRight", "ArrowLeft") * 45.;
        let pitch = axis("ArrowUp", "ArrowDown") * 45.;
        if self.state.mode == "echoes" {
            if self.state.echo_view == 0 {
                self.rotate_map(yaw, pitch);
            }
            return;
        }
        let forward = axis("KeyW", "KeyS");
        let right = axis("KeyD", "KeyA");
        let up = axis("KeyR", "KeyV");
        let roll = axis("KeyQ", "KeyE");
        let zoom = axis("Minus", "Equal");
        self.look(yaw, pitch);
        let cam = self.state.cam;
        if self.state.free {
            if roll != 0. {
                self.state
                    .adjust("roll", wrap(cam.roll.to_degrees() + roll * 60.));
            }
            if forward != 0. || right != 0. || up != 0. {
                self.state
                    .fly_local(forward * 0.45, right * 0.45, up * 0.45);
            }
        } else {
            if forward != 0. {
                self.state
                    .adjust("radius", cam.radius * (-forward * 0.6).exp());
            }
            if right != 0. {
                self.state
                    .adjust("azimuth", wrap(cam.azimuth.to_degrees() + right * 55.));
            }
        }
        if zoom != 0. {
            self.zoom(zoom.exp());
        }
    }

    fn drag(&mut self, dx: f64, dy: f64) {
        let height = self.stage.client_height().max(1) as f64;
        let cam = self.state.cam;
        if self.state.mode == "echoes" {
            self.rotate_map(dx * 180. / height, -dy * 90. / height);
        } else if self.state.free {
            let unit = cam.fov.to_degrees() / height;
            self.look(dx * unit, -dy * unit);
        } else {
            let unit = 150. / height;
            if dx != 0. {
                self.state
                    .adjust("azimuth", wrap(cam.azimuth.to_degrees() - dx * unit));
            }
            if dy != 0. {
                self.state
                    .adjust("inclination", cam.inclination.to_degrees() - dy * unit);
            }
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
            let Some(el) = target(event) else { return };
            if event.button() != 0 {
                return;
            }
            if let Some(button) = closest(&el, "#flight-pad [data-thrust]") {
                event.prevent_default();
                let _ = button.set_pointer_capture(point.id);
                self.press_thrust(Press::Pointer(point.id), &button);
                return;
            }
            if el.id() != "sky" || self.contacts.len() == 2 {
                return;
            }
            let _ = el.unchecked_ref::<HtmlElement>().focus();
            if self.state.mode == "echoes" && self.state.echo_view == 1 {
                return;
            }
            // Retire old feedback once at gesture start, not on every move:
            // a download can finish while the pointer is still down.
            if self.contacts.is_empty() {
                dismiss_notice();
            }
            self.cancel_run();
            self.dragging = !self.contacts.is_empty();
            let _ = self.stage.set_pointer_capture(point.id);
            self.contacts.push(point);
            return;
        }
        if kind != "pointermove" {
            self.release_thrust(Press::Pointer(point.id));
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
                if self.state.mode != "echoes" {
                    let other = self.contacts[1 - i];
                    self.zoom(old.distance(other).max(5.) / point.distance(other).max(5.));
                }
            } else {
                self.drag(point.x - old.x, point.y - old.y);
            }
            self.contacts[i] = point;
            self.invalidate();
        } else {
            self.contacts.swap_remove(i);
            if kind != "pointerup"
                || self.dragging
                || self.state.free
                || self.state.mode == "echoes"
                || old.distance(point) >= 5.
            {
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
    if let Some(button) = closest(&el, "[data-action]:not(:disabled)") {
        let action = attr(&button, "data-action");
        APP.with_borrow_mut(|app| app.action(&button, &action));
        // Keyboard activation keeps its tab position unless the invoking
        // radio stage disappears in favor of the live sky.
        let focus_scene = if event.unchecked_ref::<MouseEvent>().detail() > 0 {
            matches!(
                action.as_str(),
                "mode" | "panel" | "emit" | "play" | "reset"
            ) || (action == "set" && closest(&button, "#echo-stage").is_some())
        } else {
            action == "mode"
                && attr(&button, "data-value") == "sky"
                && closest(&button, "#radio-stage").is_some()
        };
        if focus_scene && !APP.with_borrow(|app| app.state.is_radio()) {
            let _ = element("sky").focus();
        }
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
    if el.id() == "radio-file" {
        if event.type_() == "change" {
            let input = el.unchecked_ref::<HtmlInputElement>();
            if let Some(file) = input.files().and_then(|files| files.get(0)) {
                APP.with_borrow(|app| radio::load(file, &app.state));
            }
        }
        return;
    }
    let Some(key) = el.get_attribute("data-key") else {
        return;
    };
    if let Some(select) = el.dyn_ref::<HtmlSelectElement>() {
        if event.type_() == "change" {
            // A picker can commit a choice without first focusing the select.
            let _ = select.focus();
            let rebuild = !matches!(key.as_str(), "speed" | "quality");
            APP.with_borrow_mut(|app| app.set_control(&el, &key, &select.value(), rebuild));
        }
    } else if let Some(input) = el.dyn_ref::<HtmlInputElement>() {
        if key == "radio_seed" {
            if event.type_() == "change" {
                // A blur can commit the seed on the way to a station button.
                // Keep both nodes mounted through that click or Tab.
                APP.with_borrow_mut(|app| {
                    app.set_control(&el, &key, &input.value(), false);
                    input.set_value_as_number(f64::from(app.state.radio.seed));
                });
            }
            return;
        }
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
        "NumpadEnter" => code = "Enter".into(),
        _ => {}
    }
    if event.type_() == "keyup" {
        APP.with_borrow_mut(|app| {
            if let Some(source) = Press::activation(&code) {
                app.release_thrust(source);
            }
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
    if APP.with_borrow(|app| app.state.is_radio()) && !matches!(code.as_str(), "KeyC" | "Escape") {
        return;
    }
    if let Some(source) = Press::activation(&code) {
        if let Some(button) = closest(&el, "#flight-pad [data-thrust]") {
            event.prevent_default();
            if !event.repeat() {
                APP.with_borrow_mut(|app| app.press_thrust(source, &button));
            }
            return;
        }
    }
    if let Some(control) = closest(&el, "button, a, summary, #panel") {
        // Keep scrolling and native activation local. The advertised
        // shortcuts also work when focus is on their own buttons.
        let shortcut = match code.as_str() {
            "Escape" => true,
            "KeyC" => matches!(control.id().as_str(), "panel-toggle" | "panel"),
            "KeyF" => matches!(control.id().as_str(), "focus" | "panel"),
            _ => false,
        };
        if !shortcut {
            return;
        }
    }
    match code.as_str() {
        "Space" => {
            event.prevent_default();
            if !event.repeat() {
                APP.with_borrow_mut(App::toggle);
            }
        }
        "Enter" if matches!(el.id().as_str(), "stage" | "sky") && !event.repeat() => {
            APP.with_borrow_mut(|app| app.pick(0., 0.))
        }
        "KeyC" => {
            event.prevent_default();
            if !event.repeat() {
                APP.with_borrow_mut(App::toggle_sheet);
            }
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
            } else if app.sheet_open() {
                app.sheet(false);
            }
        }),
        "KeyW" | "KeyA" | "KeyS" | "KeyD" | "KeyR" | "KeyV" | "KeyQ" | "KeyE" | "ArrowLeft"
        | "ArrowRight" | "ArrowUp" | "ArrowDown" | "Equal" | "Minus" => {
            APP.with_borrow_mut(|app| {
                if !app.state.free && matches!(code.as_str(), "KeyR" | "KeyV" | "KeyQ" | "KeyE") {
                    return;
                }
                if app.state.mode == "echoes"
                    && (app.state.echo_view != 0 || !code.starts_with("Arrow"))
                {
                    return;
                }
                event.prevent_default();
                if !event.repeat() {
                    app.cancel_run();
                    app.keys.insert(code);
                    app.fly(1. / 60.);
                    app.invalidate();
                }
            });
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
        if app.state.mode == "echoes" {
            return;
        }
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
    wake_hud();
    listen(
        &doc,
        &[
            "pointermove",
            "pointerdown",
            "pointerup",
            "keydown",
            "wheel",
            "input",
            "focusin",
            "visibilitychange",
        ],
        |_| wake_hud(),
    );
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
        app.mode_sheet();
        listen(&app.stage, &["wheel"], wheel);
        // Pointer events already handle canvas taps, drags and pinch. Letting
        // the browser start a fling can swallow the next native button tap.
        listen(&app.stage, &["touchstart"], |event| {
            if event.cancelable() && target(&event).is_some_and(|el| el.id() == "sky") {
                event.prevent_default();
            }
        });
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
                        app.set_playing(false);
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
