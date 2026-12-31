use crate::{experiments, output::Perf};
use horizon_physics::{
    flash, horizon, isco, lapse,
    ray::{trace, Trace},
    Camera,
};
use horizon_radio::{Settings, Target};
use serde::Serialize;
use std::f64::consts::{FRAC_PI_2, PI, TAU};
use std::fmt::Write;
use web_sys::UrlSearchParams;

const MARGIN: f64 = 0.05;
const MAX_RADIUS: f64 = 120.0;
const MIN_INCLINATION: f64 = 1.0_f64.to_radians();
const MAX_PITCH: f64 = 89.0_f64.to_radians();
const DEFAULT_OPACITY: f32 = 1.0;
const DEFAULT_THICKNESS: f32 = 0.065;
const MAX_QUERY_BYTES: usize = 8192;
const SPEEDS: [f64; 7] = [0.1, 0.25, 0.5, 1.0, 2.0, 5.0, 10.0];

#[derive(Clone, Debug, Serialize)]
pub struct State {
    pub cam: Camera,
    pub mass: f64,
    pub mode: String,
    pub time: f64,
    pub proper: f64,
    pub reference_radius: f64,
    pub playing: bool,
    pub speed: f64,
    pub exposure: f32,
    pub disk: u32,
    pub opacity: f32,
    pub thickness: f32,
    pub scientific: bool,
    pub quality: u32,
    pub experiment: usize,
    pub observer: String,
    pub free: bool,
    pub separation: f64,
    pub echo_view: u32,
    pub tilt: f64,
    pub rotation: f64,
    pub selected: Option<[f64; 2]>,
    pub trace: Option<Trace>,
    /// One-based stored point; an unpinned ray opens at its minimum radius.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) ray_sample: Option<usize>,
    pub perf: Perf,
    #[serde(skip)]
    pub radio: Settings,
    #[serde(skip)]
    pub clean: usize,
    #[serde(skip)]
    pub draws: usize,
    // A seek restores the launch event, not just the displayed clocks.
    pub(crate) launch: Option<Camera>,
    #[serde(skip)]
    pub(crate) time_error: f64,
    #[serde(skip)]
    pub(crate) auto_flash_fov: bool,
}

impl Default for State {
    fn default() -> Self {
        Self {
            cam: Camera::default(),
            mass: 4e6,
            mode: "flight".into(),
            time: 0.0,
            proper: 0.0,
            reference_radius: 12.0,
            playing: true,
            speed: 1.0,
            exposure: 1.0,
            disk: 3,
            opacity: DEFAULT_OPACITY,
            thickness: DEFAULT_THICKNESS,
            scientific: false,
            quality: 1,
            experiment: 1,
            observer: "zamo".into(),
            free: false,
            separation: 170.0,
            echo_view: 0,
            tilt: 36.0,
            rotation: 0.0,
            selected: None,
            trace: None,
            ray_sample: None,
            perf: Perf::default(),
            radio: Settings::default(),
            clean: 80,
            draws: 384,
            launch: None,
            time_error: 0.0,
            auto_flash_fov: false,
        }
    }
}

fn number(value: &str) -> Option<f64> {
    if value.len() > 64 {
        return None;
    }
    value.trim().parse::<f64>().ok().filter(|x| x.is_finite())
}

fn experiment_id(value: &str) -> Option<usize> {
    if value == "photon-ring" {
        return Some(14);
    }
    value
        .parse::<usize>()
        .ok()
        .filter(|id| (1..=15).contains(id))
}

fn wrap(angle: f64) -> f64 {
    if angle.abs() <= PI {
        angle
    } else {
        (angle + PI).rem_euclid(TAU) - PI
    }
}

// Boyer-Lindquist metric functions on the observer's cone of constant theta.
struct Frame {
    sigma: f64,
    delta: f64,
    area: f64,
    dragging: f64,
}

impl Frame {
    fn at(r: f64, a: f64, sin2: f64) -> Self {
        let b = r * r + a * a;
        let sigma = b - a * a * sin2;
        let delta = b - 2.0 * r;
        let area = b * b - delta * a * a * sin2;
        Self {
            sigma,
            delta,
            area,
            dragging: 2.0 * a * r / area,
        }
    }
}

