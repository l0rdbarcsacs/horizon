//! Guided setups use the same cameras, clock, and ray solver as the flight deck.
use crate::state::State;
use horizon_physics::{
    direction, flash, horizon, isco, lapse, orbit_speed, photon_radius,
    ray::{trace, Fate, Trace},
    shadow_angle, tg, Camera,
};
use std::{
    cell::Cell,
    f64::consts::{FRAC_PI_2, PI, SQRT_2, TAU},
    fmt::{self, Write},
};

struct Guide {
    title: &'static str,
    task: &'static str,
    theory: &'static str,
}

const GUIDES: [Guide; 15] = [
    Guide {
        title: "One flash, two arrivals",
        task: "Press Play at A or jump to B. How long does the detector wait? Both clocks start at A here. In Echoes they start at emission.",
        theory: "One flash at 12 M reaches a static detector at 6 M. A sweeps 170° to the right and B sweeps 190° to the left. Both paths turn outside the photon sphere. The rings mark the images as each pulse fades. Travel times run from emission in coordinate time. The detector measures the gap as Δτ = √(2/3) Δt.",
    },
    Guide {
        title: "Time dilation",
        task: "Move the hovering clock inward. How many local seconds pass in one minute at infinity?",
        theory: "For a static Schwarzschild observer, dτ/dt = √(1 − 2M/r). An identical clock farther out accumulates more time between the same coordinate instants.",
    },
    Guide {
        title: "Light deflection",
        task: "Reduce the impact parameter b. How far does the measured bend depart from the weak-field estimate? Pick a ray to try another path.",
        theory: "For a scattering ray, add the two local acute endpoint angles to the angular sweep and subtract π. This measures bending between finite endpoints. The distant, weak-field estimate 4M/b fails near capture.",
    },
    Guide {
        title: "Photon sphere",
        task: "Change the observer radius. Does the shadow’s half-angle change? Does the photon orbit move?",
        theory: "Unstable circular null orbits set the shadow edge, not the horizon at 2 M. For an observer outside 3 M, sin α = 3√3 M √(1 − 2M/r) / r. The marks indicate the four cardinal points on that cone.",
    },
    Guide {
        title: "Capture or scatter",
        task: "Aim just inside and outside the critical curve. Which ray escapes? Pick a ray near the boundary to compare its angular sweep.",
        theory: "Outside the Schwarzschild photon sphere, an inward ray with b below 3√3 M cannot turn back. For larger b the radial potential has an outer turning point.",
    },
    Guide {
        title: "Spectral shift",
        task: "Compare the two limbs of the disk. Which shifts the 656.28 nm hydrogen line to shorter wavelengths? Pick a bright pixel to measure it.",
        theory: "The energy ratio g = νobs / νem includes gravity and relative motion. Wavelength scales as 1/g. At fixed emitted bolometric intensity the observed intensity scales as g⁴.",
    },
    Guide {
        title: "Frame dragging",
        task: "Reverse the spin. Which way must the observer rotate to keep zero angular momentum?",
        theory: "A zero-angular-momentum observer rotates at ω = −gₜφ / gφφ. This is a coordinate rate relative to distant stars, not a local velocity through the frame.",
    },
    Guide {
        title: "Prograde and retrograde ISCO",
        task: "Reverse the hole’s spin. The disk still rotates in the positive direction. Which spin brings its inner edge closer to the horizon?",
        theory: "The innermost stable circular orbit (ISCO) sets the disk edge. Co-rotation permits stable motion deeper in. The ideal binding efficiency 1 − E at that edge neglects photon capture and stresses there.",
    },
    Guide {
        title: "Radial free fall",
        task: "Press Play to follow the fall from 12 M. As the local speed rises, what happens to the clock rate dτ/dt?",
        theory: "A geodesic dropped from rest at infinity has dr/dτ = −√(2M/r). It crosses the horizon in finite proper time even though Schwarzschild coordinate time diverges there. The camera stops just outside the horizon.",
    },
    Guide {
        title: "Tidal forces",
        task: "Change the mass in solar masses at fixed r/M. Which hole stretches a two-meter freely falling instrument more?",
        theory: "The radial stretching acceleration across a length ℓ at radius R is 2GM<sub>BH</sub>ℓ/R³. Each transverse separation contracts at half that magnitude. At fixed R/r<sub>g</sub> the accelerations scale as the inverse square of the mass.",
    },
    Guide {
        title: "Higher-order images",
        task: "Compare Thin and Opaque. Which model reveals the second crossing? Pick near the rim to try another path.",
        theory: "At the preset aim the center ray crosses the disk twice. An opaque disk hides the second crossing, but the ray trace reports both. The emission gap is the difference between the two lookback times at one observation.",
    },
    Guide {
        title: "Periapsis precession",
        task: "Move a nearly circular test orbit toward 6 M. Which period grows relative to the other, radial or azimuthal?",
        theory: "For a small radial perturbation, Ωr = Ωφ √(1 − 6M/r). The orbit advances through more than 360° between successive periapses. The radial oscillation frequency vanishes at the ISCO.",
    },
    Guide {
        title: "Schwarzschild versus Kerr",
        task: "Switch the spin on and off. How do the equatorial photon orbits and the shape of the shadow change?",
        theory: "In Kerr, the horizon lies at r₊ = M + √(M² − a²). Prograde and retrograde circular light paths split into two radii. The coordinate horizon radius is not the apparent shadow size.",
    },
    Guide {
        title: "Critical subrings",
        task: "Increase n to aim closer to the critical curve. How much extra angular sweep does each step add?",
        theory: "Near the Schwarzschild critical curve the winding grows logarithmically. Each extra half turn reduces the asymptotic impact offset by e⁻π. The ray solution can distinguish offsets smaller than a screen pixel.",
    },
    Guide {
        title: "Aberration and source evolution",
        task: "Compare aberration in Hover and Orbit. Press Play. How far has the disk turned since emission at the first crossing? Pick a pixel to sample another ring.",
        theory: "The camera holds latitude under thrust. A transverse ray in the local stationary frame shifts toward the motion by arcsin(v/c). Disk material advances at Ω = 1/r³ᐟ². The phases track a marker starting at 0° on the sampled ring.",
    },
];

