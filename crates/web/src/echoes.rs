//! Two equatorial null geodesics, viewed either as a coordinate construction
//! or as two directions in the static detector's local sky.
use crate::state::State;
use horizon_physics::{
    flash::{self, Flash, PathPoint},
    lapse, tg,
};
use std::{
    cell::RefCell,
    f64::consts::TAU,
    fmt::{self, Write},
};
use wasm_bindgen::{JsCast, UnwrapThrowExt};
use web_sys::{Document, Element, HtmlInputElement};

const INK: &str = "#faf6ee";
const COPPER: &str = "#ffbd75";
const RAYS: [(&str, &str, &str); 2] = [("a", "A", INK), ("b", "B", COPPER)];

fn node(doc: &Document, id: &str) -> Element {
    doc.get_element_by_id(id).unwrap_throw()
}

fn attr(doc: &Document, id: &str, name: &str, value: &str) {
    node(doc, id).set_attribute(name, value).unwrap_throw();
}

fn text(doc: &Document, id: &str, value: &str) {
    node(doc, id).set_text_content(Some(value));
}

/// Keep both reticles inside the horizontal field even on a portrait screen.
pub(crate) fn fit(s: &mut State) {
    let stage = node(
        &web_sys::window().unwrap_throw().document().unwrap_throw(),
        "stage",
    );
    // The controller calls fit on stage resize, including sheet and focus
    // changes. Read the final control bounds on the next draw, not each tick.
    SCENE.with_borrow_mut(|scene| scene.layout = None);
    let aspect = f64::from(stage.client_width().max(1)) / f64::from(stage.client_height().max(1));
    let f = s.flash();
    let tan_half = f.a.angle.max(f.b.angle).tan() / (0.76 * aspect);
    s.cam.fov = (2.0 * tan_half.atan()).clamp(140_f64.to_radians(), 170_f64.to_radians());
    if let Some(start) = &mut s.launch {
        start.fov = s.cam.fov;
    }
}

struct Seconds(f64);

impl fmt::Display for Seconds {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        let x = self.0;
        if x != 0.0 && !(0.1..1e5).contains(&x) {
            write!(out, "{x:.4e} s")
        } else if x < 1.0 {
            write!(out, "{x:.5} s")
        } else if x < 1000.0 {
            write!(out, "{x:.3} s")
        } else {
            write!(out, "{x:.1} s")
        }
    }
}

fn dial(key: &str, name: &str, value: f64, min: f64, max: f64) -> String {
    format!("<label class='field instrument-dial' for='dial-{key}'><span>{name}</span>\
        <output id='echo-{key}' for='dial-{key}' aria-live='off'>{value:.1}°</output>\
        <span class='dial-track'><input type='range' id='dial-{key}' data-key='{key}' aria-label='{name}' \
        min='{min}' max='{max}' step='0.1' value='{value}' aria-valuetext='{value:.1} degrees'></span></label>")
}

fn measurements(s: &State, f: Flash) -> String {
    let unit = tg(s.mass);
    let rate = lapse(&s.cam);
    let mut out = format!(
        "<div class='row'><span>Detector delay</span><output>{}</output></div>\
        <div class='row'><span>Coordinate delay</span><output>{:.5} t_g</output></div>\
        <div class='row'><span>Clock rate dτ/dt</span><output>{:.6}</output></div>\
        <div class='row'><span>1 t<sub>g</sub></span><output>{unit:.6e} s</output></div>",
        Seconds(f.delay * unit),
        f.b.travel - f.a.travel,
        rate
    );
    for (name, a, sweep) in [("A", f.a, s.separation), ("B", f.b, 360.0 - s.separation)] {
        write!(
            out,
            "<h3>Path {name} · {sweep:.1}° sweep</h3>\
            <div class='row'><span>Detector arrival</span><output>{}</output></div>\
            <div class='row'><span>Coordinate flight</span><output>{:.5} t_g</output></div>\
            <div class='row'><span>Closest radius</span><output>{:.5} r_g</output></div>\
            <div class='row'><span>Sky angle from center</span><output>{:.3}°</output></div>",
            Seconds(a.travel * (unit * rate)),
            a.travel,
            a.periapsis,
            a.angle.to_degrees()
        )
        .unwrap();
    }
    out
}

// Panel HTML can be replaced independently of the persistent SVG, even
// several times between draws. Diff against the state it was built from.
#[derive(Clone, Copy)]
struct Controls {
    mass: f64,
    separation: f64,
    rotation: f64,
    tilt: f64,
    sky: bool,
}

impl From<&State> for Controls {
    fn from(s: &State) -> Self {
        Self {
            mass: s.mass,
            separation: s.separation,
            rotation: s.rotation,
            tilt: s.tilt,
            sky: s.echo_view == 1,
        }
    }
}