// E = 1, L_z = Q = 0: rain from rest at infinity. In this congruence
// dτ/dt = α² and dφ/dt = ω, including inside the stationary limit.
fn fall_step(r: f64, a: f64, sin2: f64, dt: f64) -> [f64; 3] {
    let rate = |x: f64| {
        let f = Frame::at(x, a, sin2);
        let potential = 2.0 * x * (x * x + a * a);
        [
            -potential.sqrt() * f.delta / f.area,
            f.dragging,
            f.delta * f.sigma / f.area,
        ]
    };
    let k1 = rate(r);
    let k2 = rate(r + 0.5 * dt * k1[0]);
    let k3 = rate(r + 0.5 * dt * k2[0]);
    let k4 = rate(r + dt * k3[0]);
    std::array::from_fn(|i| dt * (k1[i] + 2.0 * (k2[i] + k3[i]) + k4[i]) / 6.0)
}

// A reversible optical zoom bounded by the same stops as the lens control.
fn zoom(fov: f64, gain: f64) -> f64 {
    let low = 1.0_f64.to_radians();
    let high = 170.0_f64.to_radians();
    let x = (fov - low) / (high - low);
    low + (high - low) * x * gain / (1.0 + x * (gain - 1.0))
}

impl State {
    pub(crate) fn flash(&self) -> flash::Flash {
        flash::solve_at(self.separation)
    }

    pub(crate) fn optics(&self, w: u32, h: u32) -> horizon_optics::Params {
        let mut p = horizon_optics::params(
            &self.cam,
            w,
            h,
            self.time,
            self.exposure,
            self.disk,
            self.scientific,
            self.quality,
        );
        p.lens.z = self.opacity;
        p.lens.w = self.thickness;
        p
    }

    pub fn from_url() -> Self {
        let Some(window) = web_sys::window() else {
            return Self::default();
        };
        let location = window.location();
        let Ok(query) = location.search() else {
            return Self::default();
        };
        // Ignore oversized queries as a whole, retaining the path's default mode.
        let search = if query.len() <= MAX_QUERY_BYTES {
            &query
        } else {
            ""
        };
        let Ok(params) = UrlSearchParams::new_with_str(search) else {
            return Self::default();
        };
        let mut s = Self::default();
        let experiment = params.get("experiment").as_deref().and_then(experiment_id);
        let mode = params.get("mode");
        if let Some(id) = experiment {
            s.experiment = id;
        }
        if location
            .pathname()
            .is_ok_and(|path| path.trim_end_matches('/') == "/lab")
        {
            s.set("mode", "lab");
        }
        if let Some(mode) = mode.as_deref() {
            s.set("mode", mode);
        } else if experiment.is_some() {
            s.set("mode", "experiments");
        }

        if s.is_radio() {
            // Apply the target first: it defines the allowed mass interval.
            for key in [
                "radio_target",
                "radio_mass",
                "radio_spin",
                "radio_angle",
                "radio_frequency",
                "radio_hours",
                "radio_stations",
                "radio_sigma",
                "radio_seed",
                "radio_clean",
                "radio_draws",
            ] {
                if let Some(value) = params.get(key) {
                    s.set(key, &value);
                }
            }
            return s;
        }

        // URL order must not affect presets, radius bounds, or the launch frame.
        // A link carries both the visible controls and the original motion keys.
        for key in [
            "metric",
            "spin",
            "observer",
            "free",
            "radius",
            "inclination",
            "azimuth",
            "yaw",
            "pitch",
            "roll",
            "fov",
            "mass",
            "reference_radius",
            "exposure",
            "disk",
            "opacity",
            "thickness",
            "scientific",
            "quality",
            "separation",
            "echo_view",
            "tilt",
            "rotation",
            "speed",
        ] {
            if let Some(value) = params.get(key) {
                s.set(key, &value);
            }
        }
        // Launch keys only have meaning on the corresponding trajectory.
        let fall = s.observer == "fall";
        let cinema = s.mode == "cinema";
        for (start, key, active) in [
            ("r0", "radius", fall),
            ("phi0", "azimuth", fall || s.angular_rate() != 0.0),
            ("yaw0", "yaw", cinema),
            ("fov0", "fov", cinema),
        ] {
            if active {
                if let Some(value) = params.get(start) {
                    s.set(key, &value);
                }
            }
        }
        // Seeking integrates the clock from the launch event. A separately
        // supplied proper time could describe a completely different observer.
        for key in ["time", "playing"] {
            if let Some(value) = params.get(key) {
                s.set(key, &value);
            }
        }
        let value = |key| params.get(key).as_deref().and_then(number);
        if let (Some(u), Some(v)) = (value("u"), value("v")) {
            if s.mode != "echoes" && u.abs() <= 32.0 && v.abs() <= 1.0 {
                s.selected = Some([u, v]);
                s.trace = Some(trace(&s.cam, u, v));
                s.ray_sample = params
                    .get("sample")
                    .filter(|v| v.bytes().all(|b| b.is_ascii_digit()))
                    .and_then(|v| v.parse().ok())
                    .filter(|&n| s.has_sample(n));
                s.playing = false;
            }
        }
        s
    }