// flash::solve caches the complete turning-point and time-of-flight solution.
const FLASH_TAIL: f64 = 0.9;
const FLASH_RATE_SQUARED: f64 = 1.0 - 2.0 / 6.0;
const FLASH_FOV_DEG: f64 = 140.0;

// The analytic readouts assume the preset worldline, except for the
// independent variable being studied. Azimuth is an axial symmetry; yaw,
// pitch and zoom change the sight line without changing the observer.
pub(crate) fn allows(id: usize, key: &str, value: &str) -> bool {
    match key {
        "mode" | "experiment" | "mass" | "time" | "playing" | "speed" | "rotation" | "azimuth"
        | "yaw" | "pitch" | "fov" | "exposure" | "scientific" | "quality" | "reference_radius" => {
            true
        }
        "radius" => matches!(id, 2 | 4 | 12),
        "spin" | "metric" => matches!(id, 7 | 8 | 13),
        "disk" => id == 11 && matches!(value, "1" | "2"),
        "observer" => id == 15 && matches!(value, "zamo" | "orbit"),
        "aim" => matches!(id, 3 | 5 | 6 | 14),
        _ => false,
    }
}

fn stage_aspect() -> f64 {
    web_sys::window()
        .and_then(|window| window.document())
        .and_then(|doc| doc.get_element_by_id("stage"))
        .filter(|stage| stage.client_width() > 0 && stage.client_height() > 0)
        .map_or(1.0, |stage| {
            f64::from(stage.client_width()) / f64::from(stage.client_height())
        })
}

pub(crate) fn fit_flash(s: &mut State) {
    if s.mode == "echoes" {
        return crate::echoes::fit(s);
    }
    if !s.auto_flash_fov || s.selected.is_some() {
        return;
    }
    let flash = flash::solve();
    let half_width = flash.a.angle.max(flash.b.angle).tan() / 0.78;
    let fit = 2.0 * (half_width / stage_aspect()).atan();
    s.cam.fov = fit.clamp(FLASH_FOV_DEG.to_radians(), 170.0_f64.to_radians());
    if let Some(start) = &mut s.launch {
        start.fov = s.cam.fov;
    }
}

pub fn duration(s: &State) -> f64 {
    if s.mode == "echoes" {
        s.flash().b.travel + 1.5
    } else if s.mode == "experiments" && s.experiment == 1 {
        (flash::solve().delay + FLASH_TAIL) / FLASH_RATE_SQUARED.sqrt()
    } else {
        120.0
    }
}

fn critical_b() -> f64 {
    3.0 * 3.0_f64.sqrt()
}

fn aim(radius: f64, b: f64) -> f64 {
    (b * (1.0 - 2.0 / radius).sqrt() / radius)
        .clamp(-1.0, 1.0)
        .asin()
}

fn subring_b(n: i32) -> f64 {
    critical_b() * (1.0 + 0.02 * (-PI * f64::from(n)).exp())
}

