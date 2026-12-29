//! Backward Kerr rays, in units G = c = M = 1. The affine scale is fixed by
//! unit photon energy in the camera frame, not at infinity (E can be zero).

use crate::{Params, Vec2, Vec4};
#[cfg(target_arch = "spirv")]
use spirv_std::num_traits::Float;

// State (u, X, Y, Z): u = 1/r and a unit position on the angular sphere,
// Z = cos(theta). X,Y are measured from the camera meridian in an azimuth
// with frame dragging removed. This avoids L / sin²(theta) even at a pole.
#[derive(Clone, Copy)]
struct Potential {
    j2: f32,  // Q + L²
    ae2: f32, // (a E)²
    k3: f32,  // 3 [Q + (L - a E)²]
    aq2: f32, // 2 a² Q
}

impl Potential {
    #[inline]
    fn radial(self, u: f32) -> f32 {
        u * (self.ae2 - self.j2 + u * (self.k3 - self.aq2 * u))
    }

    // Half the derivatives of the separated squared Mino velocities.
    // Angular momentum of (X,Y) is -L; their common acceleration follows
    // from X² + Y² = 1 - Z². No square-root sign switches at turning points.
    #[inline]
    fn acceleration(self, q: Vec4) -> Vec4 {
        let f = -self.j2 - 2.0 * self.ae2 * q.w * q.w;
        Vec4::new(self.radial(q.x), f * q.y, f * q.z, (f + self.ae2) * q.w)
    }
}

#[derive(Clone, Copy)]
struct Segment {
    start: Vec4,
    tangent: Vec4,
    quadratic: Vec4,
    cubic: Vec4,
}

impl Segment {
    #[inline]
    fn at(self, t: f32) -> Vec4 {
        self.start + (self.tangent + (self.quadratic + self.cubic * t) * t) * t
    }
}

// One Newton correction to the secant on the cubic Hermite interpolant.
// Both event functions (u and Z) have zero acceleration at their roots.
#[inline]
fn crossing(start: f32, end: f32, tangent: f32, quadratic: f32, cubic: f32) -> f32 {
    let t = start / (start - end);
    let value = start + t * (tangent + t * (quadratic + t * cubic));
    let slope = tangent + t * (2.0 * quadratic + 3.0 * t * cubic);
    (t - value / slope).clamp(0.0, 1.0)
}

#[derive(Clone, Copy)]
struct Clock {
    spin: f32,
    energy: f32,
    lz: f32,
    outer: f32,
    inner: f32,
}

impl Clock {
    // Positive accumulated drag (subtracted from the past ray's azimuth)
    // and lookback coordinate time, per unit backward Mino parameter.
    #[inline]
    fn rates(self, q: Vec4) -> Vec2 {
        let u = q.x;
        let e = self.energy;
        let a = self.spin;
        let delta = (1.0 - self.outer * u) * (1.0 - self.inner * u);
        let shift = u * (2.0 * e - a * self.lz * u) / delta;
        // E + shift = P/Delta. Using r²+a² = Delta + 2r folds the
        // angular +aL term into P, giving dt/ds = E Sigma + 2r P/Delta.
        let r = 1.0 / u;
        let az = a * q.w;
        Vec2::new(a * shift, e * (r * r + az * az) + 2.0 * r * (e + shift))
    }

    // Three-point Gauss-Legendre resolves the steep 1/u² and 1/Delta
    // rates without extra force evaluations or sampling the pole at escape.
    #[inline]
    fn advance(self, path: Segment, h: f32, t: f32) -> Vec2 {
        let left = self.rates(path.at(0.112_701_66 * t));
        let mid = self.rates(path.at(0.5 * t));
        let right = self.rates(path.at(0.887_298_35 * t));
        ((left + right) * 5.0 + mid * 8.0) * (h * t * (1.0 / 18.0))
    }
}

/// Return the first plane event or the volume's integrated RGB and opacity.
/// The background is the second event in thin mode, otherwise a sky direction
/// (w=0), capture (w=-1), or the integration budget limit (w=-2).
#[inline]
pub fn transfer(p: &Params, uv: Vec2) -> (Vec4, Vec4) {
    integrate::<false>(p, uv)
}

