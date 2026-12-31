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
    opacity: f32,
    thickness: f32,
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
            opacity: s.opacity,
            thickness: s.thickness,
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
    static RAY_VIEW: Cell<Option<Viewport>> = const { Cell::new(None) };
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

fn attr(doc: &Document, id: &str, name: &str, value: &str) {
    if let Some(node) = doc.get_element_by_id(id) {
        let _ = node.set_attribute(name, value);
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
    fn spoken(&self) -> String {
        let unit = match self.unit {
            "°" => " degrees",
            " r_g" => " gravitational radii",
            "×" => " times",
            unit => unit,
        };
        format!("{:.*}{unit}", self.precision, self.value)
    }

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
            "<label class='field instrument-dial' for='dial-{key}'><span>{name}</span>\
            <output id='hz-{key}' for='dial-{key}' aria-live='off'>{self}</output>\
            <span class='dial-track'><svg aria-hidden='true' viewBox='0 0 200 6' preserveAspectRatio='none'>\
            <path d='M0 0v6M20 0v3M40 0v3M60 0v3M80 0v3M100 0v6M120 0v3M140 0v3M160 0v3M180 0v3M200 0v6'/></svg>\
            <input type='range' id='dial-{key}' data-key='{key}' aria-label='{name}' aria-valuetext='{}' \
            min='{min}' max='{max}' step='{step}' value='{value}'></span></label>",
            self.spoken()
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
            let _ = slider.set_attribute("aria-valuetext", &self.spoken());
            text(doc, self.key, self);
        }
    }
}

fn signed_degrees(radians: f64) -> f64 {
    let value = radians.to_degrees();
    if (-180.0..=180.0).contains(&value) {
        value
    } else {
        (value + 180.0).rem_euclid(360.0) - 180.0
    }
}

fn angle(key: &'static str, name: &'static str, radians: f64, min: f64, max: f64) -> Dial {
    let value = if min == -180.0 {
        signed_degrees(radians)
    } else {
        radians.to_degrees()
    };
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
    fn camera(&self, orbit: bool) -> [Dial; 7] {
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
            angle("roll", "Roll", c.roll, -180.0, 180.0),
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

    fn plasma(&self) -> [Dial; 2] {
        [
            Dial {
                key: "opacity",
                name: "Plasma density",
                value: self.opacity.into(),
                limits: [0.0, 4.0, 0.01],
                precision: 2,
                unit: "×",
            },
            Dial {
                key: "thickness",
                name: "Scale height H/r",
                value: self.thickness.into(),
                limits: [0.01, 0.18, 0.001],
                precision: 3,
                unit: "",
            },
        ]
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
            "<button type='button' {attrs} data-action='set' data-key='{key}' data-value='{value}'"
        )
        .unwrap();
        if key == "mass" {
            write!(html, " aria-label='{label} solar masses'").unwrap();
        }
        write!(html, ">{label}</button>").unwrap();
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
        emit("mass", "Mass", format_args!("{:.4} × 10⁹ M⊙", mass / 1e9));
    } else if mass >= 1e6 {
        emit("mass", "Mass", format_args!("{:.4} × 10⁶ M⊙", mass / 1e6));
    } else {
        emit("mass", "Mass", format_args!("{mass:.2} M⊙"));
    }
}

// Linear Boyer–Lindquist coordinate plots, not a Euclidean embedding. The
// equatorial projection and the meridian at the observer's φ share one scale.
struct OrbitMap {
    grid: u32,
    projected: f64,
    height: f64,
    azimuth: f64,
    polar: f64,
}

impl OrbitMap {
    fn grid_step(c: &Camera) -> u32 {
        // The +φ ISCO never exceeds 9 r_g. Three equal intervals and discrete
        // zoom stops keep radial motion visible, including during a drop.
        let extent = if c.radius >= 9.0 {
            c.radius
        } else {
            c.radius.max(isco(c.spin))
        };
        [1, 2, 3, 4, 6, 10, 15, 20, 30]
            .into_iter()
            .find(|&n| extent <= f64::from(3 * n))
            .unwrap_or(40)
    }

    fn new(c: &Camera) -> Self {
        let grid = Self::grid_step(c);
        let r = c.radius * 25.0 / f64::from(grid);
        let (sin, cos) = c.inclination.sin_cos();
        Self {
            grid,
            projected: r * sin,
            height: -r * cos,
            azimuth: signed_degrees(c.azimuth),
            polar: c.inclination.to_degrees(),
        }
    }

