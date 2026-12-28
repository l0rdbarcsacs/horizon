//! Independent f64 photon inspector. Momenta refer to the future photon
//! (unit energy at the camera); affine distance and Mino time grow into the
//! past. Boyer–Lindquist coordinates are used only outside the outer horizon.

mod integrator;

use self::integrator::{State, Step};
use crate::{direction, horizon, isco, Camera};
use serde::Serialize;
use std::f64::consts::{FRAC_PI_2, PI, TAU};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum Fate {
    Escaped,
    Captured,
    Unresolved,
}

#[derive(Clone, Debug, Serialize)]
pub struct Trace {
    pub fate: Fate,
    pub energy: f64,
    pub lz: f64,
    pub carter: f64,
    /// Maximum |H| divided by squared local ZAMO energy.
    pub residual: f64,
    /// Largest scaled local truncation estimate (not a global error bound).
    pub error: f64,
    pub steps: usize,
    /// Absolute net winding about the spin axis, in revolutions.
    pub turns: f64,
    pub points: Vec<Sample>,
    pub hits: Vec<Hit>,
}

#[derive(Clone, Copy, Debug, Serialize)]
pub struct Sample {
    pub affine: f64,
    pub t: f64,
    pub r: f64,
    pub theta: f64,
    pub phi: f64,
    pub pr: f64,
    pub ptheta: f64,
}

#[derive(Clone, Copy, Debug, Serialize)]
pub struct Hit {
    pub r: f64,
    pub phi: f64,
    pub g: f64,
    pub delay: f64,
}

struct Orbit {
    a: f64,
    e: f64,
    l: f64,
    q: f64,
    k: f64,
    xh: f64,
}

impl Orbit {
    fn launch(cam: &Camera, u: f64, v: f64) -> (Self, State) {
        let a = cam.spin;
        let x = cam.radius.recip();
        let xh = horizon(a).recip();
        let (sin, mut cos) = cam.inclination.sin_cos();
        if cam.inclination == FRAC_PI_2 {
            cos = 0.0;
        }
        // D, S, G are Delta/r², Sigma/r², and A/r⁴ respectively.
        let d = (xh - x) / xh * (1.0 - a * a * xh * x);
        let ax2 = (a * x).powi(2);
        let s = 1.0 + ax2 * cos * cos;
        let g = (1.0 + ax2).powi(2) - ax2 * d * sin * sin;
        let alpha = (s * d / g).sqrt();
        let omega = 2.0 * a * x.powi(3) / g;

        // Boost (1,-n) from the observer to the locally nonrotating frame.
        // gamma²/(gamma+1) avoids division by beta² at zero velocity.
        let [nr, nt, np] = direction(cam, u, v);
        let gamma = (1.0 - cam.velocity.powi(2) - cam.radial.powi(2))
            .sqrt()
            .recip();
        let dot = -cam.radial * nr - cam.velocity * np;
        let boost = gamma * (1.0 + gamma * dot / (gamma + 1.0));
        let kr = -nr + boost * cam.radial;
        let kp = -np + boost * cam.velocity;
        let l_over_sin = kp * (g / s).sqrt() / x;
        let l = sin * l_over_sin;
        let e = alpha * gamma * (1.0 + dot) + omega * l;
        let pt = -nt * s.sqrt() / x;
        let q = pt * pt + cos * cos * (l_over_sin.powi(2) - (a * e).powi(2));
        let k = pt * pt + (l_over_sin - a * e * sin).powi(2);
        let orbit = Self { a, e, l, q, k, xh };
        let state = State {
            x,
            dx: kr * (s * d).sqrt(),
            n: [sin, 0.0, cos],
            dn: [-cos * pt, -l_over_sin, sin * pt],
            t: 0.0,
            drag: 0.0,
            distance: 0.0,
        };
        (orbit, state)
    }

    fn delta(&self, x: f64) -> f64 {
        (self.xh - x) / self.xh * (1.0 - self.a * self.a * self.xh * x)
    }

    // For P_h>0 choose a horizon guard small enough that P² - Delta K
    // stays positive all the way to r+. Merely entering a coordinate shell
    // does not establish capture (particularly close to extremality).
    fn capture_boundary(&self, radius: f64) -> f64 {
        let rh = self.xh.recip();
        let p = 2.0 * rh * self.e - self.a * self.l;
        if p <= 0.0 {
            return self.xh;
        }
        let gap = (0.25 * (radius - rh))
            .min(1.0e-6)
            .min(0.05 * p * p / (self.k + 2.0 * rh * self.e.abs() * p));
        (rh + gap).recip()
    }

