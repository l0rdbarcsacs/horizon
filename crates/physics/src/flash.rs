//! The two shortest equatorial null paths between a static emitter and a
//! static observer on opposite sides of a Schwarzschild black hole.

use serde::Serialize;
use std::sync::{LazyLock, Mutex};

const EMITTER: f64 = 12.0;
const OBSERVER: f64 = 6.0;
const HZ_001: f64 = 170.0;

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
    /// Right image, sweeping the smaller angle (170° in HZ-001).
    pub a: Arrival,
    /// Left image, sweeping the remaining angle (190° in HZ-001).
    pub b: Arrival,
    /// Time B minus time A on the observer's clock, in GM/c³.
    pub delay: f64,
    /// Received frequency divided by emitted frequency, common to both paths.
    pub g: f64,
}

fn redshift_factor(r: f64) -> f64 {
    (1.0 - 2.0 / r).sqrt()
}

/// Fixed HZ-001 geometry, independent of the interactive experiment.
pub fn solve() -> Flash {
    static RESULT: LazyLock<Flash> = LazyLock::new(|| solve_pair(HZ_001));
    *RESULT
}

fn separation(degrees: f64) -> f64 {
    if degrees.is_finite() {
        degrees.clamp(145.0, 179.9)
    } else {
        HZ_001
    }
}

/// Solve for an emitter at the given azimuth in degrees. Finite angles are
/// clamped to [145°, 179.9°]; non-finite input selects HZ-001.
pub fn solve_at(separation_deg: f64) -> Flash {
    let degrees = separation(separation_deg);
    if degrees == HZ_001 {
        return solve();
    }

    // Keep just the current geometry across playback and timeline scrubbing.
    static LAST: Mutex<Option<(f64, Flash)>> = Mutex::new(None);
    let mut last = LAST.lock().unwrap();
    if let Some((angle, flash)) = *last {
        if degrees == angle {
            return flash;
        }
    }
    let flash = solve_pair(degrees);
    *last = Some((degrees, flash));
    flash
}

fn solve_pair(degrees: f64) -> Flash {
    let a = arrival(degrees.to_radians());
    let b = arrival((360.0 - degrees).to_radians());
    let clock = redshift_factor(OBSERVER);
    Flash {
        a,
        b,
        delay: (b.travel - a.travel) * clock,
        g: redshift_factor(EMITTER) / clock,
    }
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
        travel: integrate(periapsis, time_weight),
        periapsis,
    }
}

fn time_weight(r: f64) -> f64 {
    r * r / (1.0 - 2.0 / r)
}

/// Equatorial (r cos φ, r sin φ) in GM/c², with Schwarzschild coordinate
/// time since emission in GM/c³. Distances on this plot are not proper lengths.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct PathPoint {
    pub x: f64,
    pub y: f64,
    pub time: f64,
}

/// Future-directed branches A and B for the same geometry as [`solve_at`].
/// Sample once per geometry; playback interpolates by `PathPoint::time`.
pub fn paths(separation_deg: f64) -> [Vec<PathPoint>; 2] {
    let degrees = separation(separation_deg);
    let Flash { a, b, .. } = solve_at(degrees);
    let phi = degrees.to_radians();
    let (sin, cos) = phi.sin_cos();
    let source = PathPoint {
        x: EMITTER * cos,
        y: EMITTER * sin,
        time: 0.0,
    };
    [trace(a, source, phi, -1.0), trace(b, source, phi, 1.0)]
}

