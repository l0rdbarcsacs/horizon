use crate::{experiments, state::State};
use horizon_physics::{
    horizon, isco, lapse, photon_radius,
    ray::{Fate, Sample, Trace},
    shadow_angle, tg, Camera,
};
use std::{
    cell::Cell,
    fmt::{self, Write},
};
use wasm_bindgen::JsCast;
use web_sys::{Document, HtmlInputElement};

// The panel is mounted once per selection or mode change. Keep only the small
// changing part of the state for diffs; never clone an integration or a benchmark.
#[derive(Clone, Copy)]
struct Frame {
    cam: Camera,
    mass: f64,
    exposure: f32,
    reference: f64,
    time: f64,
    proper: f64,
    rotation: f64,
    traced: bool,
}

impl From<&State> for Frame {
    fn from(s: &State) -> Self {
        Self {
            cam: s.cam,
            mass: s.mass,
            exposure: s.exposure,
            reference: s.reference_radius,
            time: s.time,
            proper: s.proper,
            rotation: s.rotation,
            traced: s.trace.is_some(),
        }
    }
}

thread_local! {
    static LAST: Cell<Option<Frame>> = const { Cell::new(None) };
}

fn row(html: &mut String, id: &str, label: &str, value: impl fmt::Display) {
    write!(
        html,
        "<div class='row'><span>{label}</span><output aria-live='off'"
    )
    .unwrap();
    if !id.is_empty() {
        write!(html, " id='hz-{id}'").unwrap();
    }
    write!(html, ">{value}</output></div>").unwrap();
}

fn text(doc: &Document, id: &str, value: impl fmt::Display) {
    if let Some(node) = doc.get_element_by_id(&format!("hz-{id}")) {
        node.set_text_content(Some(&value.to_string()));
    }
}

fn input(doc: &Document, key: &str) -> Option<HtmlInputElement> {
    doc.get_element_by_id(&format!("dial-{key}"))?
        .dyn_into()
        .ok()
}

struct Dial {
    key: &'static str,
    name: &'static str,
    value: f64,
    limits: [f64; 3],
    precision: usize,
    unit: &'static str,
}

impl fmt::Display for Dial {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:.*}{}", self.precision, self.value, self.unit)
    }
}

impl Dial {
    fn write(&self, html: &mut String) {
        let Self {
            key,
            name,
            value,
            limits: [min, max, step],
            ..
        } = self;
        write!(
            html,
            "<label class='field' for='dial-{key}'><span>{name}</span>\
            <output id='hz-{key}' for='dial-{key}' aria-live='off'>{self}</output>\
            <input type='range' id='dial-{key}' data-key='{key}' aria-label='{name}' \
            min='{min}' max='{max}' step='{step}' value='{value}'></label>"
        )
        .unwrap();
    }

    fn sync(&self, doc: &Document, previous: &Self) {
        let min_changed = self.limits[0] != previous.limits[0];
        if self.value == previous.value && !min_changed {
            return;
        }
        if let Some(slider) = input(doc, self.key) {
            if min_changed {
                slider.set_min(&self.limits[0].to_string());
            }
            if (slider.value_as_number() - self.value).abs() > self.limits[2] * 0.5 {
                slider.set_value_as_number(self.value);
            }
            text(doc, self.key, self);
        }
    }
}

fn angle(key: &'static str, name: &'static str, radians: f64, min: f64, max: f64) -> Dial {
    let mut value = radians.to_degrees();
    if min == -180.0 && !(-180.0..=180.0).contains(&value) {
        value = (value + 180.0).rem_euclid(360.0) - 180.0;
    }
    Dial {
        key,
        name,
        value,
        limits: [min, max, 0.1],
        precision: 1,
        unit: "°",
    }
}

fn radius(key: &'static str, name: &'static str, value: f64, minimum: f64) -> Dial {
    // Align the slider to whole thousandths even for a non-integral Kerr ISCO.
    let min = (minimum * 1000.0).ceil() / 1000.0;
    Dial {
        key,
        name,
        value,
        limits: [min, 120.0, 0.001],
        precision: 3,
        unit: " r_g",
    }
}