pub fn preset(s: &mut State, id: usize) {
    s.experiment = id.clamp(1, GUIDES.len());
    s.auto_flash_fov = s.experiment == 1;
    s.time = 0.0;
    s.proper = 0.0;
    s.speed = 1.0;
    s.selected = None;
    s.trace = None;
    s.disk = 1;
    s.scientific = false;
    s.observer = "zamo".into();
    // Radius, polar angle (degrees), vertical field of view (degrees).
    let (radius, inclination, fov): (f64, f64, f64) = match s.experiment {
        1 => (6.0, 90.0, FLASH_FOV_DEG),
        2 => (6.0, 66.0, 118.0),
        3 => (30.0, 90.0, 45.0),
        4 => (8.0, 75.0, 112.0),
        5 => (18.0, 90.0, 55.0),
        6 => (24.0, 78.0, 58.0),
        7 => (5.0, 72.0, 125.0),
        8 => (18.0, 64.0, 62.0),
        9 => (12.0, 74.0, 94.0),
        10 => (8.0, 62.0, 112.0),
        11 => (30.0, 75.0, 40.0),
        12 => (12.0, 40.0, 86.0),
        13 => (20.0, 83.0, 48.0),
        14 => (24.0, 72.0, 9.0),
        15 => (16.0, 78.0, 62.0),
        _ => unreachable!(),
    };
    let mut cam = Camera {
        radius,
        inclination: inclination.to_radians(),
        fov: fov.to_radians(),
        ..Camera::default()
    };
    match s.experiment {
        1 => {
            s.playing = false;
            s.disk = 0;
        }
        3 => {
            cam.yaw = aim(radius, 8.0);
            s.disk = 0;
        }
        4 => s.disk = 0,
        5 => {
            cam.yaw = aim(radius, 0.99 * critical_b());
            s.disk = 0;
        }
        6 => {
            cam.pitch = -6.5_f64.to_radians();
            cam.yaw = -15.0_f64.to_radians();
        }
        7 => cam.spin = 0.9,
        8 | 13 => cam.spin = 0.95,
        9 => {
            s.playing = false;
            s.observer = "fall".into();
            cam.radial = -(2.0 / radius).sqrt();
        }
        11 => {
            // Cross the equator on both legs of a b ≈ 6.9 M scattering ray.
            cam.pitch = -7.5_f64.to_radians();
            cam.yaw = 10.5_f64.to_radians();
            s.disk = 2;
        }
        14 => {
            cam.yaw = aim(radius, subring_b(0));
            s.disk = 2;
        }
        15 => {
            s.observer = "orbit".into();
            cam.velocity = orbit_speed(0.0, radius) * cam.inclination.sin();
            cam.pitch = -19.0_f64.to_radians();
        }
        _ => {}
    }
    s.cam = cam;
    fit_flash(s);
}

fn button(
    out: &mut String,
    key: &str,
    value: impl fmt::Display,
    name: impl fmt::Display,
    attrs: impl fmt::Display,
) {
    write!(out, "<button type='button' class='button' data-action='set' data-key='{key}' data-value='{value}'{attrs}>{name}</button>").unwrap();
}

fn pressed(active: bool) -> &'static str {
    if active {
        " aria-pressed='true'"
    } else {
        " aria-pressed='false'"
    }
}

// W/S and the arrow keys can change these settings without rebuilding the panel.
// Keep the rendered targets so steering never needs to solve for an aim again.
const CAMERA_IDS: [&str; 3] = ["hz-choice-1", "hz-choice-2", "hz-choice-3"];

#[derive(Clone, Copy, Default)]
struct CameraChoices {
    targets: [Option<f64>; CAMERA_IDS.len()],
    active: Option<&'static str>,
}

impl CameraChoices {
    fn matches(s: &State, target: f64) -> bool {
        if matches!(s.experiment, 2 | 4 | 12) {
            return s.cam.radius == target;
        }
        // An aim sets both axes and measures the center, not a picked off-axis ray.
        // Allow only the round trip between radians and degrees in a scene link.
        let pitch = if s.experiment == 6 { -6.5 } else { 0.0 };
        s.selected.is_none_or(|p| p == [0.0; 2])
            && (s.cam.pitch.to_degrees() - pitch).abs() < 1e-12
            && (s.cam.yaw.to_degrees() - target).abs() < 1e-12
    }

    fn write(
        &mut self,
        s: &State,
        out: &mut String,
        i: usize,
        value: f64,
        name: impl fmt::Display,
    ) {
        let id = CAMERA_IDS[i];
        let key = if matches!(s.experiment, 2 | 4 | 12) {
            "radius"
        } else {
            "aim"
        };
        let active = Self::matches(s, value);
        self.targets[i] = Some(value);
        if active {
            self.active = Some(id);
        }
        button(
            out,
            key,
            value,
            name,
            format_args!(" id='{id}' aria-pressed='{active}'"),
        );
    }

    fn sync(mut self, s: &State, doc: &web_sys::Document) {
        let active = self
            .targets
            .iter()
            .position(|target| target.is_some_and(|value| Self::matches(s, value)))
            .map(|i| CAMERA_IDS[i]);
        if active == self.active {
            return;
        }
        for (id, value) in [(self.active, "false"), (active, "true")] {
            if let Some(el) = id.and_then(|id| doc.get_element_by_id(id)) {
                let _ = el.set_attribute("aria-pressed", value);
            }
        }
        self.active = active;
        CAMERA_CHOICES.set(self);
    }
}

