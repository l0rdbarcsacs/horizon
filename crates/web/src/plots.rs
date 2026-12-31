//! Self-contained, resolution-independent radio figures. All dynamic labels are
//! numbers or names from the station catalogue, never strings from a file.
use std::fmt::Write;

use base64::{engine::general_purpose::STANDARD, Engine};
use horizon_radio::{
    array::STATIONS, eht::Bin, Image, Interval, Observation, Posterior, Source, N,
};

const INK: &str = "#faf6ee";
const COPPER: &str = "#ffbd75";
const GRID: &str = "#404146";
const AXIS: &str = "#88898d";

fn svg(kind: &str, size: &str, label: &str) -> String {
    // Expose individual posterior panels and EHT bins, but not thousands
    // of separate nodes for the raw visibilities.
    let role = match kind {
        "corner" | "comparison" => "group",
        _ => "img",
    };
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" class="radio-graph graph-{kind}" width="100%" viewBox="0 0 {size}" role="{role}" aria-label="{label}" fill="#e0ded8" font-family="'IBM Plex Mono',ui-monospace,monospace" font-size="14" letter-spacing="0">"##
    )
}

/// Preserve the readout's fixed precision unless it would erase a measurement.
pub(crate) fn measured(value: f64, digits: usize) -> String {
    let mut out = String::new();
    push_measured(&mut out, value, digits);
    out
}

// Write point titles directly into the SVG. Check the actual rounded text
// rather than approximating the half-way decimal threshold in binary.
fn push_measured(out: &mut String, value: f64, digits: usize) {
    let start = out.len();
    let value = if value == 0.0 { 0.0 } else { value };
    write!(out, "{value:.digits$}").unwrap();
    if value != 0.0
        && out[start..]
            .bytes()
            .all(|b| matches!(b, b'0' | b'.' | b'-'))
    {
        out.truncate(start);
        write!(out, "{value:.2e}").unwrap();
    }
}

// Black at zero. The two wings have comparable luminance but distinct hues,
// including at their extremes, so a negative lobe never looks like a hot spot.
const HOT: [[u8; 3]; 7] = [
    [5, 5, 8],
    [58, 14, 27],
    [130, 28, 35],
    [206, 57, 24],
    [251, 119, 38],
    [255, 193, 92],
    [255, 248, 212],
];
const COLD: [[u8; 3]; 7] = [
    HOT[0],
    [10, 29, 54],
    [15, 63, 101],
    [20, 99, 154],
    [37, 151, 200],
    [98, 207, 228],
    [186, 248, 255],
];

struct Tone {
    peak: f64,
    signed: bool,
}

impl Tone {
    fn new(image: &Image, signed: bool) -> Self {
        let peak = image.pixels.iter().fold(0.0_f64, |peak, &v| {
            peak.max(if signed { v.abs() } else { v })
        });
        Self { peak, signed }
    }

    // A monotone display stretch, stronger for the faint outer emission of
    // intensity maps. Signed maps apply precisely the same gain on both sides.
    fn index(&self, value: f64) -> u8 {
        let t = if self.peak > 0.0 {
            value / self.peak
        } else {
            0.0
        };
        if self.signed {
            (128.0 + 127.0 * t / (0.45 + 0.55 * t.abs())).round() as u8
        } else {
            let t = t.max(0.0);
            (255.0 * t / (0.2 + 0.8 * t)).round() as u8
        }
    }

    fn palette(&self) -> [u8; 768] {
        let mut rgb = [0; 768];
        for (index, color) in rgb.as_chunks_mut::<3>().0.iter_mut().enumerate() {
            let t = if self.signed {
                (index as f64 - 128.0) / 127.0
            } else {
                index as f64 / 255.0
            };
            let stops = if t < 0.0 { &COLD } else { &HOT };
            let x = t.abs().min(1.0) * (stops.len() - 1) as f64;
            let i = (x as usize).min(stops.len() - 2);
            let f = x - i as f64;
            for (channel, out) in color.iter_mut().enumerate() {
                *out = ((1.0 - f) * f64::from(stops[i][channel])
                    + f * f64::from(stops[i + 1][channel]))
                .round() as u8;
            }
        }
        rgb
    }
}