    pub fn url(&self) -> String {
        let base = web_sys::window()
            .and_then(|w| {
                let location = w.location();
                let path = if location.pathname().ok()?.trim_end_matches('/') == "/lab" {
                    "/lab"
                } else {
                    "/"
                };
                Some(format!("{}{path}", location.origin().ok()?))
            })
            .unwrap_or_else(|| "https://horizon.cerberus.cl/".into());
        if self.is_radio() {
            let s = self.radio;
            return format!(
                "{base}?mode={}&radio_target={}&radio_mass={}&radio_spin={}&radio_angle={}\
                 &radio_frequency={}&radio_hours={}&radio_stations={}&radio_sigma={}\
                 &radio_seed={}&radio_clean={}&radio_draws={}",
                self.mode,
                if s.target == Target::M87 {
                    "m87"
                } else {
                    "sgra"
                },
                s.source.mass_solar,
                s.source.spin,
                s.source.inclination_deg,
                s.frequency_ghz,
                s.hours,
                s.stations,
                s.sigma,
                s.seed,
                self.clean,
                self.draws
            );
        }
        let c = self.cam;
        // All string controls are drawn from closed enums; no original query,
        // fragment, credentials or arbitrary parameter values are propagated.
        let mut url = format!(
            "{base}?mode={}&experiment={}&metric={}&spin={}&mass={}&observer={}&free={}\
             &radius={}&inclination={}&azimuth={}&yaw={}&pitch={}&roll={}&reference_radius={}\
             &exposure={}&disk={}&opacity={}&thickness={}&scientific={}&quality={}\
             &separation={}&echo_view={}&tilt={}&rotation={}&speed={}&time={}&playing={}",
            self.mode,
            self.experiment,
            if c.spin == 0.0 {
                "schwarzschild"
            } else {
                "kerr"
            },
            c.spin,
            self.mass,
            self.observer,
            u8::from(self.free),
            c.radius,
            c.inclination.to_degrees(),
            wrap(c.azimuth).to_degrees(),
            c.yaw.to_degrees(),
            c.pitch.to_degrees(),
            c.roll.to_degrees(),
            self.reference_radius,
            self.exposure,
            self.disk,
            self.opacity,
            self.thickness,
            u8::from(self.scientific),
            self.quality,
            self.separation,
            self.echo_view,
            self.tilt,
            self.rotation,
            self.speed,
            self.time,
            u8::from(self.playing),
        );
        // Fit the default flash view to the recipient's screen, but preserve
        // the exact lens behind a picked ray or a manually framed shot.
        if !self.auto_flash_fov || self.selected.is_some() {
            let _ = write!(url, "&fov={}", c.fov.to_degrees());
        }
        if let Some(start) = self.launch {
            if self.observer == "fall" {
                let _ = write!(url, "&r0={}", start.radius);
            }
            let phi0 = if self.observer == "fall" {
                start.azimuth
            } else {
                wrap(c.azimuth - self.angular_rate() * self.time)
            };
            if phi0 != c.azimuth {
                let _ = write!(url, "&phi0={}", phi0.to_degrees());
            }
            if self.mode == "cinema" {
                let _ = write!(
                    url,
                    "&yaw0={}&fov0={}",
                    start.yaw.to_degrees(),
                    start.fov.to_degrees()
                );
            }
        }
        if let Some([u, v]) = self.selected {
            let _ = write!(url, "&u={u}&v={v}");
            if let Some(n) = self.ray_sample.filter(|&n| self.has_sample(n)) {
                let _ = write!(url, "&sample={n}");
            }
        }
        url
    }