    // Locate a minimum of x^4 R at which the sign of the barrier is lost
    // to rounding. Do not let the unstable mode decide the fate of an
    // exactly critical ray. Ignore a separatrix behind the initial ray.
    fn separatrix(&self, y: &State) -> Option<f64> {
        let b = self.q + self.l.powi(2) - (self.a * self.e).powi(2);
        let disc = 9.0 * self.k.powi(2) - 8.0 * self.a.powi(2) * self.q * b;
        if b <= 0.0 || disc <= 0.0 {
            return None;
        }
        let x = 2.0 * b / (3.0 * self.k + disc.sqrt());
        if x > self.xh || ((x - y.x) * y.dx < 0.0 && (x - y.x).abs() > 1.0e-14) {
            return None;
        }
        let p = self.e + self.a * (self.a * self.e - self.l) * x * x;
        let barrier = self.delta(x) * self.k * x * x;
        // Include conditioning of P and Delta rather than scaling only
        // with their small differences at a nearly extremal light ring.
        let scale = p.abs() * (self.e.abs() + p.abs())
            + barrier
            + self.k * x * x * (1.0 - self.a.powi(2) * self.xh * x);
        ((p * p - barrier).abs() <= 32.0 * f64::EPSILON * scale).then_some(x)
    }

    fn sample(&self, y: &State, phi: f64) -> (Sample, f64) {
        let [nx, ny, z] = y.n;
        let rho = nx.hypot(ny);
        let (ptheta, l_over_sin) = if rho == 0.0 {
            // At an actual axis crossing Lz=0; take the outgoing meridian.
            (-z * y.dn[0].hypot(y.dn[1]), 0.0)
        } else {
            let drho = (nx * y.dn[0] + ny * y.dn[1]) / rho;
            (rho * y.dn[2] - z * drho, self.l / rho)
        };
        let x = y.x;
        let d = self.delta(x);
        let point = Sample {
            affine: y.distance,
            t: y.t,
            r: x.recip(),
            theta: rho.atan2(z),
            phi,
            pr: y.dx / d,
            ptheta,
        };
        // Evaluate the null Hamiltonian in an orthonormal frame. Cancel
        // the common 1/(S D) before summing; E alone can vanish in the
        // ergosphere and individual BL terms diverge at the horizon.
        let ax2 = (self.a * x).powi(2);
        let s = 1.0 + ax2 * z * z;
        let g = (1.0 + ax2).powi(2) - ax2 * d * rho * rho;
        let energy2 = g * (self.e - 2.0 * self.a * x.powi(3) * self.l / g).powi(2);
        let spatial2 = y.dx.powi(2) + x * x * d * (ptheta.powi(2) + (s * l_over_sin).powi(2) / g);
        (point, 0.5 * (spatial2 - energy2).abs() / energy2)
    }

    fn azimuth_step(&self, from: &State, to: &State) -> f64 {
        // In the corotating chart the horizontal projection sweeps a
        // signed angle < pi per step, even arbitrarily close to the axis.
        let [x, y, _] = from.n;
        let [u, v, _] = to.n;
        let sweep = if self.l == 0.0 {
            if (x < 0.0) != (u < 0.0) {
                PI
            } else {
                0.0
            }
        } else {
            (x * v - y * u).abs().atan2(x * u + y * v).copysign(-self.l)
        };
        sweep + (to.drag - from.drag)
    }

    fn intersection(&self, y: &State, phi: f64, inner: f64) -> Option<Hit> {
        let r = y.x.recip();
        if !(inner..=90.0).contains(&r) {
            return None;
        }
        // Circular +phi emitter: 1/g = u^t (E - Omega Lz). Factor the
        // circular-orbit discriminant to retain precision near r=a=1.
        let root = r.sqrt();
        let r32 = r * root;
        let disc = (root - 1.0).powi(2) * (root + 2.0) - 2.0 * (1.0 - self.a);
        let g = (r32 * disc).sqrt() / (self.e * (r32 + self.a) - self.l);
        (g > 0.0 && g.is_finite()).then_some(Hit {
            r,
            phi,
            g,
            delay: -y.t,
        })
    }
}