/// Specialize only the plasma material, never the geodesic or its tolerance.
#[inline]
pub fn integrate<const COMPACT: bool>(p: &Params, uv: Vec2) -> (Vec4, Vec4) {
    let a = p.hole.x;
    let r = p.hole.y;
    let sin_th = p.hole.z.sin();
    let cos_th = p.hole.z.cos();
    // A float representation of pi/2 has a small nonzero cosine. Do not
    // turn this into a disk hit at the observer for half of the image.
    let z = if cos_th.abs() < 1.0e-7 { 0.0 } else { cos_th };
    let a2 = a * a;
    let root = (1.0 - a2).max(0.0).sqrt();
    let outer = 1.0 + root;
    let inner = 1.0 - root;
    let delta = (r - outer) * (r - inner);
    let sigma = r * r + a2 * z * z;
    let rr = r * r + a2;
    let area = rr * rr - a2 * delta * sin_th * sin_th;

    // Rotate the screen basis before pitching and yawing the comoving triad.
    let x = (uv.x * p.lens.x - uv.y * p.lens.y) * p.view.z;
    let y = (uv.x * p.lens.y + uv.y * p.lens.x) * p.view.z;
    let norm = 1.0 / (1.0 + x * x + y * y).sqrt();
    let cp = p.look.y.cos();
    let sp = p.look.y.sin();
    let cy = p.look.x.cos();
    let sy = p.look.x.sin();
    let inward = cp - y * sp;
    let dr = (x * sy - inward * cy) * norm;
    let dt = -(sp + y * cp) * norm;
    let dp = (x * cy + inward * sy) * norm;

    // Boost the *future* four-momentum (1,-d) to the local ZAMO. The
    // gamma²/(gamma+1) form remains regular at zero observer velocity.
    let vp = p.look.z;
    let vr = p.look.w;
    let gamma = 1.0 / (1.0 - vp * vp - vr * vr).sqrt();
    let dot = vr * dr + vp * dp;
    let boost = gamma * (1.0 - gamma * dot / (gamma + 1.0));
    let pr = boost * vr - dr;
    let ptheta = -dt * sigma.sqrt();
    let ell = (boost * vp - dp) * (area / sigma).sqrt(); // L/sin(theta)
    let lz = sin_th * ell;
    let e = (delta * sigma / area).sqrt() * gamma * (1.0 - dot) + 2.0 * a * r * lz / area;
    let ae = a * e;
    let carter = ptheta * ptheta + z * z * (ell * ell - ae * ae);
    let transverse = ell - ae * sin_th;
    let potential = Potential {
        j2: carter + lz * lz,
        ae2: ae * ae,
        k3: 3.0 * (ptheta * ptheta + transverse * transverse),
        aq2: 2.0 * a2 * carter,
    };
    let clock = Clock {
        spin: a,
        energy: e,
        lz,
        outer,
        inner,
    };
    let mut q = Vec4::new(1.0 / r, sin_th, 0.0, z);
    let mut velocity = Vec4::new(
        pr * (delta * sigma).sqrt() / (r * r),
        -z * ptheta,
        -ell,
        sin_th * ptheta,
    );
    let mut elapsed = Vec2::ZERO;
    let mut first = Vec4::ZERO;
    let captured = Vec4::new(0.0, 0.0, 0.0, -1.0);

    // Cap phase advance for both oscillators and fractional changes in
    // distance to the two coordinate-time poles (infinity and the horizon).
    let (phase, fraction, budget) = if p.fx.y < 0.5 {
        (0.30, 0.48, 96_u32)
    } else if p.fx.y < 1.5 {
        (0.19, 0.32, 160_u32)
    } else {
        (0.10, 0.17, 320_u32)
    };
    let max_h = phase / (potential.j2 + 2.0 * potential.ae2 + e * e).sqrt();
    let horizon = 1.0 / outer;
    let disk_inner = 1.0 / p.disk.x;
    let disk_outer = 1.0 / p.disk.y;
    let horizon_accel = potential.radial(horizon);
    let plane = p.disk.w > 0.5 && p.disk.w < 2.5;
    let volume = p.disk.w > 2.5 && p.lens.z > 0.0;
    let mut step = 0_u32;
    while step < budget {
        let k1 = potential.acceleration(q);
        // Inside the disk's inner edge, increasing u cannot turn again if
        // u''/u is nonnegative at both ends (concave, or increasing for Q<0).
        if q.x >= disk_inner && velocity.x >= 0.0 && k1.x >= 0.0 && horizon_accel >= 0.0 {
            return (first, captured);
        }
        let want_hit = plane && (first.x == 0.0 || p.disk.w > 1.5);
        let mut gap = (horizon - q.x).max(0.000_005);
        if (want_hit || volume) && (q.x >= disk_outer || velocity.x > 0.0) {
            gap = gap.min(q.x);
        }
        let speed = velocity.x.abs() + 0.5 * max_h * k1.x.abs();
        let h = max_h.min(fraction * gap / speed.max(1.0e-12));

        // Fourth-order Runge-Kutta-Nyström for q'' = F(q). Three force
        // samples, with simultaneous radial and angular turning points.
        let h2 = h * h;
        let tangent = velocity * h;
        let k2 = potential.acceleration(q + tangent * 0.5 + k1 * (0.125 * h2));
        let k3 = potential.acceleration(q + tangent + k2 * (0.5 * h2));
        let bend = (k1 + k2 * 2.0) * (h2 / 6.0);
        let change = (k1 + k2 * 4.0 + k3) * (h / 6.0);
        let next = q + (tangent + bend);
        let path = Segment {
            start: q,
            tangent,
            quadratic: bend * 3.0 - change * h,
            cubic: change * h - bend * 2.0,
        };
        if want_hit && ((q.w > 0.0 && next.w <= 0.0) || (q.w < 0.0 && next.w >= 0.0)) {
            let t = crossing(q.w, next.w, tangent.w, path.quadratic.w, path.cubic.w);
            let point = path.at(t);
            let u = point.x;
            if u >= disk_outer && u <= disk_inner {
                let at_hit = elapsed + clock.advance(path, h, t);
                let phi = p.hole.w + point.z.atan2(point.y) - at_hit.x;
                // Circular, positive-phi Keplerian emitter. E_obs = 1, so
                // g = 1 / [u^t_em (E - Omega_em L)].
                let u32_power = u * u.sqrt();
                let g = (1.0 - 3.0 * u + 2.0 * a * u32_power).max(0.0).sqrt()
                    / (e + (ae - lz) * u32_power);
                let hit = Vec4::new(1.0 / u, phi, g, at_hit.y);
                if first.x > 0.0 {
                    return (first, hit);
                }
                first = hit;
            }
        }
        // Vacuum before (or between) emitting segments still contributes to
        // the retarded clock, even for a ray that never crosses the equator.
        let terminal = next.x >= horizon || next.x <= 0.0;
        let march =
            volume && first.w < 1.0 && q.x.max(next.x) > disk_outer && q.x.min(next.x) < disk_inner;
        if march || (!terminal && (want_hit || volume || a != 0.0)) {
            let mut end = next;
            let mut t = 1.0;
            if terminal {
                // Only the material side of a terminal interval is needed.
                // Do not integrate the clock through either coordinate pole.
                let edge = if next.x <= 0.0 {
                    disk_outer
                } else {
                    disk_inner
                };
                t = crossing(
                    q.x - edge,
                    next.x - edge,
                    tangent.x,
                    path.quadratic.x,
                    path.cubic.x,
                );
                end = path.at(t);
            }
            let advance = clock.advance(path, h, t);
            if march {
                first = if COMPACT {
                    crate::lumen::compact(p, q, end, elapsed, advance, h * t, e, lz, first)
                } else {
                    crate::lumen::march(p, q, end, elapsed, advance, h * t, e, lz, first)
                };
            }
            if !terminal {
                elapsed += advance;
            }
        }
        if next.x >= horizon {
            return (first, captured);
        }
        if next.x <= 0.0 {
            let t = crossing(q.x, next.x, tangent.x, path.quadratic.x, path.cubic.x);
            let sky = path.at(t);
            let phi = p.hole.w - elapsed.x - clock.advance(path, h, t).x;
            let c = phi.cos();
            let s = phi.sin();
            let inv_len = 1.0 / (sky.y * sky.y + sky.z * sky.z + sky.w * sky.w).sqrt();
            return (
                first,
                Vec4::new(c * sky.y - s * sky.z, s * sky.y + c * sky.z, sky.w, 0.0) * inv_len,
            );
        }
        q = next;
        velocity += change;
        step += 1;
    }
    (first, Vec4::new(0.0, 0.0, 0.0, -2.0))
}