    fn plan(&self) -> String {
        let (sin, cos) = self.azimuth.to_radians().sin_cos();
        format!(
            "M75 0A75 75 0 0 {} {:.3} {:.3}M0 0L{:.3} {:.3}",
            u8::from(self.azimuth < 0.0),
            75.0 * cos,
            -75.0 * sin,
            self.projected * cos,
            -self.projected * sin
        )
    }

    fn side(&self) -> String {
        let (sin, cos) = self.polar.to_radians().sin_cos();
        format!(
            "M0 -75A75 75 0 0 1 {:.3} {:.3}M0 0L{:.3} {:.3}",
            75.0 * sin,
            -75.0 * cos,
            self.projected,
            self.height
        )
    }

    fn drop_line(&self) -> String {
        format!("M{:.3} 0V{:.3}", self.projected, self.height)
    }

    fn write(&self, html: &mut String, spin: f64) {
        write!(html, "<figure class='orbit-map'>\
            <div class='orbit-scale'><span class='orbit-key'>Observer</span>\
            <svg viewBox='0 0 25 8' preserveAspectRatio='none' aria-hidden='true'><path d='M0 0v8M0 4h25M25 0v8'/></svg>\
            <span>Grid <span id='hz-grid'>{}</span> r<sub>g</sub></span></div>\
            <svg class='orbit-view' viewBox='0 0 280 172' role='img' \
            aria-label='Observer seen from above the equator and in a side section through the polar axis'>\
            <defs><g id='hz-quadrant'>\
            <path class='orbit-grid' d='M0 -25A25 25 0 0 1 25 0M0 -50A50 50 0 0 1 50 0M0 -75A75 75 0 0 1 75 0M0 0V-81'/>\
            <path id='hz-tick' d='M0 -77v-2'/><use href='#hz-tick' transform='rotate(10)'/>\
            <use href='#hz-tick' transform='rotate(20)'/><path d='M0 -77v-5' transform='rotate(30)'/>\
            <use href='#hz-tick' transform='rotate(40)'/><use href='#hz-tick' transform='rotate(50)'/>\
            <path d='M0 -77v-5' transform='rotate(60)'/><use href='#hz-tick' transform='rotate(70)'/>\
            <use href='#hz-tick' transform='rotate(80)'/></g>\
            <g id='hz-half-grid'><use href='#hz-quadrant'/><use href='#hz-quadrant' transform='rotate(90)'/></g>\
            <marker id='hz-eye' markerUnits='userSpaceOnUse' markerWidth='12' markerHeight='12' refX='6' refY='6'>\
            <circle cx='6' cy='6' r='5' fill='var(--ground)' stroke='var(--accent)'/>\
            <circle cx='6' cy='6' r='2.6' fill='var(--accent)' stroke='none'/></marker></defs>\
            <g transform='translate(86 86)'>\
            <use href='#hz-half-grid'/><use href='#hz-half-grid' transform='rotate(180)'/>",
            self.grid).unwrap();
        let rings = landmarks(spin);
        for (key, _, radius) in rings {
            let r = radius * 25.0 / f64::from(self.grid);
            write!(
                html,
                "<circle class='orbit-{key}' id='hz-ring-{key}' r='{r:.3}'/>"
            )
            .unwrap();
        }
        write!(html, "<path class='orbit-vector' id='hz-plan' marker-end='url(#hz-eye)' d='{}'/></g>\
            <g text-anchor='end'><text x='186' y='90'>0°</text>\
            <text x='186' y='16'>+z</text><text x='186' y='164'>−z</text></g>\
            <g transform='translate(193 86)'>\
            <use href='#hz-half-grid'/><path class='orbit-grid' d='M0 0V81'/>\
            <path class='orbit-drop' id='hz-drop' d='{}'/>\
            <use href='#hz-ring-horizon'/>\
            <path class='orbit-vector' id='hz-side' marker-end='url(#hz-eye)' d='{}'/></g></svg>\
            <div class='orbit-angles'><span>Azimuth <output id='hz-plan-angle' aria-live='off'>{:.1}°</output></span>\
            <span>Inclination <output id='hz-side-angle' aria-live='off'>{:.1}°</output></span></div>\
            <figcaption>Coordinate view, not angular size.</figcaption></figure>\
            <dl class='orbit-radii'>",
            self.plan(), self.drop_line(), self.side(), self.azimuth, self.polar).unwrap();
        for (key, label, r) in rings {
            html.push_str("<div><dt><svg viewBox='0 0 16 12' aria-hidden='true'>");
            if key == "horizon" {
                html.push_str("<circle class='orbit-horizon' cx='8' cy='6' r='4'/>");
            } else {
                write!(html, "<path class='orbit-{key}' d='M0 6h16'/>").unwrap();
            }
            write!(html, "</svg>{label}</dt><dd><output id='hz-{key}' aria-live='off'>{r:.3}</output> r<sub>g</sub></dd></div>").unwrap();
        }
        html.push_str("</dl>");
    }