fn controls(s: &State, out: &mut String) {
    let r = s.cam.radius;
    let mut camera = CameraChoices::default();
    out.push_str("<div class='group' role='group' aria-labelledby='hz-task'>");
    match s.experiment {
        1 => {
            button(
                out,
                "time",
                0,
                "Arrival A",
                " title='Jump to A, the start of both clocks'",
            );
            button(
                out,
                "time",
                flash::solve().delay / FLASH_RATE_SQUARED.sqrt(),
                "Arrival B",
                " title='Jump to B, the second arrival'",
            );
        }
        2 | 4 | 12 => {
            let radii = match s.experiment {
                2 => [4, 6, 12],
                4 => [6, 8, 12],
                _ => [8, 12, 24],
            };
            for (i, radius) in radii.into_iter().enumerate() {
                camera.write(s, out, i, f64::from(radius), format_args!("{radius} M"));
            }
        }
        3 => {
            for (i, b) in [5.5, 8.0, 12.0].into_iter().enumerate() {
                camera.write(s, out, i, aim(r, b).to_degrees(), format_args!("b = {b} M"));
            }
        }
        5 => {
            for (i, (factor, name)) in [(0.99, "Inside"), (1.01, "Outside")]
                .into_iter()
                .enumerate()
            {
                camera.write(s, out, i, aim(r, factor * critical_b()).to_degrees(), name);
            }
        }
        6 => {
            camera.write(s, out, 0, -15.0, "Left limb");
            camera.write(s, out, 1, 15.0, "Right limb");
        }
        7 | 8 => {
            let a = if s.experiment == 7 { 0.9 } else { 0.95 };
            for spin in [-a, 0.0, a] {
                button(
                    out,
                    "spin",
                    spin,
                    format_args!("{spin:+.2}"),
                    pressed(s.cam.spin == spin),
                );
            }
        }
        9 => button(out, "time", 0, "Rewind to launch", ""),
        10 => {
            for (mass, label) in [(10.0, "10"), (4e6, "4 million"), (6.5e9, "6.5 billion")] {
                button(out, "mass", mass, label, pressed(s.mass == mass));
            }
        }
        11 => {
            button(out, "disk", 1, "Opaque", pressed(s.disk == 1));
            button(out, "disk", 2, "Thin", pressed(s.disk == 2));
        }
        13 => {
            button(out, "spin", 0, "Schwarzschild", pressed(s.cam.spin == 0.0));
            button(out, "spin", 0.95, "Kerr", pressed(s.cam.spin == 0.95));
        }
        14 => {
            for (i, n) in (0..3).enumerate() {
                camera.write(
                    s,
                    out,
                    i,
                    aim(r, subring_b(n)).to_degrees(),
                    format_args!("n = {n}"),
                );
            }
        }
        15 => {
            button(
                out,
                "observer",
                "zamo",
                "Hover",
                pressed(s.observer == "zamo"),
            );
            button(
                out,
                "observer",
                "orbit",
                "Orbit",
                pressed(s.observer == "orbit"),
            );
        }
        _ => unreachable!(),
    }
    CAMERA_CHOICES.set(camera);
    out.push_str("</div>");
}

fn row(out: &mut String, label: &str, value: fmt::Arguments<'_>) {
    write!(
        out,
        "<div class='row'><span>{label}</span><output aria-live='off'>{value}</output></div>"
    )
    .unwrap();
}

fn angular_sweep(ray: &Trace) -> f64 {
    // The Schwarzschild orbit is planar, but its plane need not be the equator.
    // Sum great-circle increments rather than using the azimuth at a pole.
    ray.points
        .windows(2)
        .map(|pair| {
            let (a, b) = (&pair[0], &pair[1]);
            let h = ((b.theta - a.theta) * 0.5).sin().powi(2)
                + a.theta.sin() * b.theta.sin() * ((b.phi - a.phi) * 0.5).sin().powi(2);
            2.0 * h.clamp(0.0, 1.0).sqrt().asin()
        })
        .sum()
}