impl Frame {
    fn camera(&self, orbit: bool) -> [Dial; 6] {
        let c = self.cam;
        let inner = if orbit {
            isco(c.spin)
        } else {
            horizon(c.spin) + 0.05
        };
        [
            radius("radius", "Radius", c.radius, inner),
            angle("inclination", "Inclination", c.inclination, 1.0, 179.0),
            angle("fov", "Field of view", c.fov, 1.0, 170.0),
            angle("azimuth", "Azimuth", c.azimuth, -180.0, 180.0),
            angle("yaw", "Yaw", c.yaw, -180.0, 180.0),
            angle("pitch", "Pitch", c.pitch, -89.0, 89.0),
        ]
    }

    fn spin(&self) -> Dial {
        Dial {
            key: "spin",
            name: "Spin a*",
            value: self.cam.spin,
            limits: [-0.998, 0.998, 0.001],
            precision: 3,
            unit: "",
        }
    }

    fn exposure(&self) -> Dial {
        Dial {
            key: "exposure",
            name: "Exposure",
            value: self.exposure.into(),
            limits: [0.05, 8.0, 0.01],
            precision: 2,
            unit: "×",
        }
    }

    fn reference(&self) -> Dial {
        radius(
            "reference_radius",
            "Reference radius",
            self.reference,
            horizon(self.cam.spin) + 0.05,
        )
    }
}

fn group(html: &mut String, name: &str, key: &str, selected: &str, options: &[(&str, &str)]) {
    write!(html, "<div class='group' role='group' aria-label='{name}'>").unwrap();
    for &(value, label) in options {
        let attrs = if selected.is_empty() {
            "class='button'"
        } else if selected == value {
            "class='button active' aria-pressed='true'"
        } else {
            "class='button' aria-pressed='false'"
        };
        write!(
            html,
            "<button type='button' {attrs} data-action='set' data-key='{key}' \
            data-value='{value}'>{label}</button>"
        )
        .unwrap();
    }
    html.push_str("</div>");
}

fn select(html: &mut String, key: &str, name: &str, selected: u32, labels: &[&str]) {
    write!(
        html,
        "<label class='field'><span>{name}</span><select data-key='{key}'>"
    )
    .unwrap();
    for (i, label) in labels.iter().enumerate() {
        let state = if selected as usize == i {
            " selected"
        } else {
            ""
        };
        write!(html, "<option value='{i}'{state}>{label}</option>").unwrap();
    }
    html.push_str("</select></label>");
}

fn metric(spin: f64) -> &'static str {
    if spin == 0.0 {
        "Schwarzschild"
    } else {
        "Kerr"
    }
}

