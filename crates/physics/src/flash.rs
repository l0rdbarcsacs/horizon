//! HZ-001: the two shortest equatorial null paths between a static emitter
//! and a static observer on opposite sides of a Schwarzschild black hole.

use serde::Serialize;
use std::sync::LazyLock;

const EMITTER: f64 = 12.0;
const OBSERVER: f64 = 6.0;

#[derive(Clone, Copy, Debug, Serialize)]
pub struct Arrival {
    /// Magnitude |L/E| in GM/c². The image side is specified by the branch.
    pub impact: f64,
    /// Absolute angle from the inward radial sight line in the observer's sky.
    pub angle: f64,
    /// Schwarzschild coordinate time from emission to reception in GM/c³.
    pub travel: f64,
    pub periapsis: f64,
}

#[derive(Clone, Copy, Debug, Serialize)]
pub struct Flash {
    /// Right image, sweeping 170 degrees.
    pub a: Arrival,
    /// Left image, sweeping 190 degrees.
    pub b: Arrival,
    /// Time B minus time A on the observer's clock, in GM/c³.
    pub delay: f64,
    /// Received frequency divided by emitted frequency, common to both paths.
    pub g: f64,
}

fn redshift_factor(r: f64) -> f64 {
    (1.0 - 2.0 / r).sqrt()
}

/// The experiment's geometry is fixed, so timeline scrubbing only needs to
/// read the two arrivals, not solve the boundary value problem each frame.
pub fn solve() -> Flash {
    static RESULT: LazyLock<Flash> = LazyLock::new(|| {
        let a = arrival(170.0_f64.to_radians());
        let b = arrival(190.0_f64.to_radians());
        let clock = redshift_factor(OBSERVER);
        Flash {
            a,
            b,
            delay: (b.travel - a.travel) * clock,
            g: redshift_factor(EMITTER) / clock,
        }
    });
    *RESULT
}

fn impact(q: f64) -> f64 {
    q / redshift_factor(q)
}

fn arrival(target: f64) -> Arrival {
    // On this turning branch the total sweep falls monotonically from
    // infinity at q = 3 to its grazing value at q = r_o. Neither limiting
    // configuration has to be sampled. Keep the best representable root.
    let (mut lo, mut hi) = (3.0, OBSERVER);
    let mut best_error = f64::INFINITY;
    let mut periapsis = lo;
    for _ in 0..54 {
        let q = (lo + hi) * 0.5;
        if q == lo || q == hi {
            break;
        }
        let sweep = impact(q) * integrate(q, |_| 1.0);
        let error = sweep - target;
        if error.abs() < best_error {
            best_error = error.abs();
            periapsis = q;
        }
        if error > 0.0 {
            lo = q;
        } else if error < 0.0 {
            hi = q;
        } else {
            break;
        }
    }
    let impact = impact(periapsis);
    Arrival {
        impact,
        angle: (impact * redshift_factor(OBSERVER) / OBSERVER).asin(),
        travel: integrate(periapsis, |x| x * x / (1.0 - 2.0 / x)),
        periapsis,
    }
}

// Positive nodes and weights for 16-point Gauss–Legendre quadrature on [-1,1].
const GAUSS: [(f64, f64); 8] = [
    (0.095_012_509_837_637_44, 0.189_450_610_455_068_5),
    (0.281_603_550_779_258_9, 0.182_603_415_044_923_6),
    (0.458_016_777_657_227_4, 0.169_156_519_395_002_54),
    (0.617_876_244_402_643_8, 0.149_595_988_816_576_74),
    (0.755_404_408_355_003, 0.124_628_971_255_533_88),
    (0.865_631_202_387_831_8, 0.095_158_511_682_492_79),
    (0.944_575_023_073_232_6, 0.062_253_523_938_647_89),
    (0.989_400_934_991_649_9, 0.027_152_459_411_754_096),
];

/// Integrate weight(x) dx / sqrt(x (x³ - b²x + 2b²)) over both legs.
/// For q = x_min the cubic is (x-q) [(x-q)(x+2q) + 2q²(q-3)/(q-2)].
/// Setting x = q + u² cancels the singularity analytically; using u² directly
/// in the residual quadratic avoids subtracting almost equal radii.
fn integrate(q: f64, weight: impl Fn(f64) -> f64) -> f64 {
    let constant = 2.0 * q * q * (q - 3.0) / (q - 2.0);
    let sample = |u: f64| {
        let offset = u * u;
        let x = q + offset;
        let quadratic = offset * (x + 2.0 * q) + constant;
        2.0 * weight(x) / (x * quadratic).sqrt()
    };
    let mut total = 0.0;
    for endpoint in [OBSERVER, EMITTER] {
        // Two equal panels on [0, sqrt(endpoint - q)] for each smooth leg.
        let half_width = 0.25 * (endpoint - q).sqrt();
        for center in [half_width, 3.0 * half_width] {
            let mut sum = 0.0;
            for &(node, w) in &GAUSS {
                let step = half_width * node;
                sum += w * (sample(center - step) + sample(center + step));
            }
            total += half_width * sum;
        }
    }
    total
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI, SQRT_2};

    #[test]
    fn both_images_turn_outside_the_photon_sphere() {
        let Flash { a, b, .. } = solve();
        assert!(b.periapsis < a.periapsis && b.angle < a.angle);
        for (image, degrees) in [(a, 170.0_f64), (b, 190.0_f64)] {
            let q = image.periapsis;
            assert!((3.0..OBSERVER).contains(&q));
            assert!(image.angle > FRAC_PI_4 && image.angle < FRAC_PI_2);
            assert!((q * q * q - image.impact.powi(2) * (q - 2.0)).abs() < 1e-12);
            let sweep = image.impact * integrate(q, |_| 1.0);
            assert!((sweep - degrees.to_radians()).abs() < 1e-13);
        }
    }

    #[test]
    fn observer_measures_blueshift_and_a_positive_proper_delay() {
        let Flash { a, b, delay, g } = solve();
        assert!((g - 5.0_f64.sqrt() / 2.0).abs() < 1e-15);
        assert!(a.travel > 0.0 && b.travel > a.travel);
        assert!(delay > PI * SQRT_2 / 3.0 && delay < 2.0 * PI / 3.0);
        // Fermat's relation dT/dφ = |b| bounds the delay more tightly since
        // the impact parameter decreases throughout this range of sweeps.
        let mean_impact = delay / ((2.0_f64 / 3.0).sqrt() * 20.0_f64.to_radians());
        assert!(b.impact < mean_impact && mean_impact < a.impact);
    }
}