fn probe(s: &State, out: &mut String) {
    let center;
    let ray = if let Some(ray) = s.trace.as_ref() {
        ray
    } else {
        center = trace(&s.cam, 0.0, 0.0);
        &center
    };
    let fate = match ray.fate {
        Fate::Captured => "Captured",
        Fate::Escaped => "Escaped",
        Fate::Unresolved => "Unresolved",
    };
    row(
        out,
        if s.trace.is_some() {
            "Picked ray"
        } else {
            "Center ray"
        },
        format_args!("{fate}"),
    );
    let b = (ray.lz * ray.lz + ray.carter).max(0.0).sqrt() / ray.energy.abs();
    match s.experiment {
        3 | 5 | 14 => {
            row(out, "Impact b", format_args!("{b:.7} M"));
            if s.experiment == 3 {
                let [u, v] = s.selected.unwrap_or([0.0, 0.0]);
                if let Some(end) = ray
                    .points
                    .last()
                    .filter(|_| ray.fate == Fate::Escaped && direction(&s.cam, u, v)[0] < 0.0)
                {
                    let bend = angular_sweep(ray) + aim(s.cam.radius, b) + aim(end.r, b) - PI;
                    row(
                        out,
                        "Finite bend",
                        format_args!("{:.3}°", bend.to_degrees()),
                    );
                    row(
                        out,
                        "Weak field",
                        format_args!("{:.3}°", (4.0 / b).to_degrees()),
                    );
                } else {
                    out.push_str("<p class='hint'>Pick an inward ray that escapes to measure deflection.</p>");
                }
            } else {
                row(out, "Critical b", format_args!("{:.7} M", critical_b()));
                row(
                    out,
                    "b / bcrit − 1",
                    format_args!("{:+.4e}", b / critical_b() - 1.0),
                );
                row(
                    out,
                    "Angular sweep",
                    format_args!("{:.3} turns", angular_sweep(ray) / TAU),
                );
                if s.experiment == 14 {
                    row(out, "Offset ratio", format_args!("{:.6}", (-PI).exp()));
                }
            }
        }
        6 | 11 | 15 => {
            if s.experiment == 15 {
                EMITTER.set(
                    ray.hits
                        .first()
                        .map(|h| (h.r.powf(1.5) + s.cam.spin, h.delay)),
                );
            }
            let Some(hit) = ray.hits.first() else {
                out.push_str("<p class='hint'>No disk crossing. Pick the luminous disk or restore the setup.</p>");
                return;
            };
            row(out, "First crossing", format_args!("{:.3} M", hit.r));
            if s.experiment == 6 {
                row(out, "Frequency ratio g", format_args!("{:.5}", hit.g));
                row(out, "Hα observed", format_args!("{:.2} nm", 656.28 / hit.g));
                row(
                    out,
                    "Intensity ratio",
                    format_args!("{:.4}×", hit.g.powi(4)),
                );
            } else if s.experiment == 15 {
                row(out, "Lookback", format_args!("{:.3} t_g", hit.delay));
                row(
                    out,
                    "Source period",
                    format_args!("{:.2} t_g", TAU * (hit.r.powf(1.5) + s.cam.spin)),
                );
            } else {
                row(
                    out,
                    "Disk model",
                    format_args!("{}", if s.disk == 2 { "Thin" } else { "Opaque" }),
                );
                row(out, "Lookback 1", format_args!("{:.3} t_g", hit.delay));
                if let Some(second) = ray.hits.get(1) {
                    row(out, "Second crossing", format_args!("{:.3} M", second.r));
                    row(out, "Lookback 2", format_args!("{:.3} t_g", second.delay));
                    row(
                        out,
                        "Emission gap",
                        format_args!("{:.3} t_g", second.delay - hit.delay),
                    );
                } else {
                    out.push_str("<p class='hint'>Only one disk crossing on this ray.</p>");
                }
            }
        }
        _ => unreachable!(),
    }
}

fn dragging(cam: &Camera) -> f64 {
    let (r, a) = (cam.radius, cam.spin);
    let delta = r * r - 2.0 * r + a * a;
    2.0 * a * r / ((r * r + a * a).powi(2) - a * a * delta * cam.inclination.sin().powi(2))
}

fn flash_position(tau: f64) -> f64 {
    9.0 + 238.0 * (tau / (flash::solve().delay + FLASH_TAIL)).clamp(0.0, 1.0)
}

