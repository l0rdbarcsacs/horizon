//! Independent checks for HORIZON in units G = c = M = 1.
//!
//! HZ-001 uses a boundary-value solution in Carlson symmetric integrals.
//! The Kerr contour instead follows from the double root of the separated
//! radial potential. Neither calculation calls the numerical ray tracer.

mod elliptic;

use astro_float::{ctx::Context, expr, BigFloat, Consts, RoundingMode};
use serde::Serialize;
use std::sync::LazyLock;

const BITS: usize = 192;
const ROUND: RoundingMode = RoundingMode::ToEven;

fn context() -> Context {
    Context::new(
        BITS,
        ROUND,
        Consts::new().expect("constant cache"),
        -8192,
        8192,
    )
}

// BigFloat has no direct conversion to f64. Round only at the API boundary.
fn binary64(value: &BigFloat) -> f64 {
    value.to_string().parse().expect("decimal BigFloat")
}

/// One unwrapped image of the static flash, with positive angular magnitudes.
#[derive(Debug, Serialize)]
pub struct Image {
    /// Conserved |Lz|/E.
    pub impact: BigFloat,
    /// Local angle in radians from the inward direction at r = 6.
    pub angle: BigFloat,
    /// Elapsed Schwarzschild coordinate time, in GM/c³.
    pub travel: BigFloat,
    /// Radius of the radial turning point, in GM/c².
    pub periapsis: BigFloat,
    /// Signed mismatch of the integrated sweep and target angle, in radians.
    pub residual: BigFloat,
}

/// HZ-001 diagnostics, retained at working precision rather than rounded to f64.
#[derive(Debug, Serialize)]
pub struct Flash {
    /// Short arc, 170 degrees.
    pub a: Image,
    /// Long arc, 190 degrees.
    pub b: Image,
    /// Proper arrival time difference B − A at the observer, in GM/c³.
    pub delay: BigFloat,
    /// Received frequency divided by emitted frequency for both images.
    pub g: BigFloat,
}

struct Leg {
    s: BigFloat,
    x: BigFloat,
    y: BigFloat,
    factor: BigFloat,
    sweep: BigFloat,
}

impl Leg {
    // u = 1/r, (du/dφ)² = P(u) = b⁻² - u² + 2u³. The middle root m
    // is 1/r_min. Let left and right be its distances from the other
    // two roots. For the endpoint s, t = (m-s)/(m-u) - 1 maps the leg
    // to [0,∞) and dφ to factor dt/(2 sqrt((t+x)(t+y)(t+1))).
    fn new(m: &BigFloat, radius: i32, ctx: &mut Context) -> Self {
        let s = expr!(1 / radius, &mut *ctx);
        let span = expr!(sqrt((1 / 2 - m) * (1 / 2 + 3 * m)), &mut *ctx);
        let left = expr!((3 * m - 1 / 2 + span) / 2, &mut *ctx);
        let right = expr!((1 / 2 - 3 * m + span) / 2, &mut *ctx);
        let x = expr!(1 - (m - s) / left, &mut *ctx);
        let y = expr!(1 + (m - s) / right, &mut *ctx);
        let factor = expr!(sqrt(2 * (m - s) / (left * right)), &mut *ctx);
        let rf = elliptic::symmetric(x.clone(), y.clone(), None);
        let sweep = factor.mul(&rf, BITS, ROUND);
        Self {
            s,
            x,
            y,
            factor,
            sweep,
        }
    }

    // Integral of dφ/(t+pole).
    fn moment(&self, pole: BigFloat) -> BigFloat {
        let rj = elliptic::symmetric(self.x.clone(), self.y.clone(), Some(pole));
        self.factor
            .mul(&rj, BITS, ROUND)
            .div(&BigFloat::from(3), BITS, ROUND)
    }

    // b dt_coord/dφ = u⁻² + 2/u + 4/(1-2u). Reduce the double pole
    // using d(sqrt(P)/u)/du = (u - 1/(b²u²))/sqrt(P), including the
    // nonzero endpoint term. Only three simple Carlson moments remain.
    fn travel(&self, m: &BigFloat, b: &BigFloat, ctx: &mut Context) -> BigFloat {
        let s = &self.s;
        let phi = &self.sweep;
        let h = expr!(m - s, &mut *ctx);
        let f = expr!(1 - 2 * m, &mut *ctx);
        let j1 = self.moment(BigFloat::from(1));
        let j0 = self.moment(expr!(s / m, &mut *ctx));
        let jh = self.moment(expr!((1 - 2 * s) / f, &mut *ctx));
        let edge = expr!(sqrt(1 / (b * b) - s * s * (1 - 2 * s)) / s, &mut *ctx);
        let double = expr!(b * (m * phi - h * j1 + edge), &mut *ctx);
        let simple = expr!(2 * (phi + h * j0 / m) / m, &mut *ctx);
        let horizon = expr!(4 * (phi - 2 * h * jh / f) / f, &mut *ctx);
        expr!(double + (simple + horizon) / b, &mut *ctx)
    }
}