#[cfg(all(test, not(target_arch = "spirv")))]
mod tests {
    use super::*;
    use crate::params;
    use horizon_physics::{ray, Camera};

    fn sample(cam: &Camera, uv: Vec2, disk: u32) -> (Vec4, Vec4) {
        let p = params(cam, 640, 480, 0.0, 1.0, disk, true, 2);
        transfer(&p, uv)
    }

    #[test]
    fn software_volume_preserves_the_ray_fate_and_supports_grazing_incidence() {
        let cam = Camera {
            inclination: core::f64::consts::FRAC_PI_2,
            ..Camera::default()
        };
        let p = params(&cam, 320, 180, 19.0, 1.0, 3, false, 1);
        for u in [0., 0.3, 0.55, 1., 1.5] {
            let uv = Vec2::new(u, 0.);
            let (rgb, back) = integrate::<true>(&p, uv);
            assert_eq!(back, transfer(&p, uv).1);
            assert!(rgb.is_finite() && rgb.x > 0. && (0.0..=1.0).contains(&rgb.w));
        }
    }

    #[test]
    fn shadow_boundary_on_both_sides_of_the_photon_sphere() {
        for radius in [2.5, 24.0] {
            let angle = horizon_physics::shadow_angle(radius);
            for (offset, fate) in [(-0.001, -1.0), (0.001, 0.0)] {
                let cam = Camera {
                    radius,
                    yaw: angle + offset,
                    ..Camera::default()
                };
                let (disk, back) = sample(&cam, Vec2::ZERO, 0);
                assert_eq!(disk, Vec4::ZERO);
                assert_eq!(back.w, fate);
            }
        }
    }

