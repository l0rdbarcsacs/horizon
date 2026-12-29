//! Kerr geometry in units of GM/c² and GM/c³. Angles are in radians;
//! the disk rotates toward increasing Boyer–Lindquist azimuth for either spin.

use serde::{Deserialize, Serialize};
use std::f64::consts::PI;

pub mod flash;
pub mod ray;

/// A pinhole camera carried by a local observer. The two velocity components
/// are measured in the orthonormal frame of the zero-angular-momentum observer.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Camera {
    pub spin: f64,
    pub radius: f64,
    /// Polar angle measured from +Z.
    pub inclination: f64,
    pub azimuth: f64,
    /// Vertical field of view.
    pub fov: f64,
    pub yaw: f64,
    pub pitch: f64,
    /// Roll of the image basis from screen right toward screen up, before pitch and yaw.
    #[serde(default)]
    pub roll: f64,
    /// Azimuthal velocity in units of c, positive toward increasing φ.
    pub velocity: f64,
    /// Radial velocity in units of c, positive outward.
    pub radial: f64,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            spin: 0.0,
            radius: 24.0,
            inclination: 1.34,
            azimuth: 0.0,
            fov: 0.84,
            yaw: 0.0,
            pitch: 0.0,
            roll: 0.0,
            velocity: 0.0,
            radial: 0.0,
        }
    }
}

impl Camera {
    /// Domain of the exterior, timelike camera tetrad and its projection.
    pub fn is_valid(&self) -> bool {
        self.spin.abs() <= 1.0
            && self.radius.is_finite()
            && self.radius > horizon(self.spin)
            && self.inclination > 0.0
            && self.inclination < PI
            && self.azimuth.is_finite()
            && self.fov > 0.0
            && self.fov < PI
            && self.yaw.is_finite()
            && self.pitch.is_finite()
            && self.roll.is_finite()
            && self.speed_squared() < 1.0
    }

    fn speed_squared(&self) -> f64 {
        self.velocity * self.velocity + self.radial * self.radial
    }
}

/// Seconds per gravitational time unit, using the IAU 2015 B3 nominal solar
/// mass parameter (m³/s²) and the exact SI speed of light (m/s).
pub fn tg(mass_solar: f64) -> f64 {
    const GM_SUN: f64 = 1.327_124_4e20;
    const C: f64 = 299_792_458.0;
    mass_solar * (GM_SUN / (C * C * C))
}

fn spin_gap(a: f64) -> f64 {
    ((1.0 - a) * (1.0 + a)).sqrt()
}

/// Outer event horizon, for dimensionless spin |a| ≤ 1.
pub fn horizon(a: f64) -> f64 {
    1.0 + spin_gap(a)
}

/// Innermost stable circular orbit of the equatorial disk.
pub fn isco(a: f64) -> f64 {
    let z1 = 1.0 + ((1.0 - a) * (1.0 + a)).cbrt() * ((1.0 + a).cbrt() + (1.0 - a).cbrt());
    let z2 = (3.0 * a * a + z1 * z1).sqrt();
    // In the Bardeen formula 3 - Z1 = a²(3 Z1 - 1)/Z1². Extract a
    // before the square root to retain both the sign and the small-spin slope.
    3.0 + z2 - a / z1 * ((3.0 * z1 - 1.0) * (3.0 + z1 + 2.0 * z2)).sqrt()
}

/// Equatorial circular photon orbit moving toward increasing φ.
pub fn photon_radius(a: f64) -> f64 {
    2.0 * (1.0 + ((2.0 / 3.0) * (-a).acos()).cos())
}

/// Angular radius of the Schwarzschild shadow for a static observer at r > 2.
/// The factored cosine changes sign at the photon sphere: below it the shadow
/// covers *more* than a hemisphere. atan2 also avoids asin's ill conditioning there.
pub fn shadow_angle(r: f64) -> f64 {
    let sin = 3.0 * 3.0_f64.sqrt() / r * (1.0 - 2.0 / r).sqrt();
    let cos = (r - 3.0) / r * (1.0 + 6.0 / r).sqrt();
    sin.atan2(cos)
}