    fn has_sample(&self, n: usize) -> bool {
        self.trace
            .as_ref()
            .is_some_and(|ray| (1..=ray.points.len()).contains(&n))
    }

    /// Elapsed proper time of a comparison ZAMO on the equatorial plane, in t_g.
    pub fn reference(&self) -> f64 {
        self.time
            * lapse(&Camera {
                spin: self.cam.spin,
                radius: self.reference_radius,
                inclination: FRAC_PI_2,
                ..Camera::default()
            })
    }

    fn invalidate(&mut self) {
        self.selected = None;
        self.trace = None;
        self.ray_sample = None;
    }

    pub(crate) fn inspect(&mut self) {
        // Lab keeps the same worldline, but no longer applies Cinema's lens
        // animation. Rewinding must restore the lens that produced the pick.
        if self.mode == "cinema" {
            if let Some(start) = &mut self.launch {
                start.yaw = self.cam.yaw;
                start.fov = self.cam.fov;
            }
        }
        self.free = false;
        if self.mode != "experiments" {
            "lab".clone_into(&mut self.mode);
        }
    }

    fn reset_clocks(&mut self) {
        self.time = 0.0;
        self.time_error = 0.0;
        self.proper = 0.0;
        self.launch = None;
    }

    fn change_observer(&mut self, observer: &str) {
        if self.observer != observer {
            observer.clone_into(&mut self.observer);
            self.free &= observer == "zamo";
            self.invalidate();
            self.reset_clocks();
            self.sync_observer();
        }
    }

    fn sync_observer(&mut self) {
        let c = &mut self.cam;
        let a = c.spin;
        let floor = horizon(a) + MARGIN;
        self.reference_radius = self.reference_radius.clamp(floor, MAX_RADIUS);
        let orbit = self.observer == "orbit";
        c.radius = c
            .radius
            .clamp(if orbit { isco(a) } else { floor }, MAX_RADIUS);
        let r = c.radius;
        let sin = c.inclination.sin();
        let f = Frame::at(r, a, sin * sin);
        c.radial = if self.observer == "fall" {
            -(2.0 * r * (r * r + a * a) / f.area).sqrt()
        } else {
            0.0
        };
        // Keplerian Ω is geodesic on the equator; elsewhere the observer
        // maintains latitude under thrust. Convert Ω to physical ZAMO speed.
        c.velocity = if orbit {
            let omega = 1.0 / (r * r.sqrt() + a);
            (omega - f.dragging) * f.area * sin / (f.sigma * f.delta.sqrt())
        } else {
            0.0
        };
    }

    fn angular_rate(&self) -> f64 {
        let r = self.cam.radius;
        let a = self.cam.spin;
        if self.observer == "orbit" {
            1.0 / (r * r.sqrt() + a)
        } else if a == 0.0 {
            0.0
        } else {
            Frame::at(r, a, self.cam.inclination.sin().powi(2)).dragging
        }
    }

    fn reframe(&mut self) {
        self.invalidate();
        self.sync_observer();
        if self.time == 0.0 || self.observer == "fall" {
            // A new drop needs an unambiguous launch radius.
            self.reset_clocks();
            return;
        }
        // A drag through stationary configurations changes the experiment's
        // geometry, not the playhead. Recover the corresponding launch frame.
        let (pan, gain) = self.lens(self.time);
        self.proper = self.time * lapse(&self.cam);
        self.launch = Some(Camera {
            azimuth: wrap(self.cam.azimuth - self.angular_rate() * self.time),
            yaw: wrap(self.cam.yaw - pan),
            fov: zoom(self.cam.fov, gain.recip()),
            ..self.cam
        });
    }