fn encode(width: usize, height: usize, indices: &[u8], tone: &Tone) -> Vec<u8> {
    let mut bytes = Vec::new();
    {
        let palette = tone.palette();
        let mut encoder = png::Encoder::new(&mut bytes, width as u32, height as u32);
        encoder.set_color(png::ColorType::Indexed);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.set_palette(palette.as_slice());
        encoder.set_compression(png::Compression::Fast);
        let mut writer = encoder.write_header().expect("valid indexed PNG header");
        writer
            .write_image_data(indices)
            .expect("complete in-memory raster");
    }
    bytes
}

fn raster(image: &Image, tone: &Tone, scale: usize) -> Vec<u8> {
    // Interpolate brightness, not colour. An odd enlargement factor preserves
    // every native pixel centre and the exact field edges on both axes.
    let side = N * scale;
    let grid: Vec<_> = (0..side)
        .map(|i| {
            let x = ((i as f64 + 0.5) / scale as f64 - 0.5).clamp(0.0, (N - 1) as f64);
            let left = (x as usize).min(N - 2);
            (left, x - left as f64)
        })
        .collect();
    let mut pixels = Vec::with_capacity(side * side);
    let mut row = [0.0; N];
    for &(y, fy) in &grid {
        for (x, value) in row.iter_mut().enumerate() {
            let k = y * N + x;
            *value = (1.0 - fy) * image.pixels[k] + fy * image.pixels[k + N];
        }
        for &(x, fx) in &grid {
            pixels.push(tone.index((1.0 - fx) * row[x] + fx * row[x + 1]));
        }
    }
    encode(side, side, &pixels, tone)
}

/// Full-size, annotation-free export with the same transfer as the inline map.
pub(crate) fn png(image: &Image, signed: bool) -> Vec<u8> {
    raster(image, &Tone::new(image, signed), 17)
}