/// Trace an aspect-scaled camera ray through all transverse disk crossings.
/// An exactly coplanar ray has no isolated disk event. At escape the angular
/// coordinates of the final point approximate the asymptotic direction.
pub fn trace(cam: &Camera, u: f64, v: f64) -> Trace {
    let mut trace = Trace {
        fate: Fate::Unresolved,
        energy: 0.0,
        lz: 0.0,
        carter: 0.0,
        residual: 0.0,
        error: 0.0,
        steps: 0,
        turns: 0.0,
        points: Vec::new(),
        hits: Vec::new(),
    };
    if !cam.is_valid() || !u.is_finite() || !v.is_finite() {
        return trace;
    }
    let (orbit, mut y) = Orbit::launch(cam, u, v);
    if y.x >= orbit.xh || !orbit.k.is_finite() || !orbit.e.is_finite() {
        return trace;
    }
    trace.energy = orbit.e;
    trace.lz = orbit.l;
    trace.carter = orbit.q;
    let inner = isco(orbit.a);
    let capture = orbit.capture_boundary(cam.radius);
    let critical = orbit.separatrix(&y);
    // Scale the outer sphere with impact so the remaining angular sweep
    // at escape is of order 1e-10 rad even at large camera radii.
    let escape = if orbit.e > 0.0 {
        (1.0e-10 / (1.0 + orbit.k.sqrt() / orbit.e)).min(0.5 * y.x)
    } else {
        0.0
    };
    let mut phi = cam.azimuth;
    let (first, initial_residual) = orbit.sample(&y, phi);
    if !initial_residual.is_finite() {
        return trace;
    }
    trace.residual = initial_residual;
    trace.points.reserve(128);
    trace.points.push(first);
    for _ in 0..2048 {
        let step = Step::new(&orbit, &y);
        let mut next = step.endpoint();
        let mut fate = Fate::Unresolved;
        if next.x >= capture && capture < orbit.xh && next.dx > 0.0 {
            next = step.radius_event(capture);
            fate = Fate::Captured;
        } else if next.x <= escape && escape > 0.0 && next.dx < 0.0 {
            next = step.radius_event(escape);
            fate = Fate::Escaped;
        }
        if !(next.x > 0.0 && next.x < orbit.xh && next.t < y.t && next.distance > y.distance)
            || !next.t.is_finite()
            || !next.distance.is_finite()
            || !step.error.is_finite()
        {
            break;
        }
        let new_phi = phi + orbit.azimuth_step(&y, &next);
        let (point, residual) = orbit.sample(&next, new_phi);
        if !residual.is_finite() || !new_phi.is_finite() {
            break;
        }
        trace.residual = trace.residual.max(residual);
        trace.error = trace.error.max(step.error);
        trace.points.push(point);
        trace.steps += 1;
        trace.turns = (new_phi - cam.azimuth).abs() / TAU;
        if residual > 1.0e-7 {
            break;
        }
        if (y.n[2] > 0.0 && next.n[2] <= 0.0) || (y.n[2] < 0.0 && next.n[2] >= 0.0) {
            let node = step.equator_event();
            let longitude = phi + orbit.azimuth_step(&y, &node);
            if let Some(hit) = orbit.intersection(&node, longitude, inner) {
                trace.hits.push(hit);
            }
        }
        if fate != Fate::Unresolved {
            trace.fate = fate;
            break;
        }
        // Give a spherical launch a finite arc to display, but stop before
        // roundoff can grow into an apparent departure from the orbit.
        if trace.steps >= 32 && critical.is_some_and(|x| (next.x - x).abs() < 2.0e-7 * x) {
            break;
        }
        y = next;
        phi = new_phi;
    }
    trace
}

#[cfg(test)]
mod tests {
    use super::*;

    fn equatorial(radius: f64, yaw: f64) -> Camera {
        Camera {
            radius,
            yaw,
            inclination: FRAC_PI_2,
            ..Camera::default()
        }
    }

    #[test]
    fn schwarzschild_separatrix_from_both_sides_of_the_photon_sphere() {
        for r in [2.5_f64, 6.0, 24.0] {
            let alpha = (3.0 * 3.0_f64.sqrt() * (1.0 - 2.0 / r).sqrt() / r).asin();
            let boundary = if r < 3.0 { PI - alpha } else { alpha };
            let shoot = |offset| trace(&equatorial(r, boundary + offset), 0.0, 0.0);
            let inside = shoot(-1.0e-11);
            let outside = shoot(1.0e-11);
            assert_eq!(inside.fate, Fate::Captured);
            assert_eq!(outside.fate, Fate::Escaped);
            assert_eq!(shoot(0.0).fate, Fate::Unresolved);
            assert!(inside.residual.max(outside.residual) < 1.0e-10);
            assert!(outside.turns > 3.0);
            assert!(outside.points.last().unwrap().phi > 3.0 * TAU);
        }
        let circular = trace(&equatorial(3.0, FRAC_PI_2), 0.0, 0.0);
        assert_eq!(circular.fate, Fate::Unresolved);
        assert!((circular.points.last().unwrap().r - 3.0).abs() < 1.0e-9);
    }