    /// Translate the viewpoint, not the physical velocity of the observer.
    /// Distances are fractions of the current radius in the spherical chart.
    pub(crate) fn fly_local(&mut self, forward: f64, right: f64, up: f64) {
        if !self.free || (forward == 0.0 && right == 0.0 && up == 0.0) {
            return;
        }
        let c = &mut self.cam;
        let (sy, cy) = c.yaw.sin_cos();
        let (sp, cp) = c.pitch.sin_cos();
        let (sr, cr) = c.roll.sin_cos();
        // Same (outward, down, right) basis and roll convention as direction().
        let sight = [-cy * cp, -sp, sy * cp];
        let horizontal = [sy, 0.0, cy];
        let vertical = [cy * sp, -cp, -sy * sp];
        let screen_right: [f64; 3] = std::array::from_fn(|i| cr * horizontal[i] + sr * vertical[i]);
        let [dr, down, across] = std::array::from_fn(|i| {
            forward * sight[i]
                + right * screen_right[i]
                + up * (cr * vertical[i] - sr * horizontal[i])
        });

        // Take the old meridian as x-z. Recover the new position and express
        // both sight and screen-right in its basis, keeping the world attitude.
        let (st, ct) = c.inclination.sin_cos();
        let meridian = |[r, t, p]: [f64; 3]| [st * r + ct * t, p, ct * r - st * t];
        let [x, y, z] = meridian([1.0 + dr, down, across]);
        let rho = x.hypot(y);
        let delta = y.atan2(x);
        c.radius *= rho.hypot(z);
        c.azimuth = wrap(c.azimuth + delta);
        c.inclination = rho.atan2(z).clamp(MIN_INCLINATION, PI - MIN_INCLINATION);

        let (sd, cd) = delta.sin_cos();
        let (st, ct) = c.inclination.sin_cos();
        let transport = |axis| {
            let [x, y, z] = meridian(axis);
            let radial = cd * x + sd * y;
            [st * radial + ct * z, ct * radial - st * z, cd * y - sd * x]
        };
        let [r, t, p] = transport(sight);
        c.yaw = p.atan2(-r);
        c.pitch = (-t).atan2(r.hypot(p)).clamp(-MAX_PITCH, MAX_PITCH);
        let [r, t, p] = transport(screen_right);
        let (sy, cy) = c.yaw.sin_cos();
        let (sp, cp) = c.pitch.sin_cos();
        c.roll = (sp * (cy * r - sy * p) - cp * t).atan2(sy * r + cy * p);
        self.reframe();
    }

    fn preset(&mut self, id: usize) {
        self.invalidate();
        self.reset_clocks();
        self.free = false;
        self.mode = "experiments".into();
        self.experiment = id;
        experiments::preset(self, id);
        self.sync_observer();
    }

    /// A view is a new launch event, even when already in Flight. Keep the
    /// actual lens in the camera so links, ray picks and exports agree.
    pub(crate) fn scene(&mut self, name: &str) {
        let camera = |spin, radius, inclination: f64, fov: f64| Camera {
            spin,
            radius,
            inclination: inclination.to_radians(),
            fov: fov.to_radians(),
            ..Camera::default()
        };
        self.cam = match name {
            "classic" => Camera::default(),
            "pole" => camera(0.6, 32.0, 12.0, 61.0),
            "kerr" => camera(0.96, 18.0, 65.0, 56.0),
            "rim" => camera(0.0, 34.0, 87.0, 34.0),
            _ => return,
        };
        "flight".clone_into(&mut self.mode);
        "zamo".clone_into(&mut self.observer);
        self.invalidate();
        self.reset_clocks();
        self.auto_flash_fov = false;
        self.free = false;
        self.disk = 3;
        self.opacity = DEFAULT_OPACITY;
        self.thickness = DEFAULT_THICKNESS;
        self.scientific = false;
        self.exposure = 1.0;
        self.sync_observer();
    }