impl Controls {
    fn sync(&mut self, doc: &Document, s: &State, f: Flash) {
        let next = Self::from(s);
        if self.sky != next.sky {
            node(doc, "echo-orientation")
                .unchecked_into::<web_sys::HtmlElement>()
                .set_hidden(next.sky);
        }
        if self.mass != next.mass || self.separation != next.separation {
            node(doc, "echo-measurements").set_inner_html(&measurements(s, f));
        }
        for (key, old, value) in [
            ("rotation", self.rotation, next.rotation),
            ("tilt", self.tilt, next.tilt),
            ("separation", self.separation, next.separation),
        ] {
            if old == value {
                continue;
            }
            let input = node(doc, &format!("dial-{key}")).unchecked_into::<HtmlInputElement>();
            if (input.value_as_number() - value).abs() > 0.05 {
                input.set_value_as_number(value);
            }
            input
                .set_attribute("aria-valuetext", &format!("{value:.1} degrees"))
                .unwrap_throw();
            text(doc, &format!("echo-{key}"), &format!("{value:.1}°"));
        }
        *self = next;
    }
}

pub(crate) fn panel(s: &State) -> String {
    SCENE.with_borrow_mut(|scene| scene.controls = Some(Controls::from(s)));
    format!("<section class='section echo-settings'><h2>One flash, two arrivals</h2>\
        <p class='hint'>Light bends around both sides of the black hole. Path B turns closer to the horizon and reaches the same detector later.</p>\
        {}<p class='hint'>Move the emitter toward 180° to bring the arrivals closer together. Moving it resets the flash.</p>\
        <label class='field'><span>Mass in solar masses</span>\
        <input type='number' data-key='mass' min='1' max='100000000000' step='any' value='{}'></label>\
        <div class='group' role='group' aria-label='Mass presets in solar masses'>\
        <button type='button' class='button' data-action='set' data-key='mass' data-value='10'>10</button>\
        <button type='button' class='button' data-action='set' data-key='mass' data-value='4000000'>4 million</button>\
        <button type='button' class='button' data-action='set' data-key='mass' data-value='6500000000'>6.5 billion</button></div>\
        <p class='hint'>Double the mass to double the delay in seconds. The paths stay the same in gravitational radii.</p></section>\
        <section class='section echo-settings' id='echo-orientation'{}><h2>Coordinate map</h2>\
        {}{}<p class='hint'>Drag to rotate. Rings are 1 r<sub>g</sub> apart. The horizon is at 2 r<sub>g</sub>, the photon orbit at 3 r<sub>g</sub>. Dots on solid A and diamonds on dashed B mark 2 t<sub>g</sub> steps in coordinate time.</p></section>\
        <section class='section'><h2>Static detector</h2>\
        <p class='hint'>The clock at 6 r<sub>g</sub> starts at the coordinate time of emission from 12 r<sub>g</sub>. The sky marks both directions. The brief afterglow shows when each signal arrives.</p>\
        <div id='echo-measurements'>{}</div></section>",
        dial("separation", "Angular separation", s.separation, 145.0, 179.9), s.mass,
        if s.echo_view == 0 { "" } else { " hidden" },
        dial("rotation", "Map rotation", s.rotation, -180.0, 180.0),
        dial("tilt", "Map tilt", s.tilt, 8.0, 90.0), measurements(s, s.flash()))
}

// Keep every button mounted, including while its corresponding photon moves.
const STAGE: &str = "<div id='echo-scene'></div>\
    <div id='echo-top' class='echo-top'><div class='echo-switch' role='group' aria-label='Echoes view'>\
    <button type='button' id='echo-map-button' data-action='set' data-key='echo_view' data-value='0'>\
    <svg class='icon' viewBox='0 0 24 24' aria-hidden='true'><ellipse cx='12' cy='12' rx='10' ry='4.5' transform='rotate(-24 12 12)'/><circle cx='12' cy='12' r='3'/></svg>3D map</button>\
    <button type='button' id='echo-sky-button' data-action='set' data-key='echo_view' data-value='1'>\
    <svg class='icon' viewBox='0 0 24 24' aria-hidden='true'><path d='M2 12Q12 -2 22 12Q12 26 2 12Z'/><circle cx='12' cy='12' r='3'/></svg>Observer sky</button></div>\
    <span id='echo-hint'></span></div>\
    <button type='button' id='echo-detector' data-action='set' data-key='echo_view' data-value='1' aria-label='View sky from detector at 6 gravitational radii' title='View sky from detector'></button>\
    <div id='echo-deck' class='echo-deck'><div id='echo-stats' class='echo-stats'>\
    <span id='echo-status' aria-hidden='true'></span>\
    <span>Detector τ <output id='echo-clock' aria-label='Elapsed detector time in seconds' aria-live='off'></output></span>\
    <span>Delay <output id='echo-delay' aria-label='Delay on detector clock' aria-live='off'></output></span></div>\
    <div class='echo-actions'><button type='button' data-action='emit' id='echo-emit'>\
    <svg class='icon' viewBox='0 0 24 24' aria-hidden='true'><path d='M12 1v6m0 10v6M1 12h6m10 0h6M4 4l4 4m8 8 4 4m0-16-4 4M8 16l-4 4'/><circle cx='12' cy='12' r='1.5'/></svg>Emit flash</button>\
    <button type='button' data-action='set' data-key='time' id='echo-jump-a' aria-label='Arrival A'>\
    <span>Arrival A</span><span id='echo-time-a'></span></button>\
    <button type='button' data-action='set' data-key='time' id='echo-jump-b' aria-label='Arrival B'>\
    <span>Arrival B</span><span id='echo-time-b'></span></button></div></div>\
    <span class='sr-only' id='echo-feedback' role='status'></span>";