    #[test]
    fn radial_null_clock_and_affine_distance() {
        let ray = trace(&equatorial(6.0, 0.0), 0.0, 0.0);
        assert_eq!(ray.fate, Fate::Captured);
        let last = ray.points.last().unwrap();
        let dt = last.r - 6.0 + 2.0 * ((last.r - 2.0) / 4.0).ln();
        assert!((last.t - dt).abs() < 1.0e-7);
        assert!((last.affine * ray.energy - (6.0 - last.r)).abs() < 1.0e-11);
        assert!(last.pr > 0.0 && last.r > 2.0);

        let escaping = trace(&equatorial(6.0, PI), 0.0, 0.0);
        assert_eq!(escaping.fate, Fate::Escaped);
        let sky = escaping.points.last().unwrap();
        let dt = sky.r - 6.0 + 2.0 * ((sky.r - 2.0) / 4.0).ln();
        assert!((sky.t + dt).abs() < 4.0 * f64::EPSILON * sky.r);
        assert!((sky.affine * escaping.energy - (sky.r - 6.0)).abs() < 4.0 * f64::EPSILON * sky.r);
        assert!(sky.pr < 0.0 && sky.r > 1.0e9);
    }

    #[test]
    fn meridional_scattering_crosses_axis_and_disk_twice() {
        let cam = Camera {
            inclination: FRAC_PI_2 - 0.06,
            pitch: -(7.0 * (1.0 - 2.0 / 24.0_f64).sqrt() / 24.0).asin(),
            ..Camera::default()
        };
        let ray = trace(&cam, 0.0, 0.0);
        assert_eq!(ray.fate, Fate::Escaped);
        assert_eq!(ray.hits.len(), 2);
        assert!(ray.hits[1].delay > ray.hits[0].delay);
        assert!((ray.hits[1].phi - PI).abs() < 1.0e-12);
        for hit in &ray.hits {
            let expected = (1.0 - 3.0 / hit.r).sqrt() / ray.energy;
            assert!((expected - hit.g).abs() < 1.0e-12);
        }
        for du in [-1.0e-9, 1.0e-9] {
            let tilted = trace(&cam, du, 0.0);
            assert_eq!(tilted.fate, Fate::Escaped);
            assert!((tilted.hits[1].r - ray.hits[1].r).abs() < 1.0e-9);
            assert!(tilted.residual < 1.0e-10);
        }
    }

    #[test]
    fn kerr_equatorial_light_ring_and_adjacent_rays() {
        for a in [-0.9_f64, 0.5, 0.998] {
            let r = 12.0_f64;
            let photon = 2.0 * (1.0 + (2.0 * (-a).acos() / 3.0).cos());
            let critical = a + photon.powf(1.5);
            let delta = r * r - 2.0 * r + a * a;
            let gpp = r * r + a * a + 2.0 * a * a / r;
            let shoot = |scale: f64| {
                let b = critical * scale;
                let yaw = (-b * delta.sqrt() / (gpp - 2.0 * a * b / r)).asin();
                let cam = Camera {
                    spin: a,
                    ..equatorial(r, yaw)
                };
                trace(&cam, 0.0, 0.0)
            };
            let inside = shoot(1.0 - 1.0e-8);
            let outside = shoot(1.0 + 1.0e-8);
            assert_eq!(inside.fate, Fate::Captured);
            assert_eq!(outside.fate, Fate::Escaped);
            assert!(inside.residual.max(outside.residual) < 1.0e-10);
            assert!(outside
                .points
                .iter()
                .all(|p| p.theta == FRAC_PI_2 && p.ptheta == 0.0));
        }
    }

    #[test]
    fn boosted_camera_launch_has_unit_measured_energy() {
        let cam = Camera {
            spin: 0.95,
            radius: 1.9,
            inclination: 1.4,
            radial: -0.53,
            velocity: 0.61,
            ..Camera::default()
        };
        let ray = trace(&cam, 0.3, -0.2);
        let p = ray.points.first().unwrap();
        let a = cam.spin;
        let sigma = p.r.powi(2) + (a * p.theta.cos()).powi(2);
        let delta = p.r.powi(2) - 2.0 * p.r + a * a;
        let area = (p.r.powi(2) + a * a).powi(2) - delta * (a * p.theta.sin()).powi(2);
        let energy = (ray.energy - 2.0 * a * p.r * ray.lz / area) * (area / (delta * sigma)).sqrt();
        let kr = p.pr * (delta / sigma).sqrt();
        let kp = ray.lz * (sigma / area).sqrt() / p.theta.sin();
        let measured = (energy - kr * cam.radial - kp * cam.velocity)
            / (1.0 - cam.radial.powi(2) - cam.velocity.powi(2)).sqrt();
        assert!((measured - 1.0).abs() < 1.0e-13);
        assert!(ray.residual < 1.0e-10);
    }
}