fn trace(image: Arrival, source: PathPoint, mut phi: f64, sign: f64) -> Vec<PathPoint> {
    const STEPS: usize = 96;
    let q = image.periapsis;
    let panel = quadrature(q, |r| [sign * image.impact, time_weight(r)]);
    let mut points = Vec::with_capacity(2 * STEPS + 1);
    points.push(source);
    let mut time = 0.0;

    // Signed u increases through zero at periapsis. Include the turn once
    // and use the boundary solution itself for the final reception event.
    for (start, end, count) in [
        (-(EMITTER - q).sqrt(), 0.0, STEPS),
        (0.0, (OBSERVER - q).sqrt(), STEPS - 1),
    ] {
        let du = (end - start) / STEPS as f64;
        for i in 1..=count {
            let u = start + i as f64 * du;
            let [dphi, dt] = panel(u - 0.5 * du, 0.5 * du);
            phi += dphi;
            time += dt;
            let r = q + u * u;
            let (sin, cos) = phi.sin_cos();
            points.push(PathPoint {
                x: r * cos,
                y: r * sin,
                time,
            });
        }
    }
    points.push(PathPoint {
        x: OBSERVER,
        y: 0.0,
        time: image.travel,
    });
    points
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
fn integrate(q: f64, weight: impl Fn(f64) -> f64) -> f64 {
    let panel = quadrature(q, |x| [weight(x)]);
    let mut total = 0.0;
    for endpoint in [OBSERVER, EMITTER] {
        // Two equal panels on [0, sqrt(endpoint - q)] for each smooth leg.
        let half_width = 0.25 * (endpoint - q).sqrt();
        for center in [half_width, 3.0 * half_width] {
            total += panel(center, half_width)[0];
        }
    }
    total
}

/// Build a panel integrator sharing the radial factor across all weights.
/// For q = x_min the cubic is (x-q) [(x-q)(x+2q) + 2q²(q-3)/(q-2)].
/// Setting x = q + u² cancels the singularity analytically; using u² directly
/// in the residual quadratic avoids subtracting almost equal radii.
fn quadrature<const N: usize>(
    q: f64,
    weight: impl Fn(f64) -> [f64; N],
) -> impl Fn(f64, f64) -> [f64; N] {
    let constant = 2.0 * q * q * (q - 3.0) / (q - 2.0);
    let sample = move |u: f64| {
        let offset = u * u;
        let x = q + offset;
        let quadratic = offset * (x + 2.0 * q) + constant;
        let denominator = (x * quadratic).sqrt();
        weight(x).map(|w| 2.0 * w / denominator)
    };
    move |center, half_width| {
        let mut sum = [0.0; N];
        for &(node, w) in &GAUSS {
            let step = half_width * node;
            let left = sample(center - step);
            let right = sample(center + step);
            for i in 0..N {
                sum[i] += w * (left[i] + right[i]);
            }
        }
        sum.map(|s| half_width * s)
    }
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
    fn editable_geometry_preserves_hz_001_and_bounds_invalid_input() {
        let reference = solve();
        let editable = solve_at(170.0);
        assert_eq!(editable.a.travel, reference.a.travel);
        assert_eq!(editable.b.travel, reference.b.travel);
        assert!((editable.delay * crate::tg(4_000_000.0) - 33.719_849_382_7).abs() < 1e-10);
        assert_eq!(solve_at(f64::NAN).delay, reference.delay);
        assert_eq!(solve_at(f64::INFINITY).delay, reference.delay);
        assert_eq!(solve_at(0.0).delay, solve_at(145.0).delay);
        assert_eq!(solve_at(180.0).delay, solve_at(179.9).delay);
    }

    #[test]
    fn images_arrive_closer_together_as_alignment_improves() {
        let mut previous = solve_at(145.0);
        for degrees in [150.0, 165.5, 170.0, 179.0, 179.8, 179.9] {
            let next = solve_at(degrees);
            assert!(next.a.travel > previous.a.travel);
            assert!(next.b.travel < previous.b.travel);
            assert!(next.delay > 0.0 && next.delay < previous.delay);
            let gap = (360.0 - 2.0 * degrees).to_radians();
            let mean_impact = next.delay / (gap * redshift_factor(OBSERVER));
            assert!(next.b.impact < mean_impact && mean_impact < next.a.impact);
            previous = next;
        }
    }

    #[test]
    fn coordinate_paths_share_emission_and_reach_each_reception() {
        for degrees in [145.0, 170.0, 179.9] {
            let Flash { a, b, .. } = solve_at(degrees);
            let [short, long] = paths(degrees);
            let (sin, cos) = degrees.to_radians().sin_cos();
            for (path, image, sign) in [(&short, a, -1.0), (&long, b, 1.0)] {
                let first = path.first().unwrap();
                let last = path.last().unwrap();
                assert_eq!(first.time, 0.0);
                assert!((first.x - EMITTER * cos).abs() < 1e-12);
                assert!((first.y - EMITTER * sin).abs() < 1e-12);
                assert_eq!((last.x, last.y, last.time), (OBSERVER, 0.0, image.travel));
                let turn = path
                    .iter()
                    .map(|p| p.x.hypot(p.y))
                    .fold(f64::INFINITY, f64::min);
                assert!((turn - image.periapsis).abs() < 1e-12);
                for pair in path.windows(2) {
                    let (p, q) = (pair[0], pair[1]);
                    assert!(q.time > p.time);
                    // L/E = r² dφ/dt / (1-2/r), estimated on each chord.
                    let r = 0.5 * (p.x.hypot(p.y) + q.x.hypot(q.y));
                    let cross = p.x * q.y - p.y * q.x;
                    let impact = cross / ((q.time - p.time) * (1.0 - 2.0 / r));
                    assert!((impact / image.impact - sign).abs() < 1e-3);
                }
            }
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