    fn sync(doc: &Document, c: &Camera, previous: &Camera) {
        let moved = c.radius != previous.radius || c.inclination != previous.inclination;
        let rotated = c.azimuth != previous.azimuth;
        let spun = c.spin != previous.spin;
        if !(moved || rotated || spun) {
            return;
        }
        let map = Self::new(c);
        let zoomed = (spun || c.radius != previous.radius) && map.grid != Self::grid_step(previous);
        if zoomed {
            text(doc, "grid", map.grid);
        }
        if zoomed || spun {
            for (key, _, radius) in landmarks(c.spin) {
                let r = radius * 25.0 / f64::from(map.grid);
                attr(doc, &format!("hz-ring-{key}"), "r", &format!("{r:.3}"));
                if spun {
                    text(doc, key, format_args!("{radius:.3}"));
                }
            }
        }
        if rotated || moved || zoomed {
            attr(doc, "hz-plan", "d", &map.plan());
        }
        if rotated {
            text(doc, "plan-angle", format_args!("{:.1}°", map.azimuth));
        }
        if moved || zoomed {
            attr(doc, "hz-side", "d", &map.side());
            attr(doc, "hz-drop", "d", &map.drop_line());
        }
        if c.inclination != previous.inclination {
            text(doc, "side-angle", format_args!("{:.1}°", map.polar));
        }
    }
}

fn landmarks(spin: f64) -> [(&'static str, &'static str, f64); 3] {
    [
        ("horizon", "Horizon", horizon(spin)),
        ("photon", "Photon orbit", photon_radius(spin)),
        ("isco", "ISCO", isco(spin)),
    ]
}