/// Δ/r², factored at the two horizons and scaled before multiplication.
fn scaled_delta(a: f64, r: f64) -> f64 {
    let gap = spin_gap(a);
    ((r - 1.0 - gap) / r) * ((r - 1.0 + gap) / r)
}

/// Proper time rate dτ/dt of the camera relative to coordinate time.
pub fn lapse(cam: &Camera) -> f64 {
    let r = cam.radius;
    let a = cam.spin / r;
    let (sin, cos) = cam.inclination.sin_cos();
    // α² = ΔΣ/A with A = (r²+a²)Σ + 2ra²sin²θ. Scale by powers of r
    // before evaluating, then divide α by the local Lorentz factor.
    let sigma = 1.0 + a * a * cos * cos;
    let denominator = 1.0 + a * a + (2.0 / r) * a * a * sin * sin / sigma;
    (scaled_delta(cam.spin, r) / denominator * (1.0 - cam.speed_squared())).sqrt()
}

/// Local azimuthal v/c of a positive-φ circular equatorial geodesic relative
/// to the ZAMO. Timelike orbits require r > photon_radius(a); no speed clipping.
pub fn orbit_speed(a: f64, r: f64) -> f64 {
    let root = r.sqrt();
    // (r² - 2a√r + a²)/r² written as a sum to avoid cancellation at a ≈ r ≈ 1.
    let offset = (root - a) / r;
    ((r - 1.0) / r + offset * offset) / ((root + a / r) * scaled_delta(a, r).sqrt())
}

