//! Two equatorial null geodesics, viewed either as a coordinate construction
//! or as two directions in the static detector's local sky.
use crate::state::State;
use horizon_physics::{
    flash::{self, Flash, PathPoint},
    lapse, tg,
};
use std::{cell::RefCell, f64::consts::TAU, fmt::Write};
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
    let aspect = f64::from(stage.client_width().max(1)) / f64::from(stage.client_height().max(1));
    let f = s.flash();
    let tan_half = f.a.angle.max(f.b.angle).tan() / (0.76 * aspect);
    s.cam.fov = (2.0 * tan_half.atan()).clamp(140_f64.to_radians(), 170_f64.to_radians());
    if let Some(start) = &mut s.launch {
        start.fov = s.cam.fov;
    }
}

fn seconds(x: f64) -> String {
    if x != 0.0 && !(0.1..1e5).contains(&x) {
        format!("{x:.4e} s")
    } else if x < 1.0 {
        format!("{x:.5} s")
    } else if x < 1000.0 {
        format!("{x:.3} s")
    } else {
        format!("{x:.1} s")
    }
}

fn dial(key: &str, name: &str, value: f64, min: f64, max: f64) -> String {
    format!("<label class='field instrument-dial' for='dial-{key}'><span>{name}</span>\
        <output id='echo-{key}' for='dial-{key}' aria-live='off'>{value:.1}°</output>\
        <span class='dial-track'><input type='range' id='dial-{key}' data-key='{key}' aria-label='{name}' \
        min='{min}' max='{max}' step='0.1' value='{value}'></span></label>")
}

fn measurements(s: &State, f: Flash) -> String {
    let unit = tg(s.mass);
    let mut out = format!(
        "<div class='row'><span>Detector delay</span><output>{}</output></div>\
        <div class='row'><span>Coordinate delay</span><output>{:.5} t_g</output></div>\
        <div class='row'><span>Clock rate dτ/dt</span><output>{:.6}</output></div>\
        <div class='row'><span>1 t<sub>g</sub></span><output>{unit:.6e} s</output></div>",
        seconds(f.delay * unit),
        f.b.travel - f.a.travel,
        lapse(&s.cam)
    );
    for (name, a, sweep) in [("A", f.a, s.separation), ("B", f.b, 360.0 - s.separation)] {
        write!(
            out,
            "<h3>Path {name} · {sweep:.1}° sweep</h3>\
            <div class='row'><span>Coordinate flight</span><output>{:.5} t_g</output></div>\
            <div class='row'><span>Closest radius</span><output>{:.5} r_g</output></div>\
            <div class='row'><span>Sky angle from center</span><output>{:.3}°</output></div>",
            a.travel,
            a.periapsis,
            a.angle.to_degrees()
        )
        .unwrap();
    }
    out
}