fn image(degrees: i32, ctx: &mut Context) -> Image {
    let target = expr!(degrees * pi / 180, &mut *ctx);
    // Both arcs lie on the exterior turning branch, between m=1/5
    // and m=1/4. Secant iteration needs only angular integrals.
    let mut previous = expr!(1 / 5, &mut *ctx);
    let mut m = expr!(1 / 4, &mut *ctx);
    let mut last: Option<BigFloat> = None;
    for _ in 0..20 {
        let source = Leg::new(&m, 12, ctx);
        let observer = Leg::new(&m, 6, ctx);
        let residual = source
            .sweep
            .add(&observer.sweep, BITS, ROUND)
            .sub(&target, BITS, ROUND);
        if residual.is_zero() || residual.exponent().is_some_and(|exp| exp <= -124) {
            let impact = expr!(1 / (m * sqrt(1 - 2 * m)), &mut *ctx);
            let angle = expr!(asin(impact * sqrt(2 / 3) / 6), &mut *ctx);
            let travel = source.travel(&m, &impact, ctx).add(
                &observer.travel(&m, &impact, ctx),
                BITS,
                ROUND,
            );
            return Image {
                impact,
                angle,
                travel,
                periapsis: m.reciprocal(BITS, ROUND),
                residual,
            };
        }
        if let Some(old) = last {
            let next = expr!(m - residual * (m - previous) / (residual - old), &mut *ctx);
            previous = m;
            m = next;
        } else {
            std::mem::swap(&mut previous, &mut m);
        }
        last = Some(residual);
    }
    panic!("HZ-001 angular boundary condition failed to converge");
}

/// Solve the fixed HZ-001 experiment once, at 192-bit working precision.
/// The two legs are integrated independently of the real-time solver.
#[must_use]
pub fn flash() -> &'static Flash {
    static RESULT: LazyLock<Flash> = LazyLock::new(|| {
        let mut ctx = context();
        let a = image(170, &mut ctx);
        let b = image(190, &mut ctx);
        let interval = b.travel.sub(&a.travel, BITS, ROUND);
        let delay = expr!(interval * sqrt(1 - 2 / 6), &mut ctx);
        let g = expr!(sqrt((1 - 2 / 12) / (1 - 2 / 6)), &mut ctx);
        Flash { a, b, delay, g }
    });
    &RESULT
}

/// HZ-001 proper delay B − A in GM/c³, rounded to binary64 for the CLI.
#[must_use]
pub fn delay() -> f64 {
    binary64(&flash().delay)
}

/// Angular radius (radians) of the Schwarzschild shadow on the sky of a
/// static observer. Inside the photon sphere it exceeds a hemisphere.
/// Returns NaN where a static exterior observer does not exist.
#[must_use]
pub fn shadow_angle(radius: f64) -> f64 {
    if !radius.is_finite() || radius <= 2.0 {
        return f64::NAN;
    }
    let mut ctx = context();
    // Factor the critical radial potential instead of subtracting nearly
    // equal squared sines at r = 3.
    let angle = if radius == 3.0 {
        expr!(pi / 2, &mut ctx)
    } else {
        let offset = expr!(radius - 3, &mut ctx).abs();
        let acute = expr!(
            atan(sqrt(27 * (radius - 2) / (radius + 6)) / offset),
            &mut ctx
        );
        if radius < 3.0 {
            expr!(pi - acute, &mut ctx)
        } else {
            acute
        }
    };
    binary64(&angle)
}

/// Upper half of the shadow contour in a radially inward, unboosted ZAMO
/// camera. Divide `x,y` by tan(vertical FOV / 2) for normalized trace inputs;
/// reflection across the horizontal axis gives the other polar sign.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct CriticalPoint {
    /// Tangent coordinate toward increasing azimuth.
    pub x: f64,
    /// Tangent coordinate toward decreasing polar angle.
    pub y: f64,
    /// Future-directed photon Lz/E.
    pub xi: f64,
    /// Carter constant Q/E².
    pub eta: f64,
}