fn flash_report(s: &State, out: &mut String) {
    let flash = flash::solve();
    let b = flash_position(flash.delay);
    let now = flash_position(s.proper);
    write!(out, "<svg class='plot' viewBox='0 0 256 60' role='img' aria-label='Proper time from arrival A to B. The vertical cursor tracks detector time.'>
        <path d='M9 45H247' stroke='currentColor' opacity='.4'/>
        <path d='M9 45V22M{b} 45V22' stroke='var(--accent, #ffbd75)' stroke-width='2'/>
        <g fill='currentColor' font-size='12' text-anchor='middle'><text x='9' y='15'>A</text><text x='{b}' y='15'>B</text></g>
        <path id='hz-cursor' transform='translate({now} 0)' d='M0 18V49m-4 5 4-5 4 5' fill='none' stroke='currentColor'/></svg>").unwrap();
    row(
        out,
        "Coordinate lag Δt",
        format_args!("{:.7} t_g", flash.b.travel - flash.a.travel),
    );
    row(out, "Proper lag Δτ", format_args!("{:.7} t_g", flash.delay));
    let lag = flash.delay * tg(s.mass);
    if lag < 0.001 {
        row(out, "Detector lag", format_args!("{lag:.6e} s"));
    } else {
        row(out, "Detector lag", format_args!("{lag:.5} s"));
    }
    row(out, "Frequency ratio g", format_args!("{:.6}", flash.g));
    for (label, arrival) in [("A · right", flash.a), ("B · left", flash.b)] {
        row(
            out,
            label,
            format_args!("{:.3}°", arrival.angle.to_degrees()),
        );
        row(out, "Impact b", format_args!("{:.5} M", arrival.impact));
        row(
            out,
            "Closest approach",
            format_args!("{:.5} M", arrival.periapsis),
        );
        row(
            out,
            "Travel time",
            format_args!("{:.5} t_g", arrival.travel),
        );
    }
}

fn measurements(s: &State) -> String {
    let mut out = String::new();
    let c = &s.cam;
    let (r, a) = (c.radius, c.spin);
    macro_rules! show {
        ($label:expr, $($value:tt)*) => {row(&mut out, $label, format_args!($($value)*))};
    }
    match s.experiment {
        1 => flash_report(s, &mut out),
        2 => {
            let rate = lapse(c);
            show!("Clock rate dτ/dt", "{rate:.6}");
            show!("Local minute sample", "{:.3} s", 60.0 * rate);
            show!("Redshift to infinity", "{:.5}", 1.0 / rate - 1.0);
        }
        3 | 5 | 6 | 11 | 14 => probe(s, &mut out),
        4 => {
            show!("Shadow half-angle", "{:.3}°", shadow_angle(r).to_degrees());
            show!("Photon orbit", "{:.2} M", photon_radius(0.0));
            show!("Orbit period at ∞", "{:.4} t_g", TAU * critical_b());
        }
        7 => {
            let w = dragging(c);
            show!("Spin a/M", "{a:+.2}");
            show!("Frame rate ω", "{w:+.6} rad/t_g");
            show!("Rotation per 10 t_g", "{:+.3}°", (10.0 * w).to_degrees());
        }
        8 => {
            let edge = isco(a);
            show!("Disk ISCO", "{edge:.4} M");
            show!("Prograde", "{:.4} M", isco(a.abs()));
            show!("Retrograde", "{:.4} M", isco(-a.abs()));
            show!(
                "Binding efficiency",
                "{:.2}%",
                100.0 * (1.0 - (1.0 - 2.0 / (3.0 * edge)).sqrt())
            );
        }
        9 => show!("Horizon", "{:.2} M", horizon(a)),
        10 => {
            let transverse = -2.0 / (r.powi(3) * tg(s.mass).powi(2));
            show!("Mass", "{:.3e} M⊙", s.mass);
            show!("Radial", "{:+.3e} m/s²", -2.0 * transverse);
            show!("Transverse", "{transverse:+.3e} m/s²");
        }
        12 => {
            let period = TAU * r.powf(1.5);
            show!("Azimuthal period", "{period:.2} t_g");
            if r > 6.0 {
                let ratio = (1.0 - 6.0 / r).sqrt().recip();
                show!("Radial period", "{:.2} t_g", period * ratio);
                show!("Advance per cycle", "{:.3}°", 360.0 * (ratio - 1.0));
                show!("Weak-field 6πM/r", "{:.3}°", 1080.0 / r);
            } else {
                out.push_str(
                    "<p class='hint'>There is no stable radial oscillation at or below 6 M.</p>",
                );
            }
        }
        13 => {
            show!("Horizon radius", "{:.4} M", horizon(a));
            show!("Horizon area", "{:.3} M²", 8.0 * PI * horizon(a));
            show!("Prograde light orbit", "{:.4} M", photon_radius(a.abs()));
            show!("Retrograde light orbit", "{:.4} M", photon_radius(-a.abs()));
        }
        15 => {
            let beta = c.velocity;
            show!("Local velocity", "{beta:+.4} c");
            show!("Aberration", "{:+.3}°", beta.asin().to_degrees());
            show!(
                "Lorentz factor",
                "{:.5}",
                (1.0 - beta * beta).sqrt().recip()
            );
            probe(s, &mut out);
        }
        _ => unreachable!(),
    }
    out
}

fn live_values(s: &State, mut add: impl FnMut(&str, &str, fmt::Arguments<'_>)) {
    match s.experiment {
        1 => {
            add("hz-tau", "Detector τ", format_args!("{:.4} t_g", s.proper));
            let status = if s.proper < 0.45 {
                "A received"
            } else if s.proper + 1e-7 < flash::solve().delay {
                "Waiting for B"
            } else {
                "B received"
            };
            add("hz-status", "Signal", format_args!("{status}"));
        }
        2 => add(
            "hz-elapsed",
            "Proper elapsed",
            format_args!("{:.3} t_g", s.proper),
        ),
        9 => {
            let r = s.cam.radius;
            let left = 2.0 / (3.0 * SQRT_2) * (r.powf(1.5) - 2.0_f64.powf(1.5));
            add("hz-r", "Radius", format_args!("{r:.4} M"));
            add(
                "hz-v",
                "Radial velocity",
                format_args!("{:.4} c", s.cam.radial),
            );
            add(
                "hz-rate",
                "Clock rate dτ/dt",
                format_args!("{:.5}", lapse(&s.cam)),
            );
            add("hz-left", "Proper time left", format_args!("{left:.4} t_g"));
        }
        15 => {
            add(
                "hz-observer-longitude",
                "Observer longitude",
                format_args!("{:.2}°", s.cam.azimuth.to_degrees().rem_euclid(360.0)),
            );
            if let Some((inverse_rate, delay)) = EMITTER.get() {
                let phase = |time: f64| (time / inverse_rate).to_degrees().rem_euclid(360.0);
                add(
                    "hz-source",
                    "Source phase now",
                    format_args!("{:.2}°", phase(s.time)),
                );
                add(
                    "hz-emission",
                    "At emission",
                    format_args!("{:.2}°", phase(s.time - delay)),
                );
            } else {
                add("hz-source", "Source phase now", format_args!("—"));
                add("hz-emission", "At emission", format_args!("—"));
            }
        }
        _ => {}
    }
}

// The metric and disk are axisymmetric. Time and absolute azimuth never change
// a center-ray measurement; only recompute on a new view or a new selection.
#[derive(PartialEq, Clone, Copy)]
struct View {
    geometry: [f64; 10],
    selection: Option<[f64; 2]>,
}

fn view(s: &State) -> View {
    let c = &s.cam;
    View {
        geometry: [
            s.experiment as f64,
            s.mass,
            c.radius,
            c.spin,
            c.inclination,
            c.yaw,
            c.pitch,
            c.fov,
            c.velocity,
            c.radial,
        ],
        selection: s.selected,
    }
}

thread_local! {
    static DISPLAYED: Cell<Option<View>> = const { Cell::new(None) };
    static CAMERA_CHOICES: Cell<CameraChoices> = Cell::new(CameraChoices::default());
    // Inverse angular frequency and flight time from HZ-015's sampled disk hit.
    static EMITTER: Cell<Option<(f64, f64)>> = const { Cell::new(None) };
}

fn navigation(out: &mut String, id: usize) {
    let total = GUIDES.len();
    out.push_str("<div class='guide-nav' role='group' aria-label='Experiment navigation'>");
    for (step, label, target) in [("prev", "Previous", id - 1), ("next", "Next", id + 1)] {
        if step == "next" {
            write!(out, "<span id='hz-position'>{id} / {total}</span>").unwrap();
        }
        let attrs = format_args!(
            " data-step='{step}' aria-label='{label} experiment' aria-describedby='hz-position'"
        );
        if (1..=total).contains(&target) {
            button(out, "experiment", target, label, attrs);
        } else {
            button(
                out,
                "experiment",
                "",
                label,
                format_args!("{attrs} disabled"),
            );
        }
    }
    out.push_str("</div>");
}

pub fn html(s: &State) -> String {
    let id = s.experiment;
    let guide = &GUIDES[id - 1];
    let mut out = format!(
        "<section class='section'><h2><label for='hz-guide'>Guided experiments</label></h2>\
        <select id='hz-guide' data-key='experiment' title='HZ-{id:03} · {}'>",
        guide.title
    );
    for (i, entry) in GUIDES.iter().enumerate() {
        let id = i + 1;
        let selected = if s.experiment == id { " selected" } else { "" };
        write!(
            out,
            "<option value='{id}'{selected}>HZ-{id:03} · {}</option>",
            entry.title
        )
        .unwrap();
    }
    out.push_str("</select>");
    navigation(&mut out, id);
    write!(
        out,
        "<p class='hint' id='hz-task'><strong>Task:</strong> {}</p>",
        guide.task
    )
    .unwrap();
    controls(s, &mut out);
    out.push_str("</section><section class='section'><h2>Measurements</h2>");
    let results = measurements(s);
    live_values(s, |id, label, value| {
        write!(out, "<div class='row'><span>{label}</span><output aria-live='off' id='{id}'>{value}</output></div>").unwrap();
    });
    write!(out, "<div id='hz-results'>{results}</div></section><section class='section'><h2>Physics</h2>\
        <p class='hint'>{}</p><p class='hint'>Lengths use the gravitational radius, 1 M = r<sub>g</sub> = GM<sub>BH</sub>/c². \
        The time unit is t<sub>g</sub> = r<sub>g</sub>/c = {:.6e} s.</p><div class='group'>", guide.theory, tg(s.mass)).unwrap();
    button(&mut out, "experiment", id, "Restore setup", format_args!(
        " aria-label='Restore setup for HZ-{id:03}' title='Reset the camera and clocks and clear the picked ray for HZ-{id:03}'"
    ));
    out.push_str("</div></section>");
    DISPLAYED.set(Some(view(s)));
    out
}

pub fn update(s: &State) {
    if s.mode != "experiments" {
        return;
    }
    let changed = s.experiment != 9 && DISPLAYED.get() != Some(view(s));
    if !changed && !matches!(s.experiment, 1 | 2 | 9 | 15) {
        return;
    }
    let Some(doc) = web_sys::window().and_then(|window| window.document()) else {
        return;
    };
    if changed {
        if let Some(results) = doc.get_element_by_id("hz-results") {
            CAMERA_CHOICES.get().sync(s, &doc);
            results.set_inner_html(&measurements(s));
            DISPLAYED.set(Some(view(s)));
        }
    }
    live_values(s, |id, _, value| {
        if let Some(element) = doc.get_element_by_id(id) {
            element.set_text_content(Some(&value.to_string()));
        }
    });
    if s.experiment == 1 {
        if let Some(cursor) = doc.get_element_by_id("hz-cursor") {
            let _ = cursor.set_attribute(
                "transform",
                &format!("translate({} 0)", flash_position(s.proper)),
            );
        }
    }
}

// Inverse of the pinhole basis in horizon_physics::direction. Polar distance is
// measured from the inward axis; bearing runs from screen right toward screen up.
fn project(c: &Camera, aspect: f64, angle: f64, bearing: f64) -> Option<(f64, f64)> {
    let (sin, inward) = angle.sin_cos();
    let right = sin * bearing.cos();
    let up = sin * bearing.sin();
    let (sy, cy) = c.yaw.sin_cos();
    let (sp, cp) = c.pitch.sin_cos();
    let ahead = inward * cy + right * sy;
    let depth = ahead * cp + up * sp;
    if depth <= 0.0 {
        return None;
    }
    let scale = depth * (0.5 * c.fov).tan();
    let (sr, cr) = c.roll.sin_cos();
    let u = right * cy - inward * sy;
    let v = up * cp - ahead * sp;
    let x = (u * cr + v * sr) / (scale * aspect);
    let y = (v * cr - u * sr) / scale;
    (x.abs() <= 1.0 && y.abs() <= 1.0).then_some((50.0 * (1.0 + x), 50.0 * (1.0 - y)))
}

fn pulse(out: &mut String, x: f64, y: f64, label: &str, age: f64) {
    // Display persistence of the detector, not a second emission profile.
    let signal = if age >= -1e-7 {
        (-5.0 * age.max(0.0)).exp()
    } else {
        0.0
    };
    let color = if age >= -1e-7 { "#ffbe78" } else { "#d9d9d6" };
    write!(out, "<g fill='{color}'>
        <circle cx='{x}%' cy='{y}%' r='12' fill='none' stroke='{color}' stroke-width='1.25'/>
        <circle cx='{x}%' cy='{y}%' r='24' opacity='{:.3}'/>
        <circle cx='{x}%' cy='{y}%' r='13' opacity='{signal:.3}'/>
        <circle cx='{x}%' cy='{y}%' r='{:.2}' fill='#fff8dc' opacity='{signal:.3}'/>
        <text x='{x}%' y='{y}%' dy='-30' text-anchor='middle' font-size='14' font-weight='600' stroke='#050505' stroke-width='3' paint-order='stroke'>{label}</text></g>", 0.32 * signal, 3.0 + 5.0 * signal).unwrap();
}

pub fn overlay(s: &State, aspect: f64) -> String {
    if s.mode != "experiments" || aspect <= 0.0 {
        return String::new();
    }
    let c = &s.cam;
    let mut out = String::new();
    match s.experiment {
        1 => {
            let mut visible = 0;
            if (c.radius - 6.0).abs() < 1e-8
                && c.spin == 0.0
                && c.velocity == 0.0
                && c.radial == 0.0
            {
                let flash = flash::solve();
                for (label, angle, bearing, arrival) in [
                    ("A", flash.a.angle, 0.0, 0.0),
                    ("B", flash.b.angle, PI, flash.delay),
                ] {
                    if let Some((x, y)) = project(c, aspect, angle, bearing) {
                        pulse(&mut out, x, y, label, s.proper - arrival);
                        visible += 1;
                    }
                }
            }
            if visible != 2 {
                out.push_str("<text x='50%' y='22%' text-anchor='middle' font-size='13' fill='#fff8dc' stroke='#050505' stroke-width='3' paint-order='stroke'>Restore setup to frame both arrivals</text>");
            }
        }
        4 => {
            for i in 0..4 {
                if let Some((x, y)) =
                    project(c, aspect, shadow_angle(c.radius), f64::from(i) * FRAC_PI_2)
                {
                    write!(out, "<circle cx='{x}%' cy='{y}%' r='4' stroke='#ffc27e' fill='none' stroke-width='1.5'/>").unwrap();
                }
            }
        }
        3 | 5 | 6 | 11 | 14 | 15 if s.selected.is_none() => {
            out.push_str("<circle cx='50%' cy='50%' r='7' fill='none' stroke='#090807' stroke-width='3'/><circle cx='50%' cy='50%' r='7' fill='none' stroke='#ffe0a9' stroke-width='1.25'/>");
        }
        _ => return out,
    }
    format!("<svg aria-hidden='true' width='100%' height='100%' style='position:absolute;inset:0;pointer-events:none'>{out}</svg>")
}