    fn change_mode(&mut self, mode: &str) {
        if self.mode == mode && mode != "experiments" {
            return;
        }
        // Do not carry a specialized vacuum/flash setup into a new flight.
        if matches!(self.mode.as_str(), "experiments" | "echoes")
            && matches!(
                mode,
                "flight" | "cinema" | "observatory" | "oracle" | "sky" | "benchmark"
            )
        {
            self.cam = Camera::default();
            self.observer = "zamo".into();
            self.disk = 3;
            self.speed = 1.0;
            self.scientific = false;
        }
        match mode {
            "experiments" => return self.preset(self.experiment),
            "echoes" => {
                self.cam = Camera {
                    radius: 6.0,
                    inclination: FRAC_PI_2,
                    fov: 140.0_f64.to_radians(),
                    ..Camera::default()
                };
                "zamo".clone_into(&mut self.observer);
                self.sync_observer();
                self.disk = 0;
                self.scientific = false;
                self.playing = false;
                self.speed = 2.0;
                self.echo_view = 0;
                self.rotation = 0.0;
            }
            "cinema" => {
                self.observer = "orbit".into();
                self.sync_observer();
                // Aim at the aberrated inward direction in the moving tetrad.
                self.cam.yaw = self.cam.velocity.asin();
                self.cam.pitch = 0.0;
                self.scientific = false;
                self.quality = 2;
                self.playing = true;
            }
            "sky" | "benchmark" => {
                self.observer = "zamo".into();
                self.sync_observer();
                self.playing = mode == "sky";
            }
            "observatory" | "oracle" => self.playing = false,
            "flight" | "lab" => self.playing = mode == "flight",
            _ => return,
        }
        self.invalidate();
        self.reset_clocks();
        self.free = false;
        self.auto_flash_fov = mode == "echoes";
        self.mode = mode.into();
        if self.mode == "echoes" {
            crate::echoes::fit(self);
        }
    }

    pub(crate) fn is_radio(&self) -> bool {
        matches!(self.mode.as_str(), "observatory" | "oracle")
    }

    fn set_radio(&mut self, key: &str, value: &str) {
        let s = &mut self.radio;
        if key == "radio_target" {
            let target = match value {
                "m87" => Target::M87,
                "sgra" => Target::Sgra,
                _ => return,
            };
            if s.target != target {
                s.target = target;
                s.source.mass_solar = target.mass_scale();
                s.source.inclination_deg = if target == Target::M87 { 17.0 } else { 57.0 };
            }
            return;
        }
        let Some(x) = number(value) else { return };
        match key {
            "radio_reset" => {
                *s = Settings::default();
                self.clean = 80;
                self.draws = 384;
            }
            "radio_mass" => {
                let nominal = s.target.mass_scale();
                s.source.mass_solar = x.clamp(0.7 * nominal, 1.3 * nominal);
            }
            "radio_spin" => s.source.spin = x.clamp(-0.9, 0.9),
            "radio_angle" => s.source.inclination_deg = x.clamp(15.0, 85.0),
            "radio_frequency" => s.frequency_ghz = x.clamp(86., 345.),
            "radio_hours" => s.hours = x.clamp(1., 12.),
            "radio_sigma" => s.sigma = x.clamp(0.001, 0.2),
            "radio_seed" => s.seed = x.round() as u32,
            "radio_stations" if (0.0..=255.0).contains(&x) => s.stations = x.round() as u16,
            "radio_station" if (0.0..8.0).contains(&x) => s.stations ^= 1 << (x as u32),
            "radio_clean" => self.clean = x.round().clamp(0., 500.) as usize,
            "radio_draws" => self.draws = x.round().clamp(128., 8192.) as usize,
            _ => {}
        }
    }

    pub fn set(&mut self, key: &str, value: &str) {
        if self.is_radio() && key != "mode" {
            return self.set_radio(key, value);
        }
        // Links, shortcuts and panel controls all pass through the same gate.
        if self.mode == "experiments" && !experiments::allows(self.experiment, key, value) {
            return;
        }
        match key {
            "mode" => return self.change_mode(value),
            "experiment" => {
                if let Some(id) = experiment_id(value) {
                    self.preset(id);
                }
                return;
            }
            "observer" => {
                if self.mode != "echoes" && matches!(value, "zamo" | "orbit" | "fall") {
                    self.change_observer(value);
                }
                return;
            }
            "metric" => {
                match value {
                    "kerr" if self.cam.spin == 0.0 => self.set("spin", "0.9"),
                    "schwarzschild" => self.set("spin", "0"),
                    _ => {}
                }
                return;
            }
            _ => {}
        }
        let Some(x) = number(value) else { return };
        if key == "aim" && self.mode == "experiments" {
            // Preset impact parameters describe both angles of the center
            // ray, even after the user has looked up or down.
            self.set("pitch", if self.experiment == 6 { "-6.5" } else { "0" });
            self.set("yaw", value);
            return;
        }
        self.set_number(key, x);
    }