    #[test]
    fn radial_escape_including_axis_and_equator() {
        for inclination in [0.0, core::f64::consts::FRAC_PI_2, 2.6] {
            let cam = Camera {
                inclination,
                azimuth: 0.8,
                yaw: core::f64::consts::PI,
                ..Camera::default()
            };
            let (disk, back) = sample(&cam, Vec2::ZERO, 1);
            assert_eq!(disk, Vec4::ZERO);
            let expected = Vec4::new(
                (inclination.sin() * cam.azimuth.cos()) as f32,
                (inclination.sin() * cam.azimuth.sin()) as f32,
                inclination.cos() as f32,
                0.0,
            );
            assert!((back - expected).length() < 2.0e-5);
        }
    }

    #[test]
    fn thin_mode_preserves_both_sides_of_radial_turn() {
        let cam = Camera::default();
        let uv = Vec2::new(0.0, -0.645);
        let (front, back) = sample(&cam, uv, 2);
        assert!(front.x > 6.0 && back.x > 6.0);
        assert!(front.w > 0.0 && back.w > front.w);
        assert!(front.y.cos() > 0.999 && back.y.cos() < -0.999);
        for hit in [front, back] {
            let g = ((1.0 - 3.0 / hit.x) / (1.0 - 2.0 / cam.radius as f32)).sqrt();
            assert!((hit.z - g).abs() < 1.0e-5);
        }
        let (opaque, sky) = sample(&cam, uv, 1);
        assert_eq!(opaque, front);
        assert_eq!(sky.w, 0.0);
        assert!((sky.length() - 1.0).abs() < 1.0e-5);
    }

