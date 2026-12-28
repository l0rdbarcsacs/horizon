//! Carlson symmetric integrals for the two finite legs of a turning ray.
//! All three arguments are positive; the third starts at one. No evaluation
//! of a singular radial integrand, including at the turning point, is needed.

use super::{BigFloat, BITS, ROUND};

/// RC(alpha², alpha² - d). For our poles p <= x or z <= p <= y, so
/// d = (x-p)(y-p)(z-p) >= 0. Expanding the integral on [0,1] gives
/// sum (d/alpha²)^k / (2k+1), divided by alpha. The ratio is small on
/// both HZ-001 legs and shrinks by roughly 64 per duplication.
fn rc(alpha: &BigFloat, d: BigFloat) -> BigFloat {
    if d.is_zero() {
        return alpha.reciprocal(BITS, ROUND);
    }
    let ratio = d.div(&alpha.mul(alpha, BITS, ROUND), BITS, ROUND);
    let mut sum = BigFloat::from(1);
    let mut power = ratio.clone();
    for k in 1..=128 {
        if power.exponent().is_some_and(|exp| exp < -150) {
            return sum.div(alpha, BITS, ROUND);
        }
        let term = power.div(&BigFloat::from(2 * k + 1), BITS, ROUND);
        sum = sum.add(&term, BITS, ROUND);
        power = power.mul(&ratio, BITS, ROUND);
    }
    panic!("Carlson RC series outside the HZ-001 convergence range");
}

/// RF(x,y,1) when `pole` is None, RJ(x,y,1,p) otherwise. Carlson's
/// duplication identities preserve RF and split RJ into 3 RC + RJ'/4.
/// Differences shrink by 4 each round. At the weighted mean the linear
/// Taylor term vanishes, leaving an error of order (4^-36)^2 on these legs.
pub(super) fn symmetric(mut x: BigFloat, mut y: BigFloat, mut pole: Option<BigFloat>) -> BigFloat {
    let mut z = BigFloat::from(1);
    let quarter = BigFloat::from(0.25);
    let mut scale = BigFloat::from(1);
    let mut sum = BigFloat::new(BITS);
    for _ in 0..36 {
        let sx = x.sqrt(BITS, ROUND);
        let sy = y.sqrt(BITS, ROUND);
        let sz = z.sqrt(BITS, ROUND);
        let xy = sx.mul(&sy, BITS, ROUND);
        let pair = sx.add(&sy, BITS, ROUND);
        let lambda = xy.add(&pair.mul(&sz, BITS, ROUND), BITS, ROUND);
        let advance = |v: &BigFloat| v.add(&lambda, BITS, ROUND).mul(&quarter, BITS, ROUND);
        if let Some(p) = &mut pole {
            let alpha = pair.add(&sz, BITS, ROUND).mul(p, BITS, ROUND).add(
                &xy.mul(&sz, BITS, ROUND),
                BITS,
                ROUND,
            );
            let d = x
                .sub(p, BITS, ROUND)
                .mul(&y.sub(p, BITS, ROUND), BITS, ROUND)
                .mul(&z.sub(p, BITS, ROUND), BITS, ROUND);
            sum = sum.add(&scale.mul(&rc(&alpha, d), BITS, ROUND), BITS, ROUND);
            scale = scale.mul(&quarter, BITS, ROUND);
            *p = advance(p);
        }
        x = advance(&x);
        y = advance(&y);
        z = advance(&z);
    }
    let total = x.add(&y, BITS, ROUND).add(&z, BITS, ROUND);
    let three = BigFloat::from(3);
    if let Some(p) = pole {
        let mean =
            total
                .add(&p, BITS, ROUND)
                .add(&p, BITS, ROUND)
                .div(&BigFloat::from(5), BITS, ROUND);
        let denominator = mean.mul(&mean.sqrt(BITS, ROUND), BITS, ROUND);
        sum.mul(&three, BITS, ROUND)
            .add(&scale.div(&denominator, BITS, ROUND), BITS, ROUND)
    } else {
        three.div(&total, BITS, ROUND).sqrt(BITS, ROUND)
    }
}
