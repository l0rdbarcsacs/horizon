//! High-order Taylor integration in past-directed Mino time. The geodesic
//! equations here are rational, so the solution coefficients follow by short
//! convolutions. The same polynomial provides dense output for every event.

use super::Orbit;

const ORDER: usize = 18;
const TOL: f64 = 2.0e-15;
const X: usize = 0;
const Z: usize = 3;
const T: usize = 4;
const DRAG: usize = 5;
const DIST: usize = 6;

#[derive(Clone, Copy)]
pub(super) struct State {
    pub x: f64,
    pub dx: f64,
    // BL unit position and tangent with the common frame-dragging rotation
    // removed. This representation has no singularity on the rotation axis.
    pub n: [f64; 3],
    pub dn: [f64; 3],
    pub t: f64,
    pub drag: f64,
    pub distance: f64,
}

pub(super) struct Step {
    c: [[f64; 7]; ORDER + 1],
    h: f64,
    outer_energy: Option<f64>,
    fraction: f64,
    pub error: f64,
}

impl Step {
    pub fn new(o: &Orbit, y: &State) -> Self {
        let x = y.x;
        let a2 = o.a * o.a;
        let ae2 = a2 * o.e * o.e;
        let angular = o.q + o.l * o.l;
        let linear = ae2 - angular;
        let cubic = -2.0 * a2 * o.q;
        let acc = x * (linear + x * (3.0 * o.k + x * cubic));
        // Keep both metric poles outside the expansion disk, even at a
        // radial turning point. The angular bound separates consecutive
        // equator crossings and makes signed azimuth increments unambiguous.
        let gap = x.min(o.xh - x);
        let rate2 = angular.abs() + 3.0 * ae2 + 6.0 * o.k * x + 3.0 * cubic.abs() * x * x;
        // Far outside the disk the radial variables are smooth through
        // x=0. Subtract the analytic clock/affine divergences and reach
        // the sky in a single dense step instead of chasing 1/x².
        let outer =
            o.e > 0.0 && x < 1.0 / 90.0 && y.dx < -0.9 * o.e && x * rate2.sqrt() < 0.08 * o.e;
        let h = if outer {
            1.1 * x / -y.dx
        } else {
            (0.58 / rate2.sqrt())
                .min(0.17 * gap / y.dx.abs())
                .min((0.14 * gap / acc.abs()).sqrt())
        };
        let mut c = [[0.0; 7]; ORDER + 1];
        c[0] = [x, y.n[0], y.n[1], y.n[2], y.t, y.drag, y.distance];
        c[1][..4].copy_from_slice(&[h * y.dx, h * y.dn[0], h * y.dn[1], h * y.dn[2]]);
        let mut x2 = [0.0; ORDER];
        let mut z2 = [0.0; ORDER];
        let mut d = [0.0; ORDER];
        let mut r2 = [0.0; ORDER];
        let mut w = [0.0; ORDER];
        let mut time = [0.0; ORDER];
        let mut denominator = [0.0; ORDER];
        let mut v = [0.0; ORDER];
        let delta = o.delta(x);
        let b = o.a * (o.a * o.e - o.l);
        for j in 0..ORDER {
            // Coefficient j of each product, in powers of s/h.
            for i in 0..=j {
                x2[j] += c[i][X] * c[j - i][X];
                z2[j] += c[i][Z] * c[j - i][Z];
            }
            if j + 2 <= ORDER {
                let mut x3 = 0.0;
                let mut nz2 = [0.0; 3];
                for i in 0..=j {
                    x3 += x2[i] * c[j - i][X];
                    for (k, value) in nz2.iter_mut().enumerate() {
                        *value += z2[i] * c[j - i][k + 1];
                    }
                }
                // x'' = (1/2) d[x^4 R(1/x)]/dx. No square-root branch
                // or division by a momentum, including at a double root.
                let scale = h * h / ((j + 1) * (j + 2)) as f64;
                c[j + 2][X] = scale * (linear * c[j][X] + 3.0 * o.k * x2[j] + cubic * x3);
                for (k, value) in nz2.iter().enumerate() {
                    let restoring = if k == 2 { linear } else { -angular };
                    c[j + 2][k + 1] = scale * (restoring * c[j][k + 1] - 2.0 * ae2 * value);
                }
            }
            // Formal series division: D=Delta/r², W=P/Delta-E,
            // time=(E+W)/x. Then -dt/ds=E Sigma+2 time.
            d[j] = a2 * x2[j] - 2.0 * c[j][X];
            let mut spin = 2.0 * o.e * c[j][X] - o.a * o.l * x2[j];
            for i in 1..=j {
                spin -= d[i] * w[j - i];
            }
            w[j] = spin / delta;
            let scale = h / (j + 1) as f64;
            let e = if j == 0 { o.e } else { 0.0 };
            let (affine, clock) = if outer {
                // Pbar=P/r². Rationalize V=(Pbar+x')/x² as
                // D K/(Pbar-x'); evolve affine-r/E and t+r+2 ln r.
                denominator[j] = e + b * x2[j] - c[j + 1][X] / scale;
                let mut numerator = o.k * if j == 0 { delta } else { d[j] };
                for i in 1..=j {
                    numerator -= denominator[i] * v[j - i];
                }
                v[j] = numerator / denominator[0];
                let regular = v[j] - if j == 0 { b } else { 0.0 };
                let mut clock = 2.0 * (e + w[j]) - a2 * o.e * c[j][X];
                for i in 0..=j {
                    clock += c[i][X] * (v[j - i] - a2 * w[j - i]);
                }
                (regular / o.e + a2 * z2[j], clock)
            } else {
                let mut radius = if j == 0 { 1.0 } else { 0.0 };
                let mut clock = e + w[j];
                for i in 1..=j {
                    radius -= x2[i] * r2[j - i];
                    clock -= c[i][X] * time[j - i];
                }
                r2[j] = radius / x2[0];
                time[j] = clock / x;
                (r2[j] + a2 * z2[j], time[j])
            };
            c[j + 1][T] = -scale * (o.e * affine + 2.0 * clock);
            c[j + 1][DRAG] = -scale * o.a * w[j];
            c[j + 1][DIST] = scale * affine;
        }

        // Compare to the order-16 truncation. Bound the two terms separately
        // so alternating series and symmetry zeros cannot cancel the estimate.
        // Shrinking the interval requires no new coefficients.
        let speed = rate2.sqrt().max(o.e.abs());
        let mut tail: f64 = 0.0;
        for row in &c[ORDER - 1..] {
            for (k, coefficient) in row.iter().enumerate() {
                let weight = match k {
                    X => (1.0 / x).max(ORDER as f64 / (h * speed)),
                    1..=Z => (ORDER as f64 / (h * speed)).max(1.0),
                    _ => 1.0 / (1.0 + c[1][k].abs()),
                };
                tail = tail.max(coefficient.abs() * weight);
            }
        }
        let mut fraction = 1.0;
        let mut error = 2.0 * tail;
        if error > TOL {
            fraction = 0.95 * (TOL / error).powf(1.0 / (ORDER - 2) as f64);
            error *= fraction.powi((ORDER - 2) as i32);
        }
        Self {
            c,
            h,
            outer_energy: outer.then_some(o.e),
            fraction,
            error,
        }
    }