    #[test]
    fn quarter_roll_rotates_the_image_plane_before_yaw_and_pitch() {
        let cam = Camera {
            spin: 0.85,
            velocity: 0.22,
            radial: -0.18,
            yaw: 0.12,
            pitch: 0.07,
            ..Camera::default()
        };
        let rolled = Camera {
            roll: core::f64::consts::FRAC_PI_2,
            ..cam
        };
        let (hit, back) = sample(&cam, Vec2::new(0.3, -0.75), 1);
        let (rotated, sky) = sample(&rolled, Vec2::new(-0.75, -0.3), 1);
        assert!(hit.x > 0.0);
        assert!((rotated - hit).length() < 0.001);
        assert!((sky - back).length() < 0.001);
    }

    #[test]
    fn edge_on_volume_emits_without_a_surface_crossing() {
        for offset in [0.0, 0.015] {
            let cam = Camera {
                inclination: core::f64::consts::FRAC_PI_2 - offset,
                ..Camera::default()
            };
            let (plane, _) = sample(&cam, Vec2::ZERO, 2);
            assert_eq!(plane, Vec4::ZERO);
            let p = params(&cam, 640, 480, 0.0, 1.0, 3, false, 2);
            let (hit, back) = transfer(&p, Vec2::ZERO);
            assert_eq!(back.w, -1.0);
            assert!(hit.is_finite() && hit.truncate().max_element() > 0.0);
            assert!(hit.w > 0.0 && hit.w <= 1.0);
        }
    }

    #[test]
    fn captured_polar_ray_stays_dark_above_the_atmosphere() {
        let cam = Camera {
            inclination: 0.35,
            ..Camera::default()
        };
        let mut p = params(&cam, 640, 480, 0.0, 1.0, 3, false, 2);
        p.lens.z = 4.0;
        p.lens.w = 0.18;
        let (hit, back) = transfer(&p, Vec2::ZERO);
        assert_eq!(back.w, -1.0);
        assert_eq!(hit, Vec4::ZERO);
    }

    #[test]
    fn empty_volume_preserves_vacuum_capture_and_escape() {
        let cam = Camera {
            spin: 0.9,
            inclination: core::f64::consts::FRAC_PI_2,
            ..Camera::default()
        };
        let mut p = params(&cam, 640, 480, 0.0, 1.0, 3, false, 2);
        p.lens.z = 0.0;
        for (uv, fate) in [(Vec2::ZERO, -1.0), (Vec2::X, 0.0)] {
            let (hit, back) = transfer(&p, uv);
            assert_eq!(back.w, fate);
            assert_eq!(hit, Vec4::ZERO);
            assert_eq!((hit, back), sample(&cam, uv, 0));
        }
    }

    #[test]
    fn scientific_volume_request_uses_the_opaque_surface() {
        let cam = Camera::default();
        let uv = Vec2::new(0.0, -0.645);
        let mut p = params(&cam, 640, 480, 0.0, 1.0, 3, true, 2);
        p.lens.z = 0.0;
        p.lens.w = 0.18;
        let (hit, back) = transfer(&p, uv);
        assert_eq!((hit, back), sample(&cam, uv, 1));
        let hdr = crate::light::radiance(&p, uv, hit, back);
        assert!(hdr.x > 0.0 && hdr.x == hdr.y && hdr.y == hdr.z);
    }

    #[test]
    fn moving_kerr_observer_matches_independent_hamiltonian_trace() {
        let cam = Camera {
            spin: 0.85,
            velocity: 0.22,
            radial: -0.18,
            azimuth: 0.4,
            yaw: 0.12,
            pitch: 0.07,
            ..Camera::default()
        };
        let uv = Vec2::new(0.3, -0.75);
        let (hit, _) = sample(&cam, uv, 1);
        let trace = ray::trace(&cam, f64::from(uv.x), f64::from(uv.y));
        let expected = &trace.hits[0];
        for (field, actual, reference, tolerance) in [
            ("r", hit.x, expected.r, 0.003),
            ("phi", hit.y, expected.phi, 0.0003),
            ("g", hit.z, expected.g, 0.0003),
            ("delay", hit.w, expected.delay, 0.003),
        ] {
            assert!(
                (f64::from(actual) - reference).abs() < tolerance,
                "{field}: got {actual}, expected {reference} within {tolerance}"
            );
        }
    }
}