pub(crate) fn panel(s: &State) -> String {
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
        {}{}<p class='hint'>Drag to rotate the map. Rings mark Schwarzschild radii in steps of 1 r<sub>g</sub>. The horizon is at 2, the dashed photon orbit at 3. Dots on each path are 2 t<sub>g</sub> apart.</p></section>\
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
    <div class='echo-top'><div class='echo-switch' role='group' aria-label='Echoes view'>\
    <button type='button' id='echo-map-button' data-action='set' data-key='echo_view' data-value='0'>\
    <svg class='icon' viewBox='0 0 24 24' aria-hidden='true'><ellipse cx='12' cy='12' rx='10' ry='4.5' transform='rotate(-24 12 12)'/><circle cx='12' cy='12' r='3'/></svg>3D map</button>\
    <button type='button' id='echo-sky-button' data-action='set' data-key='echo_view' data-value='1'>\
    <svg class='icon' viewBox='0 0 24 24' aria-hidden='true'><path d='M2 12Q12 -2 22 12Q12 26 2 12Z'/><circle cx='12' cy='12' r='3'/></svg>Observer sky</button></div>\
    <span id='echo-hint'></span></div>\
    <button type='button' id='echo-detector' data-action='set' data-key='echo_view' data-value='1' aria-label='View sky from detector' title='View sky from detector'></button>\
    <div class='echo-deck'><div class='echo-stats'>\
    <span id='echo-status' role='status'></span>\
    <span>Detector τ <output id='echo-clock' aria-live='off'></output></span>\
    <span>Delay <output id='echo-delay' aria-label='Delay on detector clock' aria-live='off'></output></span></div>\
    <div class='echo-actions'><button type='button' data-action='emit' id='echo-emit'>\
    <svg class='icon' viewBox='0 0 24 24' aria-hidden='true'><path d='M12 1v6m0 10v6M1 12h6m10 0h6M4 4l4 4m8 8 4 4m0-16-4 4M8 16l-4 4'/><circle cx='12' cy='12' r='1.5'/></svg>Emit flash</button>\
    <button type='button' data-action='set' data-key='time' id='echo-jump-a' aria-label='Arrival A'>\
    <span>Arrival A</span><span id='echo-time-a'></span></button>\
    <button type='button' data-action='set' data-key='time' id='echo-jump-b' aria-label='Arrival B'>\
    <span>Arrival B</span><span id='echo-time-b'></span></button></div></div>";

#[derive(Clone, Copy, PartialEq)]
struct View {
    width: f64,
    height: f64,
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
        let mut p = Self {
            azimuth: v.rotation.to_radians().sin_cos(),
            elevation: v.tilt.to_radians().sin_cos(),
            roll: -1.18 * ((v.height / v.width - 1.12) / 0.54).clamp(0.0, 1.0),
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
        let (header, footer) = if v.height < 300.0 {
            (52.0, if v.width < 570.0 { 69.0 } else { 52.0 })
        } else if v.height <= 430.0 {
            (64.0, 94.0)
        } else if v.width <= 640.0 {
            (112.0, 160.0)
        } else {
            (90.0, 120.0)
        };
        let space = (v.height - header - footer).max(v.height * 0.24);
        let margin = (v.width * 0.08).clamp(32.0, 140.0);
        p.scale = ((v.width - 2.0 * margin) / (right - left))
            .min(space * 0.82 / (bottom - top))
            .max(1.0);
        p.center.x = (v.width - (left + right) * p.scale) * 0.5;
        p.center.y = (v.height + header - footer - (top + bottom) * p.scale) * 0.5;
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
    fn ring(&self, out: &mut String, r: f64, attrs: &str) {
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
                self.ring(out, f64::from(r), &format!("opacity='{alpha:.2}'"));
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

fn track(out: &mut String, index: usize, path: &[PathPoint], points: &[Point], v: View) {
    let (id, name, color) = RAYS[index];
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
        <use href='#echo-track-{id}' stroke-width='1.6' opacity='0.65'/>\
        <use href='#echo-track-{id}' id='echo-trail-{id}' stroke-width='2.6' stroke-dasharray='0 99999'/>\
        </g>").unwrap();
    let travel = path.last().unwrap().time;
    let mut t = 2.0;
    while t < travel - 0.25 {
        let p = at_time(path, points, t);
        let inside = if index == 0 { color } else { "#111113" };
        write!(out, "<circle cx='{:.2}' cy='{:.2}' r='2' stroke='{color}' stroke-width='1.3' fill='{inside}'/>", p.x, p.y).unwrap();
        t += 2.0;
    }
    // Label each branch on the outside of the arc, irrespective of azimuth.
    let a = points[0];
    let b = points[points.len() - 1];
    let nx = (b.y - a.y) / a.offset(b);
    let ny = (a.x - b.x) / a.offset(b);
    let side = if index == 0 { 1.0 } else { -1.0 };
    let score = |p: &Point| side * ((p.x - a.x) * nx + (p.y - a.y) * ny);
    let q = points
        .iter()
        .max_by(|p, q| score(p).total_cmp(&score(q)))
        .unwrap();
    let x = (q.x + side * 19.0 * nx).clamp(10.0, v.width.max(20.0) - 10.0);
    let y = q.y + side * 19.0 * ny;
    write!(out, "<text x='{x:.1}' y='{y:.1}' dy='5' font-size='15' font-weight='600' fill='{color}'>{name}</text>").unwrap();
}

fn site(out: &mut String, p: Point, v: View, detector: bool) {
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
    if v.height >= 300.0 {
        let x = p.x.clamp(36.0, v.width.max(72.0) - 36.0);
        let up = p.y < v.height * 0.48;
        let tall = v.height >= 500.0;
        let y = p.y
            + if up {
                if tall {
                    -41.0
                } else {
                    -23.0
                }
            } else {
                33.0
            };
        write!(
            out,
            "<text x='{x:.1}' y='{y:.1}' font-size='14' font-weight='600'>{name}</text>"
        )
        .unwrap();
        if tall {
            write!(out, "<text x='{x:.1}' y='{:.1}' fill='#c8c4bf' font-family='monospace' font-size='12'>{radius} r_g</text>", y + 16.0).unwrap();
        }
    }
}

#[derive(Default)]
struct Scene {
    view: Option<View>,
    mass: f64,
    time: f64,
    paths: [Vec<PathPoint>; 2],
    projected: [Vec<Point>; 2],
}

impl Scene {
    fn map(&mut self, doc: &Document, out: &mut String, v: View) {
        if self.view.is_none_or(|old| old.separation != v.separation) || self.paths[0].is_empty() {
            self.paths = flash::paths(v.separation);
        }
        let camera = Projection::frame(v, &self.paths, &mut self.projected);
        write!(out, "<rect width='100%' height='100%' fill='#08090b'/><desc>Schwarzschild equatorial coordinates. Separation {:.1} degrees. Horizon at 2 gravitational radii, dashed photon orbit at 3. Each dot marks 2 units of coordinate time.</desc>", v.separation).unwrap();
        camera.grid(out);
        out.push_str(
            "<g paint-order='stroke' stroke='#08090b' stroke-width='3' stroke-linejoin='round'>",
        );
        for (index, (path, points)) in self.paths.iter().zip(&self.projected).enumerate() {
            track(out, index, path, points, v);
        }
        let source = self.projected[0][0];
        let detector = *self.projected[0].last().unwrap();
        site(out, source, v, false);
        site(out, detector, v, true);
        out.push_str("</g>");
        attr(
            doc,
            "echo-detector",
            "style",
            &format!("left:{:.2}px;top:{:.2}px", detector.x, detector.y),
        );
    }

    fn render(&mut self, doc: &Document, v: View, s: &State, f: Flash) {
        let (w, h) = (v.width, v.height);
        let (root, title) = if v.sky {
            ("echo-sky", "Directions on the detector sky")
        } else {
            (
                "echo-map",
                "Two light paths around a Schwarzschild black hole",
            )
        };
        let mut out = format!("<svg xmlns='http://www.w3.org/2000/svg' id='{root}' role='img' width='{w}' height='{h}' viewBox='0 0 {w} {h}' text-anchor='middle' font-family='Space Grotesk, sans-serif' font-size='13' fill='{INK}'><title>{title}</title>");
        defs(&mut out);
        if !v.sky {
            self.map(doc, &mut out, v);
        }
        let focal = if v.sky {
            0.5 * h / f64::from(s.optics(w as u32, h as u32).view.z)
        } else {
            0.0
        };
        for (i, (id, name, color)) in RAYS.into_iter().enumerate() {
            write!(out, "<g id='echo-{id}' fill='{color}'>").unwrap();
            if v.sky {
                let angle = if i == 0 { f.a.angle } else { -f.b.angle };
                let x = 0.5 * w + focal * angle.tan();
                let y = h * 0.5;
                write!(out, "<g transform='translate({x:.3} {y:.3})'><circle r='13' fill='none' stroke='{color}' stroke-width='1.4'/><path d='M-19 0h8M11 0h8M0 -19v8M0 11v8' stroke='{color}'/><text y='-27' paint-order='stroke' stroke='#060607' stroke-width='3' font-size='15'>{name}</text>").unwrap();
                if h > 300.0 {
                    write!(out, "<text y='39' paint-order='stroke' stroke='#060607' stroke-width='3' font-family='monospace'>{:.2}°</text>", angle.abs().to_degrees()).unwrap();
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
    }

    fn animate(&self, doc: &Document, v: View, s: &State, f: Flash) {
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
        if self.view.is_none()
            || status(self.time) != status(s.time)
            || self.view.is_some_and(|old| old.separation != v.separation)
        {
            text(doc, "echo-status", status(s.time));
        }
        for (i, arrival) in [f.a, f.b].into_iter().enumerate() {
            let age = s.time - arrival.travel;
            let (marker, trail, pulse, jump) = if i == 0 {
                ("echo-a", "echo-trail-a", "echo-pulse-a", "echo-jump-a")
            } else {
                ("echo-b", "echo-trail-b", "echo-pulse-b", "echo-jump-b")
            };
            if !v.sky {
                let p = at_time(&self.paths[i], &self.projected[i], s.time);
                attr(
                    doc,
                    marker,
                    "transform",
                    &format!("translate({:.2} {:.2})", p.x, p.y),
                );
                attr(
                    doc,
                    trail,
                    "stroke-dasharray",
                    &format!("{:.2} 99999", p.distance),
                );
            }
            // Persistence is a detector display effect, not a longer emission.
            if age >= 0.0 || self.time >= arrival.travel || self.view != Some(v) {
                let strength = if age >= 0.0 {
                    (-3.2 * age).exp()
                } else if v.sky {
                    0.0
                } else {
                    1.0
                };
                attr(doc, pulse, "opacity", &format!("{strength:.3}"));
            }
            if self.view != Some(v) || (self.time >= arrival.travel) != (age >= 0.0) {
                attr(
                    doc,
                    jump,
                    "data-received",
                    if age >= 0.0 { "true" } else { "false" },
                );
            }
        }
    }

    fn update(&mut self, doc: &Document, stage: Element, s: &State) {
        let v = View {
            width: f64::from(stage.client_width()),
            height: f64::from(stage.client_height()),
            separation: s.separation,
            rotation: s.rotation,
            tilt: s.tilt,
            sky: s.echo_view == 1,
            fov: s.cam.fov,
        };
        if v.width == 0.0 || v.height == 0.0 {
            return;
        }
        let changed = self.view != Some(v);
        let rescale =
            self.mass != s.mass || self.view.is_none_or(|old| old.separation != v.separation);
        if !changed && !rescale && s.time == self.time {
            return;
        }
        if self.view.is_none() {
            stage.set_inner_html(STAGE);
        }
        let f = s.flash();
        if self.view.is_none_or(|old| old.sky != v.sky) {
            stage
                .set_attribute("data-view", if v.sky { "sky" } else { "map" })
                .unwrap_throw();
            attr(
                doc,
                "echo-map-button",
                "aria-pressed",
                if v.sky { "false" } else { "true" },
            );
            attr(
                doc,
                "echo-sky-button",
                "aria-pressed",
                if v.sky { "true" } else { "false" },
            );
            node(doc, "echo-orientation")
                .unchecked_into::<web_sys::HtmlElement>()
                .set_hidden(v.sky);
            text(
                doc,
                "echo-hint",
                if v.sky {
                    "Image angles from the center"
                } else {
                    "Equatorial coordinates · Drag to rotate"
                },
            );
        }
        if changed {
            // Defer integration until the map is visible, but never reuse a
            // path from a previous separation after editing in sky view.
            if v.sky && self.view.is_some_and(|old| old.separation != v.separation) {
                self.paths = Default::default();
            }
            self.render(doc, v, s, f);
            for (key, value) in [
                ("rotation", v.rotation),
                ("tilt", v.tilt),
                ("separation", v.separation),
            ] {
                let input = node(doc, &format!("dial-{key}")).unchecked_into::<HtmlInputElement>();
                if (input.value_as_number() - value).abs() > 0.05 {
                    input.set_value_as_number(value);
                }
                text(doc, &format!("echo-{key}"), &format!("{value:.1}°"));
            }
        }
        if rescale {
            let unit = tg(s.mass);
            let proper = unit * lapse(&s.cam);
            text(doc, "echo-delay", &seconds(f.delay * unit));
            for (id, a) in [("a", f.a), ("b", f.b)] {
                let time = seconds(a.travel * proper);
                let jump = format!("echo-jump-{id}");
                attr(doc, &jump, "data-value", &a.travel.to_string());
                attr(
                    doc,
                    &jump,
                    "title",
                    &format!("Jump to {time} on the detector clock"),
                );
                attr(doc, &jump, "aria-describedby", &format!("echo-time-{id}"));
                text(doc, &format!("echo-time-{id}"), &time);
            }
            node(doc, "echo-measurements").set_inner_html(&measurements(s, f));
        }
        if rescale || self.time != s.time {
            text(doc, "echo-clock", &seconds(s.proper * tg(s.mass)));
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
}

pub(crate) fn update(s: &State) {
    let doc = web_sys::window().unwrap_throw().document().unwrap_throw();
    let stage = node(&doc, "echo-stage");
    SCENE.with_borrow_mut(|scene| scene.update(&doc, stage, s));
}