#[derive(Clone, Copy, PartialEq)]
struct Layout {
    width: f64,
    height: f64,
    plot: Rect,
}

impl Layout {
    fn measure(doc: &Document) -> Option<Self> {
        let rect = |id| node(doc, id).get_bounding_client_rect();
        let stage = rect("echo-stage");
        if stage.width() == 0.0 || stage.height() == 0.0 {
            return None;
        }
        // The hint wraps, and on short screens the delay can sit *above*
        // the deck. Use its painted position rather than guessing a footer.
        let header = rect("echo-top");
        let focus = rect("focus");
        let stats = rect("echo-stats");
        let mut bottom = rect("echo-deck").top();
        if stats.height() > 0.0 {
            bottom = bottom.min(stats.top());
        }
        let top = header.bottom().max(focus.bottom());
        Some(Self {
            width: stage.width(),
            height: stage.height(),
            plot: Rect {
                x: (header.left() + focus.right()) * 0.5 - stage.left(),
                y: (top + bottom) * 0.5 - stage.top(),
                rx: (focus.right() - header.left()) * 0.5,
                ry: (bottom - top) * 0.5 - 4.0,
            },
        })
    }
}

#[derive(Clone, Copy, PartialEq)]
struct View {
    layout: Layout,
    separation: f64,
    rotation: f64,
    tilt: f64,
    sky: bool,
    fov: f64,
}

#[derive(Default, Clone, Copy)]
struct Point {
    x: f64,
    y: f64,
    distance: f64,
}

impl Point {
    fn offset(self, other: Self) -> f64 {
        (self.x - other.x).hypot(self.y - other.y)
    }
}

// Axis-aligned text and control bounds in SVG pixels, stored as half-extents.
#[derive(Clone, Copy, PartialEq)]
struct Rect {
    x: f64,
    y: f64,
    rx: f64,
    ry: f64,
}

impl Rect {
    fn label(self, x: f64, y: f64, rx: f64, ry: f64) -> Self {
        let dx = (self.rx - rx).max(0.0);
        let dy = (self.ry - ry).max(0.0);
        Self {
            x: x.clamp(self.x - dx, self.x + dx),
            y: y.clamp(self.y - dy, self.y + dy),
            rx,
            ry,
        }
    }

    fn overlaps(self, other: Self) -> bool {
        (self.x - other.x).abs() < self.rx + other.rx
            && (self.y - other.y).abs() < self.ry + other.ry
    }

    fn covers(self, p: Point, pad: f64) -> bool {
        (self.x - p.x).abs() < self.rx + pad && (self.y - p.y).abs() < self.ry + pad
    }
}

// Camera distance in gravitational radii. The observer in the experiment is
// fixed; this pinhole only projects the equatorial coordinate construction.
const EYE: f64 = 34.0;

struct Projection {
    azimuth: (f64, f64),
    elevation: (f64, f64),
    roll: f64,
    scale: f64,
    center: Point,
}

impl Projection {
    fn plane(&self, x: f64, y: f64) -> Point {
        let (sin, cos) = self.elevation;
        let magnification = self.scale / (1.0 + y * cos / EYE);
        Point {
            x: magnification * x,
            y: -magnification * y * sin,
            distance: 0.0,
        }
    }