    pub fn endpoint(&self) -> State {
        self.at(self.fraction, None)
    }

    fn at(&self, f: f64, radius_event: Option<f64>) -> State {
        let mut y = self.c[ORDER];
        let mut dy = [0.0; 4];
        for row in self.c[..ORDER].iter().rev() {
            for (i, rate) in dy.iter_mut().enumerate() {
                *rate = *rate * f + y[i];
            }
            for (value, coefficient) in y.iter_mut().zip(row) {
                *value = *value * f + coefficient;
            }
        }
        // Use the exact event radius in the divergent primitives: the
        // polynomial for x itself suffers cancellation close to infinity.
        if let Some(x) = radius_event {
            y[X] = x;
        }
        if let Some(e) = self.outer_energy {
            // A trial endpoint beyond infinity is only used to bracket
            // the finite sky event. Restore the primitives on the BL side.
            if y[X] > 0.0 {
                let dr = y[X].recip() - self.c[0][X].recip();
                y[DIST] += dr / e;
                y[T] -= dr + 2.0 * (self.c[0][X] / y[X]).ln();
            }
        }
        State {
            x: y[X],
            dx: dy[X] / self.h,
            n: [y[1], y[2], y[Z]],
            dn: [dy[1] / self.h, dy[2] / self.h, dy[Z] / self.h],
            t: y[T],
            drag: y[DRAG],
            distance: y[DIST],
        }
    }

    pub fn radius_event(&self, inverse_radius: f64) -> State {
        self.root(X, inverse_radius)
    }

    pub fn equator_event(&self) -> State {
        self.root(Z, 0.0)
    }

    // The caller has established a sign bracket. Newton is fast at simple
    // roots; retain the bracket for nearly grazing intersections.
    fn root(&self, component: usize, target: f64) -> State {
        let (mut lo, mut hi) = (0.0, self.fraction);
        let negative = self.c[0][component] < target;
        let mut f = hi;
        for _ in 0..56 {
            let mut value = self.c[ORDER][component];
            let mut slope = 0.0;
            for row in self.c[..ORDER].iter().rev() {
                slope = slope * f + value;
                value = value * f + row[component];
            }
            let diff = value - target;
            if diff == 0.0 {
                break;
            }
            if (diff < 0.0) == negative {
                lo = f;
            } else {
                hi = f;
            }
            let next = f - diff / slope;
            if next == f {
                break;
            }
            f = if lo < next && next < hi {
                next
            } else {
                0.5 * (lo + hi)
            };
        }
        self.at(f, (component == X).then_some(target))
    }
}