fn spacetime(html: &mut String, frame: &Frame, flight: bool) {
    write!(
        html,
        "<section class='section instrument-space'><div class='metric-line'><h2>Spacetime</h2>\
        <output id='hz-metric' aria-label='Metric' aria-live='off'>{}</output></div>",
        metric(frame.cam.spin)
    )
    .unwrap();
    if flight {
        OrbitMap::new(&frame.cam).write(html, frame.cam.spin);
    }
    frame.spin().write(html);
    html.push_str("<details class='mass-control'><summary><span>Mass and units</span>");
    mass_scale(frame.mass, |_, _, v| {
        write!(html, "<output id='hz-mass' aria-live='off'>{v}</output>").unwrap()
    });
    write!(html, "</summary>\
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
    html.push_str("<p class='hint'>Mass sets the physical scale. One gravitational radius is GM/c². Light travels that distance in one t<sub>g</sub>.</p>");
    if flight {
        html.push_str("<p class='hint'>Both plots use the same linear coordinate scale. Left: projection onto the equator, with azimuth increasing counterclockwise. Right: radius and inclination from +z. The rings mark the outer horizon, the equatorial photon orbit and the innermost stable circular orbit (ISCO). Both orbits follow increasing azimuth (+φ). Close rings can overlap.</p>");
    }
    html.push_str("</details></section>");
}

fn units(mass: f64, mut emit: impl FnMut(&str, &str, fmt::Arguments<'_>)) {
    let seconds = tg(mass);
    emit(
        "rg",
        "1 r<sub>g</sub>",
        format_args!("{:.6e} km", seconds * 299_792.458),
    );
    emit("tg", "1 t<sub>g</sub>", format_args!("{seconds:.6e} s"));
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
    let open = if s.free { " open" } else { "" };
    write!(html, "<details{open}><summary>Orientation</summary>").unwrap();
    for dial in &controls[3..] {
        dial.write(html);
    }
    html.push_str("<p class='hint'>Azimuth moves the observer around the spin axis. Yaw and pitch aim the camera. Roll turns it about the line of sight.</p>");
    if s.free {
        html.push_str("<p class='hint'>Free flight moves the camera between local ZAMO frames. Navigation speed does not affect the measured redshift.</p>");
    }
    html.push_str("</details></section>");
}

fn observables(c: &Camera, mut emit: impl FnMut(&str, &str, fmt::Arguments<'_>)) {
    let a = c.spin;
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
    if s.mode != "flight" {
        for (key, label, radius) in landmarks(s.cam.spin) {
            let name = if key == "horizon" {
                "Outer horizon".into()
            } else {
                format!("{label} (+φ)")
            };
            row(html, key, &name, format_args!("{radius:.3} r_g"));
        }
    }
    observables(&s.cam, |id, label, v| row(html, id, label, v));
    if s.mode == "lab" || s.mode == "sky" {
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
    html.push_str("<details><summary>Emission model</summary><p class='hint'>Volume uses radial profiles from a published GRMHD simulation, with modeled turbulence and thermal color. Scientific uses the Page–Thorne surface flux with zero torque at the ISCO. The observed bolometric intensity scales as g⁴, where g is the observed-to-emitted frequency ratio.</p></details>");
    frame.exposure().write(html);
    select(
        html,
        "disk",
        "Accretion disk",
        s.disk,
        &["Off", "Opaque", "Optically thin", "Volume"],
    );
    if s.disk == 3 {
        if s.scientific {
            html.push_str("<p class='hint'>Scientific uses an opaque disk. Choose Cinematic to see the plasma volume.</p>");
        } else {
            html.push_str("<p class='hint'>Volume approximates light emission and absorption through the plasma.</p>");
            for dial in frame.plasma() {
                dial.write(html);
            }
        }
    }
    html.push_str("<button type='button' class='button' data-action='export' aria-haspopup='dialog' aria-controls='export-dialog'>Export snapshot</button></section>");
}

fn quality(html: &mut String, s: &State) {
    html.push_str(
        "<div class='section instrument-quality'>\
        <svg class='icon' aria-hidden='true' viewBox='0 0 24 24'>\
        <path d='M8 3H3v5M16 3h5v5M21 16v5h-5M8 21H3v-5M8 8h8v8H8zM12 8v8M8 12h8'/></svg>",
    );
    select(
        html,
        "quality",
        "Quality",
        s.quality,
        &["Fast", "Balanced", "High"],
    );
    html.push_str("</div>");
}

pub fn html(s: &State) -> String {
    if s.is_radio() {
        return crate::radio::panel(s);
    }
    if s.mode == "echoes" {
        return crate::echoes::panel(s);
    }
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
            quality(&mut html, s);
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
            spacetime(&mut html, &frame, false);
            camera(&mut html, s, &frame);
            measurements(&mut html, s);
            render_controls(&mut html, s, &frame);
        }
        "cinema" => {
            quality(&mut html, s);
            html.push_str("<section class='section'><h2>Camera path</h2><p class='hint'>Play the flyby or scrub the timeline. Pause to frame a shot before exporting.</p></section>");
            render_controls(&mut html, s, &frame);
            camera(&mut html, s, &frame);
            spacetime(&mut html, &frame, false);
            measurements(&mut html, s);
        }
        _ => {
            quality(&mut html, s);
            if s.mode == "sky" {
                html.push_str("<section class='section'><h2>Live sky</h2><div class='group'><button type='button' class='button' data-action='mode' data-value='observatory'>Radio array</button><button type='button' class='button' data-action='mode' data-value='oracle'>Oracle</button></div></section>");
                camera(&mut html, s, &frame);
                measurements(&mut html, s);
                spacetime(&mut html, &frame, false);
            } else {
                spacetime(&mut html, &frame, true);
                camera(&mut html, s, &frame);
                measurements(&mut html, s);
            }
            render_controls(&mut html, s, &frame);
        }
    }
    html
}

pub fn update(s: &State) {
    if s.mode == "echoes" || s.is_radio() {
        return;
    }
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
        || c.pitch != old.pitch
        || c.roll != old.roll;
    let plasma_changed = s.disk == 3
        && !s.scientific
        && (frame.opacity != last.opacity || frame.thickness != last.thickness);
    let clocks_changed = s.mode == "lab"
        && (frame.time != last.time
            || frame.proper != last.proper
            || frame.reference != last.reference
            || frame.mass != last.mass
            || c.spin != old.spin);
    if !camera_changed
        && !plasma_changed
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
        rotation(frame.rotation).sync(&doc, &rotation(last.rotation));
        sync_projection(s, &doc, true);
    }
    if s.mode == "experiments" {
        return;
    }
    if s.mode == "flight" {
        OrbitMap::sync(&doc, &c, &old);
    } else if c.spin != old.spin {
        for (key, _, r) in landmarks(c.spin) {
            text(&doc, key, format_args!("{r:.3} r_g"));
        }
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
    if plasma_changed {
        for (current, previous) in frame.plasma().iter().zip(last.plasma()) {
            current.sync(&doc, &previous);
        }
    }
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

fn closest_sample(trace: &Trace) -> Option<usize> {
    trace
        .points
        .iter()
        .enumerate()
        .min_by(|a, b| a.1.r.total_cmp(&b.1.r))
        .map(|(i, _)| i + 1)
}

fn sample_text(n: usize, count: usize, point: &Sample) -> String {
    format!("{n} of {count}, radius {:.6} gravitational radii", point.r)
}

fn sample_controls(html: &mut String, n: usize, closest: usize, count: usize, point: &Sample) {
    let disabled = if count == 1 { " disabled" } else { "" };
    write!(
        html,
        "<label class='field' for='dial-sample'><span>Ray sample</span>\
        <output id='hz-sample' for='dial-sample' aria-live='off'>{n} / {count}</output>\
        <input id='dial-sample' type='range' data-key='sample' aria-label='Ray sample' \
        aria-valuetext='{}' min='1' max='{count}' step='1' value='{n}'{disabled}></label>",
        sample_text(n, count, point)
    )
    .unwrap();
    if count == 1 {
        return;
    }
    html.push_str(
        "<div class='sample-jumps group' role='group' aria-label='Jump to a ray sample'>",
    );
    for (number, label) in [(1, "Camera"), (closest, "Closest"), (count, "Last point")] {
        let detail = if number == closest && closest == 1 {
            "Camera and closest sample coincide"
        } else if number == closest && closest == count {
            "Closest sample and last point coincide"
        } else if number == closest {
            "Minimum stored radius"
        } else {
            label
        };
        write!(html, "<button type='button' class='button' data-action='set' data-key='sample' \
            data-value='{number}' aria-controls='dial-sample' title='{detail} · {number} of {count}'>{label}</button>").unwrap();
    }
    html.push_str("</div>");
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
    if let Some(closest) = closest_sample(trace) {
        let n = s.ray_sample.unwrap_or(closest);
        let point = &trace.points[n - 1];
        Projection::new(s).write(html, trace, point);
        rotation(s.rotation).write(html);
        sample_controls(html, n, closest, trace.points.len(), point);
        sample_values(point, |id, label, v| row(html, id, label, v));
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
    horizon: (f64, f64),
    disk: f64,
}

#[derive(Clone, Copy, PartialEq)]
struct Viewport {
    x: f64,
    y: f64,
    scale: f64,
}

impl Viewport {
    fn transform(self) -> String {
        format!(
            "translate({:.5} {:.5}) scale({})",
            self.x, self.y, self.scale
        )
    }

    fn marker(self, (x, y): (f64, f64)) -> String {
        format!(
            "translate({:.5} {:.5})",
            self.x + x * self.scale,
            self.y + y * self.scale
        )
    }

    fn width(self) -> String {
        let width = 260.0 / self.scale;
        if width >= 10_000.0 {
            format!("{width:.3e} r_g")
        } else {
            format!("{width:.2} r_g")
        }
    }
}

impl Projection {
    fn new(s: &State) -> Self {
        let spin = s.cam.spin;
        let tilt = 32.0_f64.to_radians().sin_cos();
        let r = horizon(spin);
        let rx = r.hypot(spin);
        Self {
            spin,
            angle: s.rotation.to_radians() - s.cam.azimuth,
            tilt,
            horizon: (rx, (rx * tilt.0).hypot(r * tilt.1)),
            disk: isco(spin).hypot(spin),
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

    // Fit projected positions, not a sphere as large as the farthest radius.
    // Keep the two reference ellipses visible and use one scale on both axes.
    fn fit(&self, (cx, cy): (f64, f64), (px, py): (f64, f64)) -> Viewport {
        let ry = (self.disk * self.tilt.0).max(self.horizon.1);
        let left = (-self.disk).min(cx).min(px);
        let right = self.disk.max(cx).max(px);
        let top = (-ry).min(cy).min(py);
        let bottom = ry.max(cy).max(py);
        // A 12-unit inset protects the fixed-size markers in the 260 × 148 view.
        let scale = (236.0 / (right - left)).min(124.0 / (bottom - top));
        Viewport {
            x: -0.5 * (left + right) * scale,
            y: -0.5 * (top + bottom) * scale,
            scale,
        }
    }

    fn write(&self, html: &mut String, trace: &Trace, point: &Sample) {
        let (rx, ry) = self.horizon;
        let disk = self.disk;
        let camera = self.position(&trace.points[0]);
        let marker = self.position(point);
        let viewport = self.fit(camera, marker);
        RAY_VIEW.set(Some(viewport));
        write!(html, "<svg class='plot' viewBox='-130 -74 260 148' overflow='hidden' role='img' \
            aria-label='Coordinate projection of the photon path, horizon and equatorial ISCO'>\
            <g id='hz-world' transform='{}'>\
            <ellipse rx='{disk}' ry='{}' fill='none' stroke='var(--muted)' stroke-width='1.3' stroke-dasharray='4 3' vector-effect='non-scaling-stroke'/>\
            <ellipse rx='{rx}' ry='{ry}' fill='var(--raised)' stroke='var(--secondary)' stroke-width='1.4' vector-effect='non-scaling-stroke'/>\
            <path id='hz-path' d='{}' fill='none' stroke='var(--accent)' stroke-width='2' stroke-linejoin='round' vector-effect='non-scaling-stroke'/></g>\
            <rect id='hz-origin' x='-4' y='-4' width='8' height='8' fill='var(--ink)' stroke='var(--ground)' transform='{}'/>\
            <use href='#hz-marker' stroke='var(--ground)' stroke-width='4'/>\
            <g stroke='var(--ink)' stroke-width='1.8'><circle id='hz-marker' r='6.5' fill='none' transform='{}'/></g></svg>",
            viewport.transform(), disk * self.tilt.0, self.path(trace), viewport.marker(camera), viewport.marker(marker)).unwrap();
        html.push_str("<div class='ray-key'>\
            <span><svg width='14' height='14' aria-hidden='true'><rect x='3' y='3' width='8' height='8' fill='var(--ink)'/></svg>Camera</span>\
            <span><svg width='14' height='14' aria-hidden='true'><circle cx='7' cy='7' r='5' stroke='var(--ink)' stroke-width='1.8' fill='none'/></svg>Sample</span>\
            <span><svg width='14' height='14' aria-hidden='true'><ellipse cx='7' cy='7' rx='6' ry='5' stroke='var(--secondary)' stroke-width='1.4' fill='var(--raised)'/></svg>Horizon</span>\
            <span><svg width='14' height='14' aria-hidden='true'><path d='M0 7h14' stroke='var(--muted)' stroke-width='1.3' stroke-dasharray='4 3'/></svg>ISCO</span></div>");
        row(html, "ray-width", "Projected width", viewport.width());
    }
}

// Only rotation changes the path vertices. Moving the sample within the same
// frame changes just the cursor and its readings.
fn sync_projection(s: &State, doc: &Document, rotated: bool) {
    let Some(trace) = &s.trace else { return };
    let Some(n) = s.ray_sample.or_else(|| closest_sample(trace)) else {
        return;
    };
    let point = &trace.points[n - 1];
    let view = Projection::new(s);
    let camera = view.position(&trace.points[0]);
    let marker = view.position(point);
    let viewport = view.fit(camera, marker);
    let previous = RAY_VIEW.replace(Some(viewport));
    if rotated {
        attr(doc, "hz-path", "d", &view.path(trace));
    } else {
        let count = trace.points.len();
        attr(
            doc,
            "dial-sample",
            "aria-valuetext",
            &sample_text(n, count, point),
        );
        text(doc, "sample", format_args!("{n} / {count}"));
        sample_values(point, |id, _, v| text(doc, id, v));
    }
    if previous != Some(viewport) {
        attr(doc, "hz-world", "transform", &viewport.transform());
        if previous.is_none_or(|old| old.scale != viewport.scale) {
            text(doc, "ray-width", viewport.width());
        }
    }
    if rotated || previous != Some(viewport) {
        attr(doc, "hz-origin", "transform", &viewport.marker(camera));
    }
    attr(doc, "hz-marker", "transform", &viewport.marker(marker));
}

pub fn project(s: &State) {
    if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
        sync_projection(s, &doc, false);
    }
}

pub fn overlay(s: &State, aspect: f64) -> String {
    if s.mode == "echoes" || s.is_radio() {
        return String::new();
    }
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