    /// Continuous camera input is already numeric. Guided setups still use
    /// the same per-experiment restrictions as their panel and URL controls.
    pub(crate) fn adjust(&mut self, key: &str, value: f64) {
        if self.mode == "experiments" {
            self.set(key, &value.to_string());
        } else if value.is_finite() {
            self.set_number(key, value);
        }
    }

    fn set_number(&mut self, key: &str, x: f64) {
        // The map can move; the detector and its projection cannot. This gate
        // also covers continuous inputs (wheel, drag, keyboard) and deep links.
        if self.mode == "echoes"
            && matches!(
                key,
                "spin"
                    | "radius"
                    | "inclination"
                    | "azimuth"
                    | "yaw"
                    | "pitch"
                    | "roll"
                    | "fov"
                    | "disk"
            )
        {
            return;
        }
        match key {
            "free" if self.mode == "flight" => {
                self.free = x >= 0.5;
                if self.free {
                    self.change_observer("zamo");
                }
            }
            "separation" => {
                let separation = x.clamp(145.0, 179.9);
                if self.separation != separation {
                    self.separation = separation;
                    if self.mode == "echoes" {
                        self.playing = false;
                        self.reset_clocks();
                        crate::echoes::fit(self);
                    }
                }
            }
            "echo_view" => self.echo_view = x.round().clamp(0.0, 1.0) as u32,
            "tilt" => self.tilt = x.clamp(8.0, 90.0),
            "mass" => self.mass = x.clamp(1.0, 1e11),
            "reference_radius" => {
                self.reference_radius = x.clamp(horizon(self.cam.spin) + MARGIN, MAX_RADIUS)
            }
            "rotation" => self.rotation = x.clamp(-180.0, 180.0),
            "exposure" => self.exposure = x.clamp(0.05, 8.0) as f32,
            "disk" => self.disk = x.round().clamp(0.0, 3.0) as u32,
            "opacity" => self.opacity = x.clamp(0.0, 4.0) as f32,
            "thickness" => self.thickness = x.clamp(0.01, 0.18) as f32,
            "scientific" => self.scientific = x >= 0.5,
            "quality" => self.quality = x.round().clamp(0.0, 2.0) as u32,
            "speed" => {
                let speed = x.clamp(SPEEDS[0], SPEEDS[SPEEDS.len() - 1]);
                self.speed = SPEEDS
                    .into_iter()
                    .min_by(|a, b| (a - speed).abs().total_cmp(&(b - speed).abs()))
                    .unwrap_or(1.0);
            }
            "playing" => self.playing = x >= 0.5,
            "time" => {
                self.playing = false;
                self.seek(x.clamp(0.0, experiments::duration(self)));
            }
            "spin" | "radius" | "inclination" => {
                match key {
                    "spin" => self.cam.spin = x.clamp(-0.998, 0.998),
                    "radius" => {
                        self.cam.radius = match (self.mode.as_str(), self.experiment) {
                            ("experiments", 4) => x.max(3.0),
                            ("experiments", 12) => x.max(6.0),
                            _ => x,
                        };
                    }
                    _ => {
                        self.cam.inclination =
                            x.to_radians().clamp(MIN_INCLINATION, PI - MIN_INCLINATION)
                    }
                }
                self.reframe();
            }
            "azimuth" | "yaw" | "pitch" | "roll" | "fov" => {
                let old = self.cam;
                let (pan, gain) = self.lens(self.time);
                let start = self.launch.get_or_insert(old);
                match key {
                    "azimuth" => {
                        self.cam.azimuth = x.clamp(-180.0, 180.0).to_radians();
                        start.azimuth = wrap(start.azimuth + self.cam.azimuth - old.azimuth);
                    }
                    "yaw" => {
                        self.cam.yaw = x.clamp(-180.0, 180.0).to_radians();
                        start.yaw = wrap(self.cam.yaw - pan);
                    }
                    "pitch" => {
                        self.cam.pitch = x.to_radians().clamp(-MAX_PITCH, MAX_PITCH);
                        start.pitch = self.cam.pitch;
                    }
                    "roll" => {
                        self.cam.roll = x.clamp(-180.0, 180.0).to_radians();
                        start.roll = self.cam.roll;
                    }
                    _ => {
                        self.auto_flash_fov = false;
                        self.cam.fov = x.clamp(1.0, 170.0).to_radians();
                        start.fov = zoom(self.cam.fov, gain.recip());
                    }
                }
                self.invalidate();
            }
            _ => {}
        }
    }