/// Project the spherical photon orbit at `orbit` onto the sky at finite
/// `radius` and polar `inclination` (radians). Returns None for inadmissible
/// or invisible orbits or an observer at or inside the orbit. At zero spin
/// the degenerate r=3 family is represented by its vertical meridian.
#[must_use]
pub fn critical_point(
    spin: f64,
    orbit: f64,
    radius: f64,
    inclination: f64,
) -> Option<CriticalPoint> {
    if !(-1.0..=1.0).contains(&spin)
        || !(orbit > 1.0 && orbit <= 4.0)
        || !radius.is_finite()
        || radius <= orbit
        || !(inclination > 0.0 && inclination < std::f64::consts::PI)
    {
        return None;
    }
    let mut ctx = context();
    let a2 = expr!(spin * spin, &mut ctx);
    // Solve R(orbit) = R'(orbit) = 0 on the non-principal branch.
    let (xi, eta) = if spin == 0.0 {
        if orbit != 3.0 {
            return None;
        }
        (BigFloat::from(0), BigFloat::from(27))
    } else {
        let delta = expr!(orbit * (orbit - 2) + a2, &mut ctx);
        if delta.is_negative() || delta.is_zero() {
            return None;
        }
        let xi = expr!(
            (orbit * orbit + a2 - 2 * orbit * delta / (orbit - 1)) / spin,
            &mut ctx
        );
        let eta = expr!(
            4 * orbit * orbit * delta / ((orbit - 1) * (orbit - 1)) - (xi - spin) * (xi - spin),
            &mut ctx
        );
        (xi, eta)
    };
    let sine = expr!(sin(inclination), &mut ctx);
    let cosine = expr!(cos(inclination), &mut ctx);
    let polar = expr!(
        eta + cosine * cosine * (a2 - xi * xi / (sine * sine)),
        &mut ctx
    );
    if polar.is_negative() || eta.is_negative() {
        return None;
    }

    let delta = expr!(radius * (radius - 2) + a2, &mut ctx);
    let sigma = expr!(radius * radius + a2 * cosine * cosine, &mut ctx);
    let sum = expr!(radius * radius + a2, &mut ctx);
    let area = expr!(sum * sum - a2 * delta * sine * sine, &mut ctx);
    let radial = expr!(
        (radius - orbit)
            * (radius - orbit)
            * (radius * radius + 2 * radius * orbit - a2 * eta / (orbit * orbit)),
        &mut ctx
    );
    // Ratios of orthonormal spatial momenta cancel the local energy.
    // Horizontal sight is opposite to the future-directed photon momentum.
    let x = expr!(-xi * sigma * sqrt(delta / (area * radial)) / sine, &mut ctx);
    let y = expr!(sqrt(polar * delta / radial), &mut ctx);
    Some(CriticalPoint {
        x: binary64(&x),
        y: binary64(&y),
        xi: binary64(&xi),
        eta: binary64(&eta),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use horizon_physics::{
        ray::{trace, Fate},
        Camera,
    };
    use std::f64::consts::PI;

    #[test]
    fn flash_matches_both_paths_and_observer_clock() {
        let reference = flash();
        let actual = horizon_physics::flash::solve();
        assert!((PI * 2f64.sqrt() / 3.0..2.0 * PI / 3.0).contains(&delay()));
        assert!((actual.delay - delay()).abs() < 1e-6);
        assert!((actual.g - binary64(&reference.g)).abs() < 1e-13);
        assert!((actual.g - 5f64.sqrt() / 2.0).abs() < 1e-13);
        for (ray, expected) in [(actual.a, &reference.a), (actual.b, &reference.b)] {
            assert!(binary64(&expected.residual).abs() < 1e-36);
            assert!((ray.impact - binary64(&expected.impact)).abs() < 1e-7);
            assert!((ray.periapsis - binary64(&expected.periapsis)).abs() < 1e-7);
            assert!((ray.angle - binary64(&expected.angle)).abs() < 1e-7);
            assert!((ray.travel - binary64(&expected.travel)).abs() < 1e-6);
        }
    }

    #[test]
    fn schwarzschild_shadow_changes_branch_at_photon_sphere() {
        for radius in [2.01, 2.75, 3.0, 3.25, 6.0, 24.0, 1000.0] {
            let angle = shadow_angle(radius);
            assert!((angle - horizon_physics::shadow_angle(radius)).abs() < 5e-8);
            assert_eq!(angle > PI / 2.0, radius < 3.0);
            if radius > 3.0 {
                let point = critical_point(0.0, 3.0, radius, 0.9).unwrap();
                assert!((point.y.atan() - angle).abs() < 1e-14);
            }
        }
    }

    #[test]
    fn tracer_brackets_analytic_kerr_shadow() {
        for spin in [-0.998_f64, -0.5, 0.0, 0.65, 0.998] {
            let cam = Camera {
                spin,
                radius: 18.0,
                inclination: 1.15,
                ..Camera::default()
            };
            let scale = (cam.fov / 2.0).tan();
            for offset in [-0.6, 0.0, 0.6] {
                if spin == 0.0 && offset != 0.0 {
                    continue;
                }
                let orbit = 3.0 + offset * spin;
                let point = critical_point(spin, orbit, cam.radius, cam.inclination).unwrap();
                if offset == 0.0 {
                    assert!((point.xi + 2.0 * spin).abs() < 1e-13);
                    assert!((point.eta - 27.0).abs() < 1e-13);
                }
                for (factor, fate) in [(0.9998, Fate::Captured), (1.0002, Fate::Escaped)] {
                    let ray = trace(&cam, point.x * factor / scale, point.y * factor / scale);
                    assert_eq!(
                        ray.fate, fate,
                        "spin {spin}, orbit {orbit}, factor {factor}"
                    );
                    assert!((ray.lz / ray.energy - point.xi).abs() < 0.002);
                    assert!((ray.carter / ray.energy.powi(2) - point.eta).abs() < 0.02);
                }
            }
        }
    }
}