fn mass_scale(mass: f64, mut emit: impl FnMut(&str, &str, fmt::Arguments<'_>)) {
    if mass >= 1e9 {
        emit(
            "mass",
            "Mass",
            format_args!("{:.4} × 10⁹ M_sun", mass / 1e9),
        );
    } else if mass >= 1e6 {
        emit(
            "mass",
            "Mass",
            format_args!("{:.4} × 10⁶ M_sun", mass / 1e6),
        );
    } else {
        emit("mass", "Mass", format_args!("{mass:.2} M_sun"));
    }
}

fn spacetime(html: &mut String, frame: &Frame) {
    html.push_str("<section class='section'><h2>Spacetime</h2>");
    row(html, "metric", "Metric", metric(frame.cam.spin));
    mass_scale(frame.mass, |id, label, v| row(html, id, label, v));
    frame.spin().write(html);
    write!(html, "<details><summary>Mass and units</summary>\
        <label class='field'><span>Solar masses</span>\
        <input type='number' data-key='mass' min='1' max='100000000000' step='any' value='{}'></label>", frame.mass).unwrap();
    group(
        html,
        "Mass presets in solar masses",
        "mass",
        "",
        &[
            ("10", "10"),
            ("4000000", "4 million"),
            ("6500000000", "6.5 billion"),
        ],
    );
    units(frame.mass, |id, label, v| row(html, id, label, v));
    html.push_str("<p class='hint'>Mass sets the length and time scales. The view uses gravitational radii.</p></details></section>");
}

fn units(mass: f64, mut emit: impl FnMut(&str, &str, fmt::Arguments<'_>)) {
    let seconds = tg(mass);
    emit(
        "rg",
        "1 r_g",
        format_args!("{:.6e} km", seconds * 299_792.458),
    );
    emit("tg", "1 t_g", format_args!("{seconds:.6e} s"));
}

fn camera(html: &mut String, s: &State, frame: &Frame) {
    html.push_str("<section class='section'><h2>Observer</h2>");
    group(
        html,
        "Observer motion",
        "observer",
        &s.observer,
        &[("zamo", "ZAMO"), ("orbit", "Orbit"), ("fall", "Free fall")],
    );
    match s.observer.as_str() {
        "orbit" => html.push_str("<p class='hint'>Keplerian speed. Only the equatorial orbit is geodesic.</p>"),
        "fall" => html.push_str("<p class='hint'>Falling from rest at infinity. The camera stops just outside the horizon.</p>"),
        _ => {}
    }
    let controls = frame.camera(s.observer == "orbit");
    for dial in &controls[..3] {
        dial.write(html);
    }
    if s.mode == "observatory" {
        group(
            html,
            "Inclination presets",
            "inclination",
            "",
            &[("1", "Near pole"), ("45", "45°"), ("90", "Edge-on")],
        );
    }
    html.push_str("<details><summary>Orientation</summary>");
    for dial in &controls[3..] {
        dial.write(html);
    }
    html.push_str("<p class='hint'>Azimuth moves the observer around the spin axis. Yaw and pitch turn the camera in place.</p></details></section>");
}

fn observables(c: &Camera, mut emit: impl FnMut(&str, &str, fmt::Arguments<'_>)) {
    let a = c.spin;
    emit(
        "horizon",
        "Outer horizon",
        format_args!("{:.3} r_g", horizon(a)),
    );
    emit(
        "photon",
        "Photon orbit (+φ)",
        format_args!("{:.3} r_g", photon_radius(a)),
    );
    emit("isco", "ISCO (+φ)", format_args!("{:.3} r_g", isco(a)));
    if a == 0.0 && c.velocity == 0.0 && c.radial == 0.0 {
        emit(
            "shadow",
            "Shadow radius",
            format_args!("{:.3}°", shadow_angle(c.radius).to_degrees()),
        );
    } else {
        emit("shadow", "Shadow radius", format_args!("—"));
    }
    emit("lapse", "Clock rate dτ/dt", format_args!("{:.6}", lapse(c)));
    emit(
        "speed",
        "Speed vs ZAMO",
        format_args!("{:.5} c", c.radial.hypot(c.velocity)),
    );
}

fn measurements(html: &mut String, s: &State) {
    html.push_str("<section class='section'><h2>Observables</h2>");
    observables(&s.cam, |id, label, v| row(html, id, label, v));
    if s.mode == "lab" || s.mode == "observatory" {
        html.push_str("<p class='hint'>The angular shadow radius applies to a static Schwarzschild observer. Orbit radii refer to increasing equatorial azimuth.</p>");
    }
    html.push_str("</section>");
}

fn clocks(s: &State, mut emit: impl FnMut(&str, &str, fmt::Arguments<'_>)) {
    let scale = tg(s.mass);
    for (id, label, t) in [
        ("coord", "Coordinate t", s.time),
        ("observer", "Observer τ", s.proper),
        ("ref", "Reference τ", s.reference()),
    ] {
        let seconds = t * scale;
        if seconds.abs() >= 1e7 || (seconds != 0.0 && seconds.abs() < 0.001) {
            emit(id, label, format_args!("{seconds:.6e} s"));
        } else {
            emit(id, label, format_args!("{seconds:.6} s"));
        }
    }
}

fn render_controls(html: &mut String, s: &State, frame: &Frame) {
    html.push_str("<section class='section'><h2>Rendering</h2>");
    group(
        html,
        "Display profile",
        "scientific",
        if s.scientific { "1" } else { "0" },
        &[("0", "Cinematic"), ("1", "Scientific")],
    );
    html.push_str("<p class='hint'>Cinematic uses stylized thermal emission. Scientific uses a dimensionless Page–Thorne disk profile with zero torque at the ISCO. The observed bolometric intensity scales as g⁴, where g is the observed-to-emitted frequency ratio. Neither mode simulates GRMHD.</p>");
    frame.exposure().write(html);
    select(
        html,
        "disk",
        "Accretion disk",
        s.disk,
        &["Off", "Opaque", "Optically thin"],
    );
    select(
        html,
        "quality",
        "Quality",
        s.quality,
        &["Fast", "Balanced", "High"],
    );
    html.push_str("<button type='button' class='button' data-action='export' aria-haspopup='dialog' aria-controls='export-dialog'>Export snapshot</button></section>");
}

pub fn html(s: &State) -> String {
    let frame = Frame::from(s);
    LAST.set(Some(frame));
    let mut html = String::new();
    match s.mode.as_str() {
        "benchmark" => return s.perf.html(),
        "experiments" => {
            html = experiments::html(s);
            if let Some(trace) = &s.trace {
                inspector(&mut html, s, trace);
            }
            return html;
        }
        "lab" => {
            let hidden = if frame.traced { " hidden" } else { "" };
            write!(html, "<section class='section' id='hz-pick'{hidden}><h2>Photon inspector</h2>\
                <p class='hint'>Tap a point in the image to pause and trace the photon backwards. Try the bright rim, then the dark center.</p></section>").unwrap();
            if let Some(trace) = &s.trace {
                inspector(&mut html, s, trace);
            }
            html.push_str("<section class='section'><h2>Relativistic clocks</h2>");
            clocks(s, |id, label, v| row(&mut html, id, label, v));
            frame.reference().write(&mut html);
            html.push_str("<p class='hint'>Compare the camera clock with a zero angular momentum observer (ZAMO) on the equator.</p></section>");
            spacetime(&mut html, &frame);
            camera(&mut html, s, &frame);
            measurements(&mut html, s);
            render_controls(&mut html, s, &frame);
        }
        "cinema" => {
            html.push_str("<section class='section'><h2>Camera path</h2><p class='hint'>Play the flyby or scrub the timeline. Pause to frame a shot before exporting.</p></section>");
            render_controls(&mut html, s, &frame);
            camera(&mut html, s, &frame);
            spacetime(&mut html, &frame);
            measurements(&mut html, s);
        }
        _ => {
            if s.mode == "observatory" {
                camera(&mut html, s, &frame);
                measurements(&mut html, s);
                spacetime(&mut html, &frame);
            } else {
                spacetime(&mut html, &frame);
                camera(&mut html, s, &frame);
                measurements(&mut html, s);
            }
            render_controls(&mut html, s, &frame);
        }
    }
    html
}

pub fn update(s: &State) {
    experiments::update(s);
    let frame = Frame::from(s);
    let Some(last) = LAST.replace(Some(frame)) else {
        return;
    };
    if s.mode == "benchmark" {
        return;
    }
    let c = frame.cam;
    let old = last.cam;
    let metric_changed = c.spin != old.spin
        || c.radius != old.radius
        || c.inclination != old.inclination
        || c.velocity != old.velocity
        || c.radial != old.radial;
    let camera_changed = metric_changed
        || c.fov != old.fov
        || c.azimuth != old.azimuth
        || c.yaw != old.yaw
        || c.pitch != old.pitch;
    let clocks_changed = s.mode == "lab"
        && (frame.time != last.time
            || frame.proper != last.proper
            || frame.reference != last.reference
            || frame.mass != last.mass
            || c.spin != old.spin);
    if !camera_changed
        && !clocks_changed
        && frame.traced == last.traced
        && frame.rotation == last.rotation
        && frame.mass == last.mass
        && frame.exposure == last.exposure
    {
        return;
    }
    let Some(doc) = web_sys::window().and_then(|w| w.document()) else {
        return;
    };
    if last.traced && !frame.traced {
        if let Some(trace) = doc.get_element_by_id("hz-trace") {
            let _ = trace.set_attribute("hidden", "");
        }
        if let Some(pick) = doc.get_element_by_id("hz-pick") {
            let _ = pick.remove_attribute("hidden");
        }
    }
    if frame.traced && frame.rotation != last.rotation {
        project(s);
    }
    if s.mode == "experiments" {
        return;
    }
    if c.spin != old.spin {
        frame.spin().sync(&doc, &last.spin());
        text(&doc, "metric", metric(c.spin));
    }
    if frame.mass != last.mass {
        mass_scale(frame.mass, |id, _, v| text(&doc, id, v));
        units(frame.mass, |id, _, v| text(&doc, id, v));
    }
    if metric_changed {
        observables(&c, |id, _, v| text(&doc, id, v));
    }
    if camera_changed {
        let orbit = s.observer == "orbit";
        for (current, previous) in frame.camera(orbit).iter().zip(last.camera(orbit)) {
            current.sync(&doc, &previous);
        }
    }
    frame.exposure().sync(&doc, &last.exposure());
    if clocks_changed {
        frame.reference().sync(&doc, &last.reference());
        clocks(s, |id, _, v| text(&doc, id, v));
    }
}

fn rotation(degrees: f64) -> Dial {
    Dial {
        key: "rotation",
        name: "Rotate path",
        value: degrees,
        limits: [-180.0, 180.0, 1.0],
        precision: 0,
        unit: "°",
    }
}

fn sample_values(p: &Sample, mut emit: impl FnMut(&str, &str, fmt::Arguments<'_>)) {
    for (key, label, x) in [
        ("lambda", "Affine λ", p.affine),
        ("pt", "Time t / t_g", p.t),
        ("prad", "Radius r / r_g", p.r),
        ("theta", "θ (rad)", p.theta),
        ("phi", "φ (rad)", p.phi),
        ("pr", "Momentum pᵣ", p.pr),
        ("ptheta", "Momentum pθ", p.ptheta),
    ] {
        emit(key, label, format_args!("{x:.9e}"));
    }
}

fn inspector(html: &mut String, s: &State, trace: &Trace) {
    html.push_str("<div id='hz-trace'><section class='section'><h2>Photon inspector</h2>");
    row(
        html,
        "",
        "Ray fate",
        match trace.fate {
            Fate::Escaped => "Escaped",
            Fate::Captured => "Captured",
            Fate::Unresolved => "Unresolved",
        },
    );
    if trace.fate == Fate::Unresolved {
        html.push_str("<p class='hint'>The integration ended before escape or capture. Only the computed segment is shown.</p>");
    }
    if let Some([u, v]) = s.selected {
        row(html, "", "Image (u, v)", format_args!("{u:.4}, {v:.4}"));
    }
    if let Some((index, p)) = trace
        .points
        .iter()
        .enumerate()
        .min_by(|a, b| a.1.r.total_cmp(&b.1.r))
    {
        let view = Projection::new(s);
        view.write(html, trace, p);
        rotation(s.rotation).write(html);
        let count = trace.points.len();
        write!(html, "<label class='field' for='dial-sample'><span>Ray sample</span>\
            <output id='hz-sample' for='dial-sample' aria-live='off'>{index} / {count}</output>\
            <input id='dial-sample' type='range' data-key='sample' aria-label='Ray sample' min='1' max='{count}' step='1' value='{index}'></label>", index=index+1).unwrap();
        html.push_str("<p class='hint'>The square marks the camera, the ring the selected sample. The dashed ellipse marks the ISCO. The view expands for distant samples.</p>");
        sample_values(p, |id, label, v| row(html, id, label, v));
    }
    if trace.fate == Fate::Escaped {
        row(
            html,
            "",
            "Sky g (from ∞)",
            format_args!("{:.9}", trace.energy.recip()),
        );
    }
    html.push_str("</section><section class='section'><h2>Disk crossings</h2>");
    if trace.hits.is_empty() {
        html.push_str("<p class='hint'>No crossing between the ISCO and 90 r_g on this path.</p>");
    } else {
        html.push_str("<p class='hint'>Geometric intersections in order from the camera. Frequency ratio g = ν observed / ν emitted.</p>");
        for (i, hit) in trace.hits.iter().enumerate() {
            row(
                html,
                "",
                &format!("Crossing {}", i + 1),
                format_args!("{:.6} r_g", hit.r),
            );
            row(html, "", "Azimuth φ", format_args!("{:.6} rad", hit.phi));
            row(html, "", "Frequency ratio g", format_args!("{:.9}", hit.g));
            row(html, "", "Delay Δt", format_args!("{:.6} t_g", hit.delay));
        }
    }
    html.push_str("</section><section class='section'><h2>Constants of motion</h2>");
    row(
        html,
        "",
        "Energy E = −pₜ",
        format_args!("{:.9e}", trace.energy),
    );
    row(
        html,
        "",
        "Angular Lz = pφ",
        format_args!("{:.9e}", trace.lz),
    );
    row(html, "", "Carter Q", format_args!("{:.9e}", trace.carter));
    html.push_str("<p class='hint'>Boyer–Lindquist coordinates. Photon energy at the camera is normalized to one.</p></section>\
        <section class='section'><h2>Integration · f64</h2>");
    row(html, "", "Steps", trace.steps);
    row(html, "", "Stored points", trace.points.len());
    row(html, "", "Turns", format_args!("{:.6}", trace.turns));
    row(
        html,
        "",
        "Null residual",
        format_args!("{:.6e}", trace.residual),
    );
    row(html, "", "Local error", format_args!("{:.6e}", trace.error));
    html.push_str("<p class='hint'>Maxima along the ray: |H| divided by squared local ZAMO energy, and the scaled local error estimate. Neither bounds the total error.</p>");
    html.push_str("<div class='group'><button class='button' type='button' data-action='csv'>Ray CSV</button>\
        <button class='button' type='button' data-action='json'>Scene JSON</button></div></section></div>");
}

// Orthographic view of the oblate-spheroidal coordinate embedding, not a
// second ray trace. Rotate about the spin axis before tilting the image plane.
struct Projection {
    spin: f64,
    angle: f64,
    tilt: (f64, f64),
    extent: f64,
}

impl Projection {
    fn new(s: &State) -> Self {
        let spin = s.cam.spin;
        Self {
            spin,
            angle: s.rotation.to_radians() - s.cam.azimuth,
            tilt: 32.0_f64.to_radians().sin_cos(),
            extent: s.cam.radius.max(1.25 * isco(spin)),
        }
    }

    fn position(&self, p: &Sample) -> (f64, f64) {
        let (sin, cos) = (p.phi + self.angle).sin_cos();
        let (polar, axial) = p.theta.sin_cos();
        let rho = p.r.hypot(self.spin) * polar;
        (
            rho * cos,
            rho * sin * self.tilt.0 - p.r * axial * self.tilt.1,
        )
    }

    fn path(&self, trace: &Trace) -> String {
        let mut d = String::with_capacity(trace.points.len() * 22);
        for (i, p) in trace.points.iter().enumerate() {
            let (x, y) = self.position(p);
            d.push(if i == 0 { 'M' } else { 'L' });
            write!(d, "{x:.5} {y:.5}").unwrap();
        }
        d
    }

    fn scale(&self, p: &Sample) -> f64 {
        76.0 / self.extent.max(p.r).hypot(self.spin)
    }

    fn marker(&self, p: &Sample, scale: f64) -> String {
        let (x, y) = self.position(p);
        format!("translate({:.4} {:.4})", x * scale, y * scale)
    }

    fn write(&self, html: &mut String, trace: &Trace, point: &Sample) {
        let r = horizon(self.spin);
        let rx = r.hypot(self.spin);
        let ry = (rx * self.tilt.0).hypot(r * self.tilt.1);
        let disk = isco(self.spin).hypot(self.spin);
        let scale = self.scale(point);
        write!(html, "<svg class='plot' viewBox='-130 -86 260 172' overflow='hidden' role='img' \
            aria-label='Rotatable coordinate projection of the traced photon, horizon and inner disk edge'>\
            <g id='hz-world' transform='scale({scale})'>\
            <ellipse rx='{disk}' ry='{}' fill='none' stroke='var(--muted)' stroke-dasharray='3 4' vector-effect='non-scaling-stroke'/>\
            <ellipse rx='{rx}' ry='{ry}' fill='var(--ground)' stroke='var(--secondary)' vector-effect='non-scaling-stroke'/>\
            <path id='hz-path' data-angle='{}' d='{}' fill='none' stroke='var(--accent)' stroke-width='1.7' vector-effect='non-scaling-stroke'/></g>\
            <rect id='hz-origin' x='-3' y='-3' width='6' height='6' fill='var(--ink)' transform='{}'/>\
            <circle id='hz-marker' r='4.5' stroke='var(--ink)' stroke-width='1.5' fill='none' transform='{}'/></svg>",
            disk * self.tilt.0, self.angle, self.path(trace), self.marker(&trace.points[0], scale), self.marker(point, scale)).unwrap();
    }
}

// Called directly by the sample slider and by update() when rotation changes.
// Scrubbing a sample moves two markers and the viewport, not every path vertex.
pub fn project(s: &State) {
    let Some(trace) = &s.trace else { return };
    let Some(doc) = web_sys::window().and_then(|w| w.document()) else {
        return;
    };
    let Some(slider) = input(&doc, "sample") else {
        return;
    };
    let n = slider.value_as_number() as usize;
    let Some(point) = trace.points.get(n.saturating_sub(1)) else {
        return;
    };
    let view = Projection::new(s);
    let scale = view.scale(point);
    let attr = |id, name, value: &str| {
        if let Some(node) = doc.get_element_by_id(id) {
            let _ = node.set_attribute(name, value);
        }
    };
    if let Some(path) = doc.get_element_by_id("hz-path") {
        let angle = view.angle.to_string();
        if path.get_attribute("data-angle").as_deref() != Some(angle.as_str()) {
            let _ = path.set_attribute("d", &view.path(trace));
            let _ = path.set_attribute("data-angle", &angle);
            text(&doc, "rotation", rotation(s.rotation));
        }
    }
    attr("hz-world", "transform", &format!("scale({scale})"));
    attr(
        "hz-origin",
        "transform",
        &view.marker(&trace.points[0], scale),
    );
    attr("hz-marker", "transform", &view.marker(point, scale));
    text(&doc, "sample", format_args!("{n} / {}", trace.points.len()));
    sample_values(point, |id, _, v| text(&doc, id, v));
}

pub fn overlay(s: &State, aspect: f64) -> String {
    let mut html = if s.mode == "experiments" {
        experiments::overlay(s, aspect)
    } else {
        String::new()
    };
    if let Some([u, v]) = s.selected {
        let x = 50.0 * (1.0 + u / aspect);
        let y = 50.0 * (1.0 - v);
        if (0.0..=100.0).contains(&x) && (0.0..=100.0).contains(&y) {
            // Leave the selected pixel clear. The two strokes stay legible on both sky and disk.
            let reticle = "M7 0a7 7 0 1 1-14 0a7 7 0 1 1 14 0M-11 0h6M5 0h6M0-11v6M0 5v6";
            write!(
                html,
                "<svg class='crosshair' aria-hidden='true' viewBox='-13 -13 26 26' \
                 style='position:absolute;left:{x:.5}%;top:{y:.5}%;transform:translate(-50%,-50%);\
                 width:26px;height:26px;margin:0;border:0;box-shadow:none;pointer-events:none'>\
                 <g fill='none' stroke-linecap='round'>\
                 <path d='{reticle}' stroke='#000' stroke-width='3.5'/>\
                 <path d='{reticle}' stroke='#fff8dc' stroke-width='1.5'/></g></svg>"
            )
            .unwrap();
        }
    }
    html
}