    fn frame(v: View, paths: &[Vec<PathPoint>; 2], projected: &mut [Vec<Point>; 2]) -> Self {
        // A portrait print turns the whole page, not the physical separation.
        let plot = v.layout.plot;
        let mut p = Self {
            azimuth: v.rotation.to_radians().sin_cos(),
            elevation: v.tilt.to_radians().sin_cos(),
            roll: -1.18 * ((plot.ry / plot.rx - 0.48) / 0.81).clamp(0.0, 1.0),
            scale: 1.0,
            center: Point::default(),
        };
        let (mut left, mut right, mut top, mut bottom) = (-2.2_f64, 2.2_f64, -2.2_f64, 2.2_f64);
        let (sin, cos) = p.azimuth;
        let (sr, cr) = p.roll.sin_cos();
        for (path, points) in paths.iter().zip(projected.iter_mut()) {
            points.clear();
            points.reserve(path.len());
            for sample in path {
                let plane = p.plane(
                    sample.x * cos - sample.y * sin,
                    sample.x * sin + sample.y * cos,
                );
                let x = plane.x * cr - plane.y * sr;
                let y = plane.x * sr + plane.y * cr;
                left = left.min(x);
                right = right.max(x);
                top = top.min(y);
                bottom = bottom.max(y);
                points.push(Point {
                    x,
                    y,
                    distance: 0.0,
                });
            }
        }
        // Leave room for an outward branch label or the detector's 44 px
        // hit target at either extremum. Never stretch one axis to fit.
        let margin_x = (plot.rx * 0.12).clamp(26.0, 96.0);
        let margin_y = (plot.ry * 0.24).clamp(23.0, 40.0);
        p.scale = (2.0 * (plot.rx - margin_x) / (right - left))
            .min(2.0 * (plot.ry - margin_y) / (bottom - top))
            .max(1.0);
        p.center.x = plot.x - (left + right) * p.scale * 0.5;
        p.center.y = plot.y - (top + bottom) * p.scale * 0.5;
        for points in projected {
            let mut previous: Option<Point> = None;
            for q in points {
                q.x = p.center.x + q.x * p.scale;
                q.y = p.center.y + q.y * p.scale;
                if let Some(prev) = previous {
                    q.distance = prev.distance + prev.offset(*q);
                }
                previous = Some(*q);
            }
        }
        p
    }

    // Perspective image of an exact constant-r circle, including the offset
    // of the ellipse center away from the projection of the origin.
    fn ring(&self, out: &mut String, r: f64, attrs: impl fmt::Display) {
        let (sin, cos) = self.elevation;
        let k = r * cos / EYE;
        let d = 1.0 - k * k;
        let rx = self.scale * r / d.sqrt();
        let ry = self.scale * r * sin / d;
        let cy = k * ry;
        write!(
            out,
            "<ellipse cy='{cy:.2}' rx='{rx:.2}' ry='{ry:.2}' {attrs}/>"
        )
        .unwrap();
    }

    fn grid(&self, out: &mut String) {
        write!(out, "<g transform='translate({:.2} {:.2}) rotate({:.3})' fill='none' stroke='#777778' stroke-width='0.8'>", self.center.x, self.center.y, self.roll.to_degrees()).unwrap();
        for r in 4..=22 {
            if r == 6 || r == 12 {
                self.ring(out, f64::from(r), "stroke='#b2aaa0' opacity='0.47'");
            } else {
                let alpha = 0.35 * (23 - r) as f64 / 19.0;
                self.ring(out, f64::from(r), format_args!("opacity='{alpha:.2}'"));
            }
        }
        out.push_str("<path stroke-opacity='0.24' d='");
        let start = self.azimuth.0.atan2(self.azimuth.1);
        for i in 0..24 {
            let theta = start + TAU * f64::from(i) / 24.0;
            let (y, x) = theta.sin_cos();
            let a = self.plane(2.0 * x, 2.0 * y);
            let b = self.plane(20.0 * x, 20.0 * y);
            write!(out, "M{:.1} {:.1}L{:.1} {:.1}", a.x, a.y, b.x, b.y).unwrap();
        }
        out.push_str("'/>");
        self.ring(
            out,
            3.0,
            "stroke='#d9b897' stroke-dasharray='3 5' stroke-width='1.2' opacity='0.8'",
        );
        // The horizon is a sphere of coordinate radius 2, not the larger
        // optical shadow. Show the near half of the photon orbit in front.
        let radius = 2.0 * self.scale / (1.0 - 4.0 / (EYE * EYE)).sqrt();
        write!(out, "<circle r='{:.2}' fill='url(#echo-rim)' stroke='none'/><circle r='{radius:.2}' fill='#020203' stroke='#cd9764' stroke-width='1.1'/>", radius * 1.62).unwrap();
        out.push_str("<g clip-path='url(#echo-near)'>");
        self.ring(
            out,
            3.0,
            "stroke='#d9b897' stroke-dasharray='3 5' stroke-width='1.2'",
        );
        self.ring(out, 2.0, "stroke='#9b7d66' opacity='0.46'");
        out.push_str("</g></g>");
    }
}