fn embed(out: &mut String, geometry: &str, bytes: &[u8]) {
    write!(
        out,
        r#"<image {geometry} preserveAspectRatio="none" href="data:image/png;base64,"#
    )
    .unwrap();
    STANDARD.encode_string(bytes, out);
    out.push_str(r#""/>"#);
}

fn magnitude(value: f64) -> String {
    if value == 0.0 {
        "0".into()
    } else if !(0.001..1000.0).contains(&value) {
        format!("{value:.2e}")
    } else {
        let precision = (2.0 - value.log10().floor()) as usize;
        format!("{value:.precision$}")
    }
}

pub(crate) fn map(image: &Image, signed: bool) -> String {
    let tone = Tone::new(image, signed);
    let peak = magnitude(tone.peak);
    let low = if signed && tone.peak > 0.0 {
        format!("−{peak}")
    } else {
        "0".into()
    };
    let field = image.field_uas;
    let mut out = svg("map", "320 320", &format!(
        "Sky map, {field:.1} microarcseconds across. North up, east right. Colour scale {low} to {peak}."
    ));
    if tone.peak > 0.0 {
        out.push_str(if signed {
            "<desc>Blue is negative, black is zero and warm colours are positive. Equal gain on both sides of the centre tick. The key is linear in value.</desc>"
        } else {
            "<desc>Black is zero. Brighter colours show stronger positive emission. The key is linear in value.</desc>"
        });
    }
    embed(
        &mut out,
        r#"x="16" y="4" width="288" height="288""#,
        &raster(image, &tone, 3),
    );
    // Angular fiducials stay at the edges, outside the measured area.
    write!(
        out,
        r#"<g stroke="{AXIS}" fill="none"><rect x="16" y="4" width="288" height="288"/><path d=""#
    )
    .unwrap();
    for i in 1..16 {
        let x = 16 + 18 * i;
        let y = 4 + 18 * i;
        let length = if i % 4 == 0 { 6 } else { 3 };
        write!(out, "M16 {y}h-{length}M304 {y}h{length}M{x} 4v-3M{x} 292v3").unwrap();
    }
    out.push_str(r#""/></g>"#);
    let bar = [10, 20, 30, 40, 50]
        .into_iter()
        .rev()
        .find(|&n| f64::from(n) <= field / 4.0)
        .unwrap_or(10);
    let width = 288.0 * f64::from(bar) / field;
    write!(out, r##"<g fill="{INK}" stroke="#050508" stroke-width="3" stroke-linejoin="round" paint-order="stroke">
        <path d="M32 38v23h23M29 42l3-5 3 5M51 58l5 3-5 3M32 274h{width:.2}m0 -4v8M32 270v8" fill="none" stroke-width="1.8" stroke="{INK}"/>
        <text x="32" y="30" text-anchor="middle">N</text><text x="62" y="66">E</text>
        <text x="32" y="263">{bar} µas</text><text x="290" y="278" text-anchor="end">{field:.1} µas FoV</text></g>
        <text x="90" y="312" text-anchor="end">{low}</text><text x="230" y="312">{peak}</text>"##).unwrap();
    if tone.peak > 0.0 {
        // Sample the transfer at *linear* value intervals for an honest key.
        let key: [u8; 257] = std::array::from_fn(|i| {
            let t = i as f64 / 256.0;
            tone.index(tone.peak * if signed { 2.0 * t - 1.0 } else { t })
        });
        embed(
            &mut out,
            r#"x="97" y="302" width="126" height="9""#,
            &encode(key.len(), 1, &key, &tone),
        );
        if signed {
            write!(out, r#"<path stroke="{INK}" d="M160 299v15"/>"#).unwrap();
        }
    }
    out.push_str("</svg>");
    out
}

// Use round tick intervals, with a common scientific multiplier for unusually
// short baselines or faint data. Coordinates stay in the supplied physical unit.
struct Axis {
    step: f64,
    exponent: i32,
    limit: f64,
}

impl Axis {
    fn new(max: f64, divisions: usize) -> Self {
        // Keep the reciprocal pixel scale finite even for subnormal values
        // in imported observations; a zero-length baseline stays at zero.
        let max = if max > 0.0 { max.max(1e-300) } else { 1.0 };
        let exponent = if (1.0..1000.0).contains(&max) {
            0
        } else {
            max.log10().floor() as i32
        };
        let scale = 10.0_f64.powi(exponent);
        let raw = max / scale * 1.03 / divisions as f64;
        let decade = 10.0_f64.powf(raw.log10().floor());
        let step = [1.0, 1.5, 2.0, 2.5, 3.0, 4.0, 5.0, 6.0, 8.0, 10.0]
            .into_iter()
            .find(|&n| n * decade >= raw)
            .unwrap_or(10.0)
            * decade;
        Self {
            step,
            exponent,
            limit: step * divisions as f64 * scale,
        }
    }

    fn unit(&self, unit: &str) -> String {
        if self.exponent == 0 {
            unit.into()
        } else {
            format!("1e{} {unit}", self.exponent)
        }
    }

    fn tick(&self, i: i32) -> String {
        let value = format!("{:.2}", self.step * f64::from(i));
        value.trim_end_matches('0').trim_end_matches('.').to_owned()
    }
}

pub(crate) fn uv(obs: &Observation) -> String {
    let max = obs
        .samples
        .iter()
        .fold(0.0_f64, |m, s| m.max(s.u.abs()).max(s.v.abs()));
    let axis = Axis::new(max, 2);
    let unit = axis.unit("Gλ");
    let mut out = svg(
        "uv",
        "320 320",
        &format!(
            "Fourier plane: {} measured visibilities. Both axes in {unit}, u right and v up.",
            obs.samples.len()
        ),
    );
    write!(out, r#"<desc>Filled circles are measurements. Open circles are their conjugates reflected through the origin, not additional observations. Largest absolute coordinate: {} Gλ.</desc>
        <circle cx="51" cy="13" r="3.4" fill="{COPPER}"/><text x="62" y="18">Measured</text>
        <circle cx="181" cy="13" r="3.4" fill="none" stroke="{INK}" stroke-width="1.5"/><text x="192" y="18">Conjugate</text>
        <g fill="none" stroke="{GRID}"><rect x="48" y="32" width="240" height="240"/>
        <circle cx="168" cy="152" r="60"/><circle cx="168" cy="152" r="120"/>
        <path d="M108 32v240M228 32v240M48 92h240M48 212h240" stroke-dasharray="3 4"/>
        <path stroke="{AXIS}" d="M48 152h240M168 32v240"/></g>"#, measured(max, 4)).unwrap();
    for i in -2..=2 {
        let x = 168 + 60 * i;
        let y = 152 - 60 * i;
        let tick = axis.tick(i);
        write!(out, r#"<text x="{x}" y="291" text-anchor="middle">{tick}</text><text x="41" y="{}" text-anchor="end">{tick}</text>"#, y + 5).unwrap();
    }
    write!(
        out,
        r#"<text x="168" y="314" text-anchor="middle">u ({unit})</text>
        <text transform="translate(309 152) rotate(-90)" text-anchor="middle">v ({unit})</text>
        <path fill="none" stroke="{INK}" stroke-width="1.25" stroke-opacity=".76" d=""#
    )
    .unwrap();
    let px = 120.0 / axis.limit;
    for s in &obs.samples {
        write!(
            out,
            "M{:.2} {:.2}a2 2 0 1 0 4 0a2 2 0 1 0-4 0",
            166.0 - s.u * px,
            152.0 + s.v * px
        )
        .unwrap();
    }
    write!(out, r#""/><g fill="{COPPER}">"#).unwrap();
    for s in &obs.samples {
        write!(
            out,
            r#"<circle cx="{:.2}" cy="{:.2}" r="2.25"><title>{} / {} · "#,
            168.0 + s.u * px,
            152.0 - s.v * px,
            STATIONS[s.a as usize],
            STATIONS[s.b as usize]
        )
        .unwrap();
        if s.hour > 0.0 {
            out.push('+');
        }
        push_measured(&mut out, s.hour, 2);
        out.push_str(" h · (u, v) = (");
        push_measured(&mut out, s.u, 4);
        out.push_str(", ");
        push_measured(&mut out, s.v, 4);
        out.push_str(") Gλ</title></circle>");
    }
    out.push_str("</g></svg>");
    out
}

struct Flux {
    baseline: f64,
    measured: f64,
    model: Option<f64>,
    count: usize,
}

pub(crate) fn amplitudes(obs: &Observation, predicted: Option<&[[f64; 2]]>) -> String {
    let points = obs.samples.iter().enumerate().map(|(i, s)| Flux {
        baseline: s.u.hypot(s.v),
        measured: s.re.hypot(s.im),
        model: predicted.map(|values| values[i][0].hypot(values[i][1])),
        count: 1,
    });
    flux_plot(points, false)
}

pub(crate) fn comparison(bins: &[Bin]) -> String {
    flux_plot(
        bins.iter().map(|bin| Flux {
            baseline: bin.baseline,
            measured: bin.measured,
            model: Some(bin.model),
            count: bin.count,
        }),
        true,
    )
}

fn flux_plot(points: impl Iterator<Item = Flux> + Clone, public: bool) -> String {
    let mut longest = 0.0_f64;
    let mut brightest = 0.0_f64;
    let mut model_peak: Option<f64> = None;
    let mut samples = 0;
    let mut marks = 0;
    for point in points.clone() {
        longest = longest.max(point.baseline);
        brightest = brightest.max(point.measured);
        if let Some(value) = point.model {
            model_peak = Some(value.max(model_peak.unwrap_or_default()));
        }
        samples += point.count;
        marks += 1;
    }
    let x = Axis::new(longest, 4);
    let y = Axis::new(brightest.max(model_peak.unwrap_or_default()), 4);
    let (kind, label, series, unit, suffix) = if public {
        (
            "comparison",
            "M87* EHT and model amplitudes versus mean projected baseline",
            "EHT",
            y.unit("Relative |V|"),
            " (relative)",
        )
    } else {
        (
            "amplitudes",
            "Visibility amplitude versus projected baseline",
            "Measured",
            format!("|V| ({})", y.unit("Jy")),
            " Jy",
        )
    };
    let mut out = svg(kind, "360 230", label);
    if public {
        write!(out, "<desc>{samples} samples in {marks} nonempty bins. Each series is divided by its own shortest-bin mean. Lines pair measurements and model values within each bin.").unwrap();
    } else {
        write!(
            out,
            "<desc>{samples} measurements. Brighter circles indicate overlapping samples."
        )
        .unwrap();
    }
    write!(
        out,
        " Longest plotted baseline: {} Gλ. Peak {series} amplitude: {}{suffix} (circles).",
        measured(longest, 4),
        measured(brightest, 4)
    )
    .unwrap();
    if let Some(peak) = model_peak {
        write!(
            out,
            " Peak model amplitude: {}{suffix} (open diamonds).",
            measured(peak, 4)
        )
        .unwrap();
    }
    write!(
        out,
        r#"</desc><g font-size="15" aria-hidden="true"><text x="5" y="17">{unit}</text>"#
    )
    .unwrap();
    if model_peak.is_some() {
        write!(out, r#"<circle cx="161" cy="12" r="3.4" fill="{COPPER}"/><text x="172" y="17">{series}</text>
            <path d="M278 7l5 5-5 5-5-5z" fill="none" stroke="{INK}" stroke-width="1.5"/><text x="290" y="17">Model</text>"#).unwrap();
    }
    write!(
        out,
        r#"<path d="M48 178h288" stroke="{AXIS}" stroke-width="1.3"/>"#
    )
    .unwrap();
    for i in 0..=4 {
        let a = 48 + i * 72;
        let b = 178 - i * 36;
        if i != 0 {
            write!(
                out,
                r#"<path d="M48 {b}h288" stroke="{GRID}" stroke-dasharray="4 4"/>"#
            )
            .unwrap();
        }
        write!(out, r#"<path d="M{a} 178v5M43 {b}h5" stroke="{AXIS}"/>
            <text x="38" y="{}" text-anchor="end">{}</text><text x="{a}" y="199" text-anchor="middle">{}</text>"#, b + 5, y.tick(i), x.tick(i)).unwrap();
    }
    // Composite each raw dot separately: coincident samples build up in
    // brightness without jitter or aggregation. Binned means stay opaque.
    let (radius, opacity, diamond, stroke) = if public {
        (3.3, 1.0, "m0 -6l6 6-6 6-6-6z", 1.5)
    } else {
        (2.0, 0.57, "m0 -4l4 4-4 4-4-4z", 1.2)
    };
    write!(
        out,
        r#"<text x="192" y="223" text-anchor="middle">Baseline ({})</text></g>
        <g fill="{COPPER}" fill-opacity="{opacity}" stroke-width="{stroke}">"#,
        x.unit("Gλ")
    )
    .unwrap();
    // A Gλ radius does not encode position angle. Never interpolate across
    // unobserved spacings or connect samples from different orientations.
    for point in points {
        let px = 48.0 + point.baseline * 288.0 / x.limit;
        let py = 178.0 - point.measured * 144.0 / y.limit;
        out.push_str(if public {
            r#"<g role="img"><title>Mean baseline "#
        } else {
            "<g><title>Baseline "
        });
        push_measured(&mut out, point.baseline, 4);
        write!(out, " Gλ · {series} ").unwrap();
        push_measured(&mut out, point.measured, 4);
        out.push_str(suffix);
        if let Some(value) = point.model {
            out.push_str(" · Model ");
            push_measured(&mut out, value, 4);
            out.push_str(suffix);
        }
        if public {
            let noun = if point.count == 1 {
                "sample"
            } else {
                "samples"
            };
            write!(out, " · {} {noun}", point.count).unwrap();
        }
        out.push_str("</title>");
        if let Some(value) = point.model {
            let my = 178.0 - value * 144.0 / y.limit;
            if public {
                write!(
                    out,
                    r#"<path d="M{px:.2} {py:.2}V{my:.2}" stroke="{AXIS}"/>"#
                )
                .unwrap();
            }
            write!(out, r#"<path d="M{px:.2} {my:.2}{diamond}" stroke="{INK}" stroke-opacity="{opacity}" fill="none"/>"#).unwrap();
        }
        write!(
            out,
            r#"<circle cx="{px:.2}" cy="{py:.2}" r="{radius}"/></g>"#
        )
        .unwrap();
    }
    out.push_str("</g></svg>");
    out
}

const BINS: usize = 24;
const SIDE: usize = BINS * 5;
const DENSITY: [&str; 10] = [
    "#914a2c", "#a6542e", "#ba5f32", "#ce6b37", "#df7d3e", "#ef914b", "#fca560", "#ffbf7c",
    "#ffd59d", "#fff1cc",
];

struct Range {
    min: f64,
    max: f64,
    precision: usize,
}

impl Range {
    fn spanning(min: f64, max: f64) -> Self {
        let span = max - min;
        let precision = (1.0 - span.log10().floor()).clamp(0.0, 3.0) as usize;
        let units = 10.0_f64.powi(precision as i32);
        let pad = (span * 0.025).max(0.5 / units);
        let lower = ((min - pad) * units).floor() / units;
        let upper = ((max + pad) * units).ceil() / units;
        Self {
            min: lower,
            max: if upper == 0.0 { 0.0 } else { upper },
            precision,
        }
    }

    fn fraction(&self, x: f64) -> f64 {
        (x - self.min) / (self.max - self.min)
    }

    fn bin(&self, x: f64) -> usize {
        ((self.fraction(x) * BINS as f64) as usize).min(BINS - 1)
    }
}

fn marginal(out: &mut String, bins: &[u32; BINS], range: &Range, interval: Interval, label: &str) {
    let peak = f64::from(*bins.iter().max().unwrap());
    write!(out, r#"<g role="img"><title>{label}: {BINS} equal bins from {} to {}. Peak bin: {peak} draws.</title>"#, range.min, range.max).unwrap();
    let low = range.fraction(interval.low) * SIDE as f64;
    let high = range.fraction(interval.high) * SIDE as f64;
    let mid = range.fraction(interval.median) * SIDE as f64;
    write!(out, r#"<rect x="{low:.2}" width="{:.2}" height="{SIDE}" fill="{COPPER}" fill-opacity=".17"/>
        <path stroke="{COPPER}" stroke-width="1.6" fill="{COPPER}" fill-opacity=".23" d="M0 {SIDE}"#, high - low).unwrap();
    for count in bins {
        let y = SIDE as f64 - (SIDE - 6) as f64 * f64::from(*count) / peak;
        write!(out, "V{y:.1}h5").unwrap();
    }
    write!(
        out,
        r#"V{SIDE}"/><path d="M{mid:.2} 0v{SIDE}" stroke="{INK}" stroke-width="2"/></g>"#
    )
    .unwrap();
}

fn joint(out: &mut String, bins: &[[u32; BINS]; BINS], x_label: &str, y_label: &str) {
    let peak = f64::from(*bins.iter().flatten().max().unwrap());
    write!(out, r#"<g role="img"><title>{x_label} horizontally, {y_label} vertically. {BINS} by {BINS} bins. Peak cell: {peak} draws.</title>"#).unwrap();
    let mut paths: [String; DENSITY.len()] = Default::default();
    for (y, row) in bins.iter().rev().enumerate() {
        for (x, &count) in row.iter().enumerate() {
            if count != 0 {
                let level = (f64::from(count) / peak).sqrt() * (DENSITY.len() - 1) as f64;
                write!(
                    paths[level.round() as usize],
                    "M{} {}h5v5h-5z",
                    x * 5,
                    y * 5
                )
                .unwrap();
            }
        }
    }
    for (path, color) in paths.iter().zip(DENSITY) {
        if !path.is_empty() {
            write!(
                out,
                r#"<path fill="{color}" shape-rendering="crispEdges" d="{path}"/>"#
            )
            .unwrap();
        }
    }
    out.push_str("</g>");
}

pub(crate) fn corner(p: &Posterior) -> String {
    let (mass_unit, mass_label) = if p.mass_solar.median >= 1e9 {
        (1e9, "M (10⁹ M⊙)")
    } else {
        (1e6, "M (10⁶ M⊙)")
    };
    let labels = [mass_label, "Spin a*", "Tilt (°)"];
    let intervals = [
        Interval {
            low: p.mass_solar.low / mass_unit,
            median: p.mass_solar.median / mass_unit,
            high: p.mass_solar.high / mass_unit,
        },
        p.spin,
        p.inclination_deg,
    ];
    let values = |s: &Source| [s.mass_solar / mass_unit, s.spin, s.inclination_deg];
    let mut min = intervals.map(|band| band.low);
    let mut max = intervals.map(|band| band.high);
    for sample in &p.samples {
        for (i, value) in values(sample).into_iter().enumerate() {
            min[i] = min[i].min(value);
            max[i] = max[i].max(value);
        }
    }
    let ranges: [Range; 3] = std::array::from_fn(|i| Range::spanning(min[i], max[i]));
    let mut hist = [[0_u32; BINS]; 3];
    let mut pairs = [[[0_u32; BINS]; BINS]; 3];
    for sample in &p.samples {
        let v = values(sample);
        let bin: [usize; 3] = std::array::from_fn(|i| ranges[i].bin(v[i]));
        for (counts, index) in hist.iter_mut().zip(bin) {
            counts[index] += 1;
        }
        let [mass, spin, angle] = bin;
        pairs[0][spin][mass] += 1;
        pairs[1][angle][mass] += 1;
        pairs[2][angle][spin] += 1;
    }
    // At 19 units the mono figures need 11.4 units each. Keep a full
    // six-figure y gutter and stagger long endpoint pairs, never round away
    // the span of a narrow posterior to make the labels fit.
    let ticks = ranges.each_ref().map(|range| {
        (
            format!("{:.*}", range.precision, range.min),
            format!("{:.*}", range.precision, range.max),
        )
    });
    let stagger = ticks.iter().any(|(lo, hi)| lo.len() + hi.len() > 10);
    let size = if stagger { "492 484" } else { "492 460" };
    let high_y = if stagger { 447 } else { 423 };
    let mut out = svg(
        "corner",
        size,
        &format!(
            "Joint posterior of {} retained draws: mass, spin and disk inclination.",
            p.samples.len()
        ),
    );
    write!(
        out,
        r#"<desc>Diagonal histograms show the 16th to 84th percentiles as shaded bands and medians as white lines. Below the diagonal, brighter cells contain more draws. Each panel uses its own peak and a square root scale for joint counts.</desc>
        <g font-size="20" aria-hidden="true">
        <text x="222" y="24" fill="{INK}">{} retained draws</text>
        <rect x="222" y="40" width="23" height="17" fill="{COPPER}" fill-opacity=".38"/>
        <text x="254" y="56">16–84%</text><path d="M365 39v19" stroke="{INK}" stroke-width="2"/>
        <text x="379" y="56">Median</text><text x="222" y="89">Joint counts (√n)</text>"#,
        p.samples.len()
    )
    .unwrap();
    for (i, color) in DENSITY.iter().enumerate() {
        write!(
            out,
            r#"<rect x="{}" y="105" width="15" height="13" fill="{color}"/>"#,
            268 + 15 * i
        )
        .unwrap();
    }
    out.push_str(r#"<text x="222" y="119">Low</text><text x="482" y="119" text-anchor="end">Peak</text></g><g font-size="19">"#);
    let mut pair = 0;
    for (row, range) in ranges.iter().enumerate() {
        let y = 5 + row * 136;
        let x = 82 + row * 140;
        let (low, high) = &ticks[row];
        write!(out, r#"<g aria-hidden="true"><path stroke="{AXIS}" d="M{x} 397v6M{} 397v6"/>
            <text x="{}" y="423">{low}</text><text x="{}" y="{high_y}" text-anchor="end">{high}</text>
            <text x="{}" y="{}" text-anchor="middle" fill="{INK}">{}</text>"#,
            x + SIDE, x - 4, x + SIDE + 4, x + SIDE / 2, high_y + 28, labels[row]).unwrap();
        if row > 0 {
            write!(out, r#"<g text-anchor="end"><text x="74" y="{}">{high}</text><text x="74" y="{}">{low}</text>
                <text x="74" y="{}" fill="{INK}">{}</text></g>"#, y + 15, y + SIDE, y + SIDE / 2 + 6, if row == 1 { "a*" } else { "i (°)" }).unwrap();
        }
        out.push_str("</g>");
        for (col, label) in labels.iter().enumerate().take(row + 1) {
            let left = 82 + col * 140;
            write!(out, r##"<g transform="translate({left} {y})"><rect width="{SIDE}" height="{SIDE}" fill="#08090b" stroke="{GRID}"/>"##).unwrap();
            if col == row {
                marginal(&mut out, &hist[row], range, intervals[row], label);
            } else {
                joint(&mut out, &pairs[pair], label, labels[row]);
                pair += 1;
            }
            out.push_str("</g>");
        }
    }
    out.push_str("</g></svg>");
    out
}