    fn lens(&self, time: f64) -> (f64, f64) {
        if self.mode != "cinema" {
            return (0.0, 1.0);
        }
        let phase = TAU * time / experiments::duration(self);
        // Pan and optical zoom ride the physical worldline, not a fictitious
        // radial translation with no corresponding velocity or time dilation.
        (0.08 * phase.sin(), 0.8 + 0.2 * phase.cos())
    }

    fn fall(&mut self, target: f64) {
        let a = self.cam.spin;
        let floor = horizon(a) + MARGIN;
        let sin2 = self.cam.inclination.sin().powi(2);
        let mut remaining = target - self.time;
        while remaining > 0.0 {
            let r = self.cam.radius;
            let mut dt = remaining.min(1.0 / 16.0);
            let mut step = fall_step(r, a, sin2, dt);
            let stop = r + step[0] <= floor;
            if stop {
                // Localize the last exterior event instead of continuing the
                // clock at a clamped radius with a nonzero inward velocity.
                let mut lo = 0.0;
                let mut hi = dt;
                for _ in 0..40 {
                    let mid = (lo + hi) * 0.5;
                    if r + fall_step(r, a, sin2, mid)[0] > floor {
                        lo = mid;
                    } else {
                        hi = mid;
                    }
                }
                dt = lo;
                step = fall_step(r, a, sin2, dt);
            }
            self.cam.radius = if stop { floor } else { r + step[0] };
            self.cam.azimuth = wrap(self.cam.azimuth + step[1]);
            self.proper += step[2];
            remaining -= dt;
            if stop {
                self.playing = false;
                break;
            }
        }
        self.time = target - remaining;
        self.sync_observer();
    }

    fn advance(&mut self, target: f64) {
        let start = *self.launch.get_or_insert(self.cam);
        let old = self.cam;
        if self.observer == "fall" {
            self.fall(target);
        } else {
            self.cam.azimuth = wrap(start.azimuth + self.angular_rate() * target);
            self.proper = target * lapse(&self.cam);
            self.time = target;
        }
        if self.mode == "cinema" {
            let (pan, gain) = self.lens(self.time);
            self.cam.yaw = wrap(start.yaw + pan);
            self.cam.fov = zoom(start.fov, gain);
        }
        if old.radius != self.cam.radius
            || old.azimuth != self.cam.azimuth
            || old.yaw != self.cam.yaw
            || old.fov != self.cam.fov
        {
            self.invalidate();
        }
    }

    fn seek(&mut self, target: f64) {
        if let Some(start) = self.launch {
            if self.time != target
                && (self.observer != "zamo" || self.cam.spin != 0.0 || self.mode == "cinema")
            {
                self.invalidate();
            }
            self.cam = start;
        }
        self.time = 0.0;
        self.proper = 0.0;
        self.time_error = 0.0;
        self.advance(target);
    }

    pub fn tick(&mut self, seconds: f64) {
        let dt = seconds * self.speed;
        if !self.playing || !dt.is_finite() || dt <= 0.0 {
            return;
        }
        let duration = experiments::duration(self);
        if self.time >= duration
            || (self.observer == "fall" && self.cam.radius <= horizon(self.cam.spin) + MARGIN)
        {
            self.seek(0.0);
        }
        // Compensated time accumulation; neither high playback rates nor
        // missed frames discard elapsed time or quantize motion to frames.
        let increment = dt - self.time_error;
        let target = self.time + increment;
        self.time_error = (target - self.time) - increment;
        if target < duration {
            self.advance(target);
        } else if self.mode == "experiments" || self.mode == "cinema" {
            let phase = target.rem_euclid(duration);
            if self.mode == "cinema" && self.observer != "fall" {
                // The lens repeats, but the orbital phase must not jump at a cut.
                let angle = (target - phase) * self.angular_rate();
                let start = self.launch.get_or_insert(self.cam);
                start.azimuth = wrap(start.azimuth + angle);
            }
            self.seek(phase);
        } else {
            self.advance(duration);
            self.playing = false;
        }
    }
}