fn defs(out: &mut String) {
    out.push_str("<defs><clipPath id='echo-near'><rect x='-4096' y='0' width='8192' height='4096'/></clipPath>\
        <radialGradient id='echo-rim'><stop offset='0.61' stop-color='#ffbb73' stop-opacity='0.42'/>\
        <stop offset='0.66' stop-color='#f09b57' stop-opacity='0.14'/><stop offset='1' stop-color='#de7536' stop-opacity='0'/></radialGradient>");
    for (id, _, color) in RAYS {
        write!(out, "<radialGradient id='echo-light-{id}'><stop stop-color='#ffffff'/><stop offset='0.13' stop-color='{color}' stop-opacity='0.9'/><stop offset='0.38' stop-color='{color}' stop-opacity='0.24'/><stop offset='1' stop-color='{color}' stop-opacity='0'/></radialGradient>").unwrap();
    }
    out.push_str("</defs>");
}

fn at_time(path: &[PathPoint], projected: &[Point], t: f64) -> Point {
    let i = path.partition_point(|p| p.time < t);
    if i == 0 {
        return projected[0];
    }
    if i == path.len() {
        return projected[i - 1];
    }
    let a = projected[i - 1];
    let b = projected[i];
    let f = (t - path[i - 1].time) / (path[i].time - path[i - 1].time);
    Point {
        x: a.x + f * (b.x - a.x),
        y: a.y + f * (b.y - a.y),
        distance: a.distance + f * (b.distance - a.distance),
    }
}

fn track(out: &mut String, index: usize, path: &[PathPoint], points: &[Point]) {
    let (id, _, color) = RAYS[index];
    write!(
        out,
        "<g stroke='{color}' stroke-linecap='round' stroke-linejoin='round' fill='none'>\
        <defs><path id='echo-track-{id}' d='M"
    )
    .unwrap();
    for p in points {
        write!(out, "{:.2} {:.2} ", p.x, p.y).unwrap();
    }
    write!(out, "'/></defs>\
        <use href='#echo-track-{id}' stroke-width='8' opacity='0.08'/>\
        <use href='#echo-track-{id}' stroke-width='1.7' opacity='0.75'/>\
        <use href='#echo-track-{id}' id='echo-trail-{id}' stroke-width='2.6' stroke-dasharray='0 99999'/>").unwrap();
    if index == 1 {
        // Cut the gaps over both strokes. The moving trail still ends at
        // the interpolated distance on the very same measured path.
        out.push_str("<use href='#echo-track-b' stroke='#08090b' stroke-width='3.5' stroke-linecap='butt' stroke-dasharray='4 10'/>");
    }
    out.push_str("</g>");
    let travel = path.last().unwrap().time;
    let mut t = 2.0;
    while t < travel - 0.25 {
        let p = at_time(path, points, t);
        if index == 0 {
            write!(
                out,
                "<circle cx='{:.2}' cy='{:.2}' r='2.5' stroke='none' fill='{color}'/>",
                p.x, p.y
            )
            .unwrap();
        } else {
            write!(out, "<path d='M{:.2} {:.2}l3 3 -3 3 -3 -3Z' stroke='{color}' stroke-width='1.3' paint-order='normal' fill='#08090b'/>", p.x, p.y - 3.0).unwrap();
        }
        t += 2.0;
    }
}

// A support point in the exterior normal direction keeps the letter on
// the correct side even when the camera looks almost along the chord.
fn branch_label(plot: Rect, points: &[Point], index: usize) -> Rect {
    let a = points[0];
    let b = *points.last().unwrap();
    let side = if index == 0 { 1.0 } else { -1.0 };
    let scale = side / a.offset(b);
    let nx = (b.y - a.y) * scale;
    let ny = (a.x - b.x) * scale;
    let support = |dx: f64, dy: f64| {
        let score = |p: &Point| p.x * dx + p.y * dy;
        let q = points
            .iter()
            .max_by(|p, q| score(p).total_cmp(&score(q)))
            .unwrap();
        plot.label(q.x + dx, q.y + dy, 8.0, 10.0)
    };
    let label = support(18.0 * nx, 18.0 * ny);
    if label.covers(a, 16.0) || label.covers(b, 20.0) {
        // A foreshortened arc can put its apex right beside a site.
        // Try the two shoulders without crossing to the other branch.
        for side in [-9.0, 9.0] {
            let shoulder = support(17.0 * nx - side * ny, 17.0 * ny + side * nx);
            if !shoulder.covers(a, 16.0) && !shoulder.covers(b, 20.0) {
                return shoulder;
            }
        }
    }
    label
}