/// Unit backward sight line in the comoving (outward, down, right) frame.
/// Screen u includes the aspect ratio; v increases upward. This is a spatial
/// direction, not the spatial momentum of the future-directed photon.
pub fn direction(cam: &Camera, u: f64, v: f64) -> [f64; 3] {
    // Equivalent to (-1, -v tan(fov/2), u tan(fov/2)), with homogeneous
    // scaling so even very wide fields or large off-screen coordinates are finite.
    let (sin, cos) = (0.5 * cam.fov).sin_cos();
    let scale = u.abs().max(v.abs()).max(1.0).recip();
    let r = -cos * scale;
    let (sr, cr) = cam.roll.sin_cos();
    let x = u * scale * sin;
    let y = v * scale * sin;
    let theta = -(x * sr + y * cr);
    let phi = x * cr - y * sr;
    let norm = r.hypot(theta.hypot(phi));
    let (r, theta, phi) = (r / norm, theta / norm, phi / norm);

    let (sp, cp) = cam.pitch.sin_cos();
    let (sy, cy) = cam.yaw.sin_cos();
    let pitched = cp * r - sp * theta;
    [
        cy * pitched + sy * phi,
        sp * r + cp * theta,
        cy * phi - sy * pitched,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::{FRAC_PI_2, FRAC_PI_4};

    #[test]
    fn gravitational_time_scales_with_solar_mass() {
        assert!((tg(1.0) * 1e6 - 4.925_490_947_64).abs() < 1e-10);
        assert!((tg(4e6) - 19.701_963_79).abs() < 1e-8);
    }

    #[test]
    fn signed_disk_orbits_and_extremal_limits() {
        for (spin, stable, photon, outer) in [
            (-1.0, 9.0, 4.0, 1.0),
            (0.0, 6.0, 3.0, 2.0),
            (1.0, 1.0, 1.0, 1.0),
        ] {
            assert!((isco(spin) - stable).abs() < 1e-14);
            assert!((photon_radius(spin) - photon).abs() < 1e-14);
            assert!((horizon(spin) - outer).abs() < 1e-14);
        }
        assert!((isco(0.9) - 2.320_883_041_761_887).abs() < 1e-13);
        assert!((isco(-0.9) - 8.717_352_279_606_489).abs() < 1e-13);
        let slope = (isco(1e-9) - isco(-1e-9)) / 2e-9;
        assert!((slope + (32.0_f64 / 3.0).sqrt()).abs() < 1e-6);
    }

    #[test]
    fn shadow_crosses_the_hemisphere_at_three() {
        assert!((shadow_angle(6.0) - FRAC_PI_4).abs() < 1e-14);
        assert!((shadow_angle(3.0) - FRAC_PI_2).abs() < 1e-14);
        assert!(shadow_angle(3.0 - 1e-10) > FRAC_PI_2);
        assert!(shadow_angle(3.0 + 1e-10) < FRAC_PI_2);
        assert!((shadow_angle(2.0) - PI).abs() < 1e-14);
        assert!((shadow_angle(1e12) * 1e12 - 27.0_f64.sqrt()).abs() < 1e-10);
    }

    #[test]
    fn local_speed_gives_the_circular_geodesic_clock() {
        assert!((orbit_speed(0.0, 6.0) - 0.5).abs() < 1e-14);
        for spin in [-0.998, 0.0, 0.998] {
            let radius = isco(spin);
            let cam = Camera {
                spin,
                radius,
                inclination: FRAC_PI_2,
                velocity: orbit_speed(spin, radius),
                ..Camera::default()
            };
            let k = spin / (radius * radius.sqrt());
            let expected = (1.0 - 3.0 / radius + 2.0 * k).sqrt() / (1.0 + k);
            assert!(cam.is_valid());
            assert!((lapse(&cam) - expected).abs() < 1e-13);
        }
    }

    #[test]
    fn frame_rejects_coordinate_singularities_and_nontimelike_motion() {
        let cam = Camera {
            radius: 6.0,
            velocity: 0.6,
            radial: -0.5,
            ..Camera::default()
        };
        assert!(cam.is_valid());
        assert!((lapse(&cam) - 0.26_f64.sqrt()).abs() < 1e-14);
        assert!(!Camera { radial: 0.8, ..cam }.is_valid());
        assert!(!Camera { radius: 2.0, ..cam }.is_valid());
        assert!(!Camera {
            inclination: PI,
            ..cam
        }
        .is_valid());
        assert!(!Camera {
            yaw: f64::NAN,
            ..cam
        }
        .is_valid());
    }

    #[test]
    fn roll_rotates_the_image_basis_not_the_central_ray() {
        let view = Camera {
            yaw: 1.17,
            pitch: -0.32,
            ..Camera::default()
        };
        let banked = Camera {
            roll: FRAC_PI_2,
            ..view
        };
        for (u, v) in [(0.0, 0.0), (1.0, -0.85), (-1.5, 0.3)] {
            let expected = direction(&view, -v, u);
            for (a, b) in direction(&banked, u, v).into_iter().zip(expected) {
                assert!((a - b).abs() < 1e-14);
            }
        }
        assert!(!Camera {
            roll: f64::NAN,
            ..view
        }
        .is_valid());
    }

    #[test]
    fn projection_uses_upward_v_then_pitch_before_yaw() {
        let cam = Camera {
            fov: FRAC_PI_2,
            ..Camera::default()
        };
        let [r, down, right] = direction(&cam, 2.0, 1.0);
        assert!((r + 1.0 / 6.0_f64.sqrt()).abs() < 1e-14);
        assert!((down - r).abs() < 1e-14 && (right + 2.0 * r).abs() < 1e-14);
        let rotated = Camera {
            pitch: FRAC_PI_4,
            yaw: FRAC_PI_2,
            ..cam
        };
        let [r, down, right] = direction(&rotated, 0.0, 0.0);
        assert!(r.abs() < 1e-14 && (down + FRAC_PI_4.sin()).abs() < 1e-14);
        assert!((right - FRAC_PI_4.cos()).abs() < 1e-14);
        let wide = Camera {
            fov: PI - 1e-12,
            ..rotated
        };
        let [r, down, right] = direction(&wide, f64::MAX, -f64::MAX);
        assert!((r * r + down * down + right * right - 1.0).abs() < 1e-14);
    }
}