fn site_label(
    plot: Rect,
    p: Point,
    other: Point,
    paths: &[Vec<Point>; 2],
    labels: &[Rect],
) -> Rect {
    // Prefer the outside of the pair. At an edge move the caption beside
    // the site, rather than clamping it back across its own crosshair.
    let dx = if p.x < other.x { -59.0 } else { 59.0 };
    let mut best = None;
    for ry in [18.0, 10.0] {
        if ry == 18.0 && plot.ry < 120.0 {
            continue;
        }
        let dy = (ry + 23.0) * if p.y < other.y { -1.0 } else { 1.0 };
        for (x, y) in [
            (0.0, dy),
            (dx, 0.0),
            (0.0, -dy),
            (-dx, 0.0),
            (dx, dy),
            (dx, -dy),
            (-dx, dy),
            (-dx, -dy),
        ] {
            let label = plot.label(p.x + x, p.y + y, 35.0, ry);
            if label.covers(p, 19.0)
                || label.covers(other, 19.0)
                || labels.iter().any(|&used| label.overlaps(used))
            {
                continue;
            }
            if !paths.iter().flatten().any(|&q| label.covers(q, 4.0)) {
                return label;
            }
            best.get_or_insert(label);
        }
    }
    best.unwrap_or_else(|| plot.label(p.x + dx, p.y, 35.0, 10.0))
}

fn site(out: &mut String, p: Point, label: Rect, detector: bool) {
    let (name, radius) = if detector {
        ("Detector", 6)
    } else {
        ("Emitter", 12)
    };
    write!(
        out,
        "<g transform='translate({:.2} {:.2})' stroke='{INK}' stroke-width='1.5' fill='none'>",
        p.x, p.y
    )
    .unwrap();
    if detector {
        out.push_str("<circle r='11' fill='#070709'/><path d='M-16 0h9M7 0h9M0 -16v9M0 7v9'/><circle r='2' fill='#faf6ee'/>");
    } else {
        out.push_str(
            "<path d='M-13 0H13M0 -13V13M-7 -7L7 7M-7 7L7 -7'/><circle r='3.5' fill='#faf6ee'/>",
        );
    }
    out.push_str("</g>");
    let x = label.x;
    let tall = label.ry > 10.0;
    let y = label.y + if tall { -3.0 } else { 5.0 };
    write!(
        out,
        "<text x='{x:.1}' y='{y:.1}' font-size='14' font-weight='600'>{name}</text>"
    )
    .unwrap();
    if tall {
        write!(out, "<text x='{x:.1}' y='{:.1}' fill='#d2d1cd' font-family='IBM Plex Mono, monospace' font-size='12'>{radius} r_g</text>", y + 16.0).unwrap();
    }
}

struct Signal {
    pulse: Element,
    track: Option<(Element, Element)>,
}

#[derive(Default)]
struct Scene {
    controls: Option<Controls>,
    layout: Option<Layout>,
    view: Option<View>,
    signals: Option<[Signal; 2]>,
    clock: Option<Element>,
    buffer: String,
    mass: f64,
    time: f64,
    paths: [Vec<PathPoint>; 2],
    projected: [Vec<Point>; 2],
}

impl Scene {
    fn map(&mut self, doc: &Document, out: &mut String, v: View, f: Flash) {
        if self.view.is_none_or(|old| old.separation != v.separation) || self.paths[0].is_empty() {
            self.paths = flash::paths(v.separation);
        }
        let camera = Projection::frame(v, &self.paths, &mut self.projected);
        write!(out, "<desc id='echo-description'>Schwarzschild equatorial coordinates. Emitter at 12 gravitational radii, detector at 6, separation {:.1} degrees. Horizon at 2, photon orbit at 3. Solid A arrives at {:.5} t_g, dashed B at {:.5} t_g. Dots on A and diamonds on B mark 2 t_g steps of coordinate time.</desc><rect width='100%' height='100%' fill='#08090b'/>", v.separation, f.a.travel, f.b.travel).unwrap();
        camera.grid(out);
        out.push_str(
            "<g paint-order='stroke' stroke='#08090b' stroke-width='3' stroke-linejoin='round'>",
        );
        for (index, (path, points)) in self.paths.iter().zip(&self.projected).enumerate() {
            track(out, index, path, points);
        }
        let plot = v.layout.plot;
        let [a, b] = [0, 1].map(|i| {
            let (_, name, color) = RAYS[i];
            let label = branch_label(plot, &self.projected[i], i);
            write!(out, "<text x='{:.1}' y='{:.1}' dy='5' font-size='15' font-weight='600' fill='{color}'>{name}</text>", label.x, label.y).unwrap();
            label
        });
        let source = self.projected[0][0];
        let detector = *self.projected[0].last().unwrap();
        let receiver = site_label(plot, detector, source, &self.projected, &[a, b]);
        let emitter = site_label(plot, source, detector, &self.projected, &[a, b, receiver]);
        site(out, source, emitter, false);
        site(out, detector, receiver, true);
        out.push_str("</g>");
        attr(
            doc,
            "echo-detector",
            "style",
            &format!("left:{:.2}px;top:{:.2}px", detector.x, detector.y),
        );
    }

    fn render(&mut self, doc: &Document, v: View, s: &State, f: Flash) {
        let (w, h) = (v.layout.width, v.layout.height);
        let (root, title) = if v.sky {
            ("echo-sky", "Directions on the detector sky")
        } else {
            (
                "echo-map",
                "Two light paths around a Schwarzschild black hole",
            )
        };
        let mut out = std::mem::take(&mut self.buffer);
        out.clear();
        write!(out, "<svg xmlns='http://www.w3.org/2000/svg' id='{root}' role='img' aria-labelledby='echo-title' aria-describedby='echo-description' width='{w}' height='{h}' viewBox='0 0 {w} {h}' text-anchor='middle' font-family='Space Grotesk, sans-serif' font-size='13' fill='{INK}'><title id='echo-title'>{title}</title>").unwrap();
        defs(&mut out);
        let focal = if v.sky {
            write!(out, "<desc id='echo-description'>Image A is {:.2} degrees right of center. Image B is {:.2} degrees left of center. Each marker lights up at reception.</desc>", f.a.angle.to_degrees(), f.b.angle.to_degrees()).unwrap();
            0.5 * h / f64::from(s.optics(w.round() as u32, h.round() as u32).view.z)
        } else {
            self.map(doc, &mut out, v, f);
            0.0
        };
        for (i, (id, name, color)) in RAYS.into_iter().enumerate() {
            write!(out, "<g id='echo-{id}' fill='{color}'>").unwrap();
            if v.sky {
                let angle = if i == 0 { f.a.angle } else { -f.b.angle };
                let x = 0.5 * w + focal * angle.tan();
                let y = h * 0.5;
                let dash = if i == 0 {
                    ""
                } else {
                    "stroke-dasharray='6 4.21'"
                };
                write!(out, "<g transform='translate({x:.3} {y:.3})'><circle r='13' fill='none' stroke='{color}' stroke-width='1.5' {dash}/><path d='M-19 0h8M11 0h8M0 -19v8M0 11v8' stroke='{color}'/><text y='-27' paint-order='stroke' stroke='#060607' stroke-width='3' font-size='15'>{name}</text>").unwrap();
                if v.layout.plot.y + v.layout.plot.ry - y > 45.0 {
                    write!(out, "<text y='39' paint-order='stroke' stroke='#060607' stroke-width='3' font-family='IBM Plex Mono, monospace'>{:.2}°</text>", angle.abs().to_degrees()).unwrap();
                }
            }
            write!(out, "<g id='echo-pulse-{id}'><circle r='{}' fill='url(#echo-light-{id})'/><circle r='3.4' fill='#fffef6'/></g>", if v.sky { 52 } else { 26 }).unwrap();
            if v.sky {
                out.push_str("</g>");
            }
            out.push_str("</g>");
        }
        out.push_str("</svg>");
        node(doc, "echo-scene").set_inner_html(&out);
        self.buffer = out;
        self.signals = Some(RAYS.map(|(id, _, _)| Signal {
            pulse: node(doc, &format!("echo-pulse-{id}")),
            track: (!v.sky).then(|| {
                (
                    node(doc, &format!("echo-{id}")),
                    node(doc, &format!("echo-trail-{id}")),
                )
            }),
        }));
    }

    fn animate(&mut self, doc: &Document, v: View, s: &State, f: Flash) {
        let redrawn = self.view != Some(v);
        let signals = self.signals.as_ref().unwrap();
        let buf = &mut self.buffer;
        for (i, arrival) in [f.a, f.b].into_iter().enumerate() {
            let signal = &signals[i];
            let age = s.time - arrival.travel;
            let received = age >= 0.0;
            let was_received = self.time >= arrival.travel;
            if let Some((marker, trail)) = signal
                .track
                .as_ref()
                .filter(|_| redrawn || !received || !was_received)
            {
                let p = at_time(&self.paths[i], &self.projected[i], s.time);
                buf.clear();
                write!(buf, "translate({:.2} {:.2})", p.x, p.y).unwrap();
                marker.set_attribute("transform", buf).unwrap_throw();
                buf.clear();
                write!(buf, "{:.2} 99999", p.distance).unwrap();
                trail.set_attribute("stroke-dasharray", buf).unwrap_throw();
            }
            // Persistence is a detector display effect, not a longer emission.
            if redrawn || received || was_received {
                let strength = if received {
                    (-3.2 * age).exp()
                } else if v.sky {
                    0.0
                } else {
                    1.0
                };
                buf.clear();
                write!(buf, "{strength:.3}").unwrap();
                signal.pulse.set_attribute("opacity", buf).unwrap_throw();
            }
            if self.view.is_none_or(|old| old.separation != v.separation)
                || was_received != received
            {
                attr(
                    doc,
                    if i == 0 { "echo-jump-a" } else { "echo-jump-b" },
                    "data-received",
                    if received { "true" } else { "false" },
                );
            }
        }
    }

    fn update(&mut self, doc: &Document, s: &State) {
        let sky = s.echo_view == 1;
        let geometry = self.view.is_none_or(|old| old.separation != s.separation);
        let rescale = geometry || self.mass != s.mass;
        let f = s.flash();
        if let Some(controls) = &mut self.controls {
            controls.sync(doc, s, f);
        }
        if self.view.is_none() {
            node(doc, "echo-stage").set_inner_html(STAGE);
            self.clock = Some(node(doc, "echo-clock"));
        }
        if self.view.is_none_or(|old| old.sky != sky) {
            if sky
                && doc
                    .active_element()
                    .is_some_and(|el| el.id() == "echo-detector")
            {
                let _ = node(doc, "echo-sky-button")
                    .unchecked_into::<web_sys::HtmlElement>()
                    .focus();
            }
            attr(
                doc,
                "echo-stage",
                "data-view",
                if sky { "sky" } else { "map" },
            );
            attr(
                doc,
                "echo-map-button",
                "aria-pressed",
                if sky { "false" } else { "true" },
            );
            attr(
                doc,
                "echo-sky-button",
                "aria-pressed",
                if sky { "true" } else { "false" },
            );
            text(
                doc,
                "echo-hint",
                if sky {
                    "Image angles from the center"
                } else {
                    "Drag to rotate · A dots, B diamonds every 2 t_g"
                },
            );
            self.layout = None;
        }
        if rescale {
            let unit = tg(s.mass);
            let proper = unit * lapse(&s.cam);
            text(doc, "echo-delay", &Seconds(f.delay * unit).to_string());
            for ((id, name, _), arrival) in RAYS.into_iter().zip([f.a, f.b]) {
                let time = Seconds(arrival.travel * proper).to_string();
                let jump = node(doc, &format!("echo-jump-{id}"));
                jump.set_attribute("data-value", &arrival.travel.to_string())
                    .unwrap_throw();
                jump.set_attribute("title", &format!("Jump to {time} on the detector clock"))
                    .unwrap_throw();
                jump.set_attribute(
                    "aria-label",
                    &format!("Arrival {name}, {time} on the detector clock"),
                )
                .unwrap_throw();
                text(doc, &format!("echo-time-{id}"), &time);
            }
        }
        if rescale || self.time != s.time {
            self.buffer.clear();
            write!(self.buffer, "{}", Seconds(s.proper * tg(s.mass))).unwrap();
            self.clock
                .as_ref()
                .unwrap()
                .set_text_content(Some(&self.buffer));
        }
        let status = |t: f64| {
            if t == 0.0 {
                "One flash, two arrivals"
            } else if t < f.a.travel {
                "Both signals in flight"
            } else if t < f.b.travel {
                "A received, waiting for B"
            } else {
                "Both signals received"
            }
        };
        if geometry || status(self.time) != status(s.time) {
            text(doc, "echo-status", status(s.time));
            // The visible status is stowed on short displays. Announce
            // transitions only, never a stream of detector clock ticks.
            text(doc, "echo-feedback", status(s.time));
        }
        let Some(layout) = self.layout.or_else(|| Layout::measure(doc)) else {
            return;
        };
        self.layout = Some(layout);
        let v = View {
            layout,
            separation: s.separation,
            rotation: s.rotation,
            tilt: s.tilt,
            sky,
            fov: s.cam.fov,
        };
        let changed = self.view != Some(v);
        if changed {
            // Defer integration until the map is visible, but never reuse a
            // path from a previous separation after editing in sky view.
            if sky && geometry {
                self.paths = Default::default();
            }
            self.render(doc, v, s, f);
        }
        if changed || self.time != s.time {
            self.animate(doc, v, s, f);
        }
        self.view = Some(v);
        self.mass = s.mass;
        self.time = s.time;
    }
}

thread_local! {
    static SCENE: RefCell<Scene> = RefCell::new(Scene::default());
    static DOC: Document = web_sys::window().unwrap_throw().document().unwrap_throw();
}

pub(crate) fn update(s: &State) {
    DOC.with(|doc| SCENE.with_borrow_mut(|scene| scene.update(doc, s)));
}
