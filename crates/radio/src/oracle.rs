//! Calibrated complex-visibility inference. The sampling coordinates are
//! independent uniforms on the unit cube: linear in M/M₀ and signed spin,
//! linear in −cos(i) for an isotropic orientation truncated to 15°–85°.
//! Distance, flux, position angle and phase center are fixed by the model.
use crate::{model::Atlas, Interval, Observation, Posterior, Source, Target, Visibility};

/// Independent Gaussian atlas discrepancy allowance per quadrature in Jy,
/// added in quadrature to the reported thermal RMS. This fixed 1.5% of the
/// compact flux is a modeling assumption, not a measured error covariance.
pub const MODEL_SIGMA: f64 = 0.015;
const CHAINS: usize = 4;
const WARMUP: usize = 192;
const COS_MIN_ANGLE: f64 = 0.965_925_826_289_068_3; // cos(15°)
const COS_SPAN: f64 = COS_MIN_ANGLE - 0.087_155_742_747_658_14; // minus cos(85°)
type Point = [f64; 3];

fn decode(x: Point, target: Target) -> Source {
    Source {
        mass_solar: (0.7 + 0.6 * x[0]) * target.mass_scale(),
        spin: 1.8 * (x[1] - 0.5),
        inclination_deg: (COS_MIN_ANGLE - COS_SPAN * x[2])
            .acos()
            .to_degrees()
            .clamp(15., 85.),
    }
}

fn encode(s: Source, target: Target) -> Point {
    [
        (s.mass_solar / target.mass_scale() - 0.7) / 0.6,
        s.spin / 1.8 + 0.5,
        (COS_MIN_ANGLE - s.inclination_deg.to_radians().cos()) / COS_SPAN,
    ]
    .map(|x| x.clamp(0., 1.))
}

struct Row<'a> {
    sample: &'a Visibility,
    weight: f64,
}

fn prepare(obs: &Observation) -> Result<Vec<Row<'_>>, String> {
    obs.validate()?;
    let mut rows = Vec::with_capacity(obs.samples.len());
    let (mut uu, mut uv, mut vv) = (0., 0., 0.);
    for s in &obs.samples {
        uu += s.u * s.u;
        uv += s.u * s.v;
        vv += s.v * s.v;
        rows.push(Row {
            sample: s,
            weight: 1. / (s.sigma.powi(2) + MODEL_SIGMA.powi(2)),
        });
    }
    if rows.len() < 3 || uu * vv - uv * uv <= 1e-10 * (uu + vv).powi(2) {
        return Err(
            "Inference requires at least three independent samples spanning the u–v plane".into(),
        );
    }
    // One measurement per physical baseline and time, irrespective of ordering.
    let baseline = |s: &Visibility| (s.a.min(s.b), s.a.max(s.b), s.hour);
    rows.sort_unstable_by(|a, b| baseline(a.sample).partial_cmp(&baseline(b.sample)).unwrap());
    if rows
        .windows(2)
        .any(|p| baseline(p[0].sample) == baseline(p[1].sample))
    {
        return Err(
            "Repeated station pair at the same time; supply independent visibilities".into(),
        );
    }
    // Reject copies even if relabeled. Different noisy measurements at the
    // same spatial frequency need not be copies. All inputs are finite here.
    let canonical = |s: &Visibility| {
        if s.u < 0. || (s.u == 0. && s.v < 0.) {
            (-s.u, -s.v, s.re, -s.im)
        } else {
            (s.u, s.v, s.re, s.im)
        }
    };
    rows.sort_unstable_by(|a, b| {
        canonical(b.sample)
            .partial_cmp(&canonical(a.sample))
            .unwrap()
    });
    if rows
        .windows(2)
        .any(|p| canonical(p[0].sample) == canonical(p[1].sample))
    {
        return Err(
            "Duplicate or conjugate copy of a visibility; include only measured baselines".into(),
        );
    }
    Ok(rows)
}

struct Likelihood<'a, F> {
    rows: Vec<Row<'a>>,
    target: Target,
    predict: F,
}

impl<F: Fn(Source, f64, f64) -> [f64; 2]> Likelihood<'_, F> {
    // The normalization is independent of x. Partial chi-square is a lower
    // bound: an early rejection here changes neither the grid nor the chain.
    fn chi2(&self, x: Point, cutoff: f64) -> f64 {
        if !x.iter().all(|v| (0.0..=1.0).contains(v)) {
            return f64::INFINITY;
        }
        let source = decode(x, self.target);
        let mut sum = 0.;
        for row in &self.rows {
            let s = row.sample;
            let [re, im] = (self.predict)(source, s.u, s.v);
            sum += row.weight * ((s.re - re).powi(2) + (s.im - im).powi(2));
            if sum > cutoff {
                return f64::INFINITY;
            }
        }
        sum
    }

    fn grid(&self, start: Option<Source>) -> (Point, f64) {
        let mut best = start.map_or([0.5; 3], |s| encode(s, self.target));
        let mut cost = self.chi2(best, f64::INFINITY);
        // A supplied accelerator result competes on the exact same likelihood.
        // Refine in the joint space: mass and spin can be strongly correlated.
        for level in 0..=6 {
            let (center, radius) = if level == 0 { ([0.5; 3], 4) } else { (best, 1) };
            let step = 0.125 / f64::from(1 << level);
            for i in -radius..=radius {
                for j in -radius..=radius {
                    for k in -radius..=radius {
                        let offset = [i, j, k];
                        let x = std::array::from_fn(|d| center[d] + f64::from(offset[d]) * step);
                        if x == best {
                            continue;
                        }
                        let next = self.chi2(x, cost);
                        if next < cost {
                            cost = next;
                            best = x;
                        }
                    }
                }
            }
        }
        (best, cost)
    }

    // A narrow ridge can run between grid points. Project the Gauss–Newton
    // step onto the cube only in this search, then backtrack on actual χ².
    fn refine(&self, mut center: Point, mut cost: f64) -> (Point, Metric) {
        let (mut metric, mut rhs) = self.linearize(center);
        'refine: for _ in 0..8 {
            let delta = metric.solve(rhs);
            let mut trial = std::array::from_fn(|i| (center[i] + delta[i]).clamp(0., 1.));
            for _ in 0..8 {
                if trial == center {
                    break;
                }
                let next = self.chi2(trial, cost);
                if next < cost {
                    center = trial;
                    cost = next;
                    (metric, rhs) = self.linearize(center);
                    continue 'refine;
                }
                trial = std::array::from_fn(|i| trial[i].midpoint(center[i]));
            }
            break;
        }
        (center, metric)
    }

    // Accumulate JᵀWJ and JᵀWr together in prior coordinates. The inverse
    // variance of a unit uniform damps weak directions, not the likelihood.
    fn linearize(&self, center: Point) -> (Metric, Point) {
        let source = decode(center, self.target);
        let probes: [(Source, Source, f64); 3] = std::array::from_fn(|d| {
            let mut lo = center;
            let mut hi = center;
            lo[d] = (lo[d] - 0.002).max(0.);
            hi[d] = (hi[d] + 0.002).min(1.);
            (
                decode(lo, self.target),
                decode(hi, self.target),
                1. / (hi[d] - lo[d]),
            )
        });
        let mut p = [[12., 0., 0.], [0., 12., 0.], [0., 0., 12.]];
        let mut rhs = [0.; 3];
        for row in &self.rows {
            let s = row.sample;
            let [re, im] = (self.predict)(source, s.u, s.v);
            let residual = [s.re - re, s.im - im];
            let jac = probes.map(|(lo, hi, scale)| {
                let a = (self.predict)(lo, s.u, s.v);
                let b = (self.predict)(hi, s.u, s.v);
                [(b[0] - a[0]) * scale, (b[1] - a[1]) * scale]
            });
            for i in 0..3 {
                rhs[i] += row.weight * (jac[i][0] * residual[0] + jac[i][1] * residual[1]);
                for j in i..3 {
                    p[i][j] += row.weight * (jac[i][0] * jac[j][0] + jac[i][1] * jac[j][1]);
                }
            }
        }
        (Metric::new(p), rhs)
    }
}

// Upper Cholesky factor R of the regularized precision, RᵀR = P.
struct Metric {
    a: f64,
    b: f64,
    c: f64,
    d: f64,
    e: f64,
    f: f64,
}

impl Metric {
    fn new(p: [Point; 3]) -> Self {
        let a = p[0][0].sqrt();
        let b = p[0][1] / a;
        let c = p[0][2] / a;
        let d = (p[1][1] - b * b).sqrt();
        let e = (p[1][2] - b * c) / d;
        let f = (p[2][2] - c * c - e * e).sqrt();
        Self { a, b, c, d, e, f }
    }

    fn solve_upper(&self, rhs: Point) -> Point {
        let z = rhs[2] / self.f;
        let y = (rhs[1] - self.e * z) / self.d;
        let x = (rhs[0] - self.b * y - self.c * z) / self.a;
        [x, y, z]
    }

    // Solve Rᵀy = rhs, then Rδ = y.
    fn solve(&self, rhs: Point) -> Point {
        let x = rhs[0] / self.a;
        let y = (rhs[1] - self.b * x) / self.d;
        let z = (rhs[2] - self.c * x - self.e * y) / self.f;
        self.solve_upper([x, y, z])
    }

    fn draw(&self, center: Point, noise: Point, scale: f64) -> Point {
        let [x, y, z] = self.solve_upper(noise);
        [
            center[0] + scale * x,
            center[1] + scale * y,
            center[2] + scale * z,
        ]
    }

    fn distance2(&self, x: Point, center: Point) -> f64 {
        let [u, v, w] = std::array::from_fn(|i| x[i] - center[i]);
        (self.a * u + self.b * v + self.c * w).powi(2)
            + (self.d * v + self.e * w).powi(2)
            + (self.f * w).powi(2)
    }
}

// SplitMix64, open-interval uniforms and Box–Muller normals. Each chain has
// its own deterministic stream, including when the supplied seed is zero.
struct Rng(u64);

impl Rng {
    fn uniform(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut x = self.0;
        x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        (((x ^ (x >> 31)) >> 12) as f64 + 0.5) / ((1u64 << 52) as f64)
    }

    fn noise(&mut self) -> Point {
        let mut pair = || {
            let r = (-2. * self.uniform().ln()).sqrt();
            let (s, c) = (std::f64::consts::TAU * self.uniform()).sin_cos();
            (r * c, r * s)
        };
        let (a, b) = pair();
        [a, b, pair().0]
    }
}

/// Four Metropolis–Hastings chains; `draws` is the retained count per chain.
pub fn fit(
    obs: &Observation,
    atlas: &Atlas<'_>,
    seed: u32,
    draws: usize,
) -> Result<Posterior, String> {
    fit_with_start(obs, atlas, seed, draws, None)
}

/// Optional extra initial candidate, e.g. from an accelerated grid search.
/// Samples are chain-major, including repeated states after rejected proposals.
pub fn fit_with_start(
    obs: &Observation,
    atlas: &Atlas<'_>,
    seed: u32,
    draws: usize,
    start: Option<Source>,
) -> Result<Posterior, String> {
    sample(obs, seed, draws, start, |s, u, v| {
        atlas.predict(obs.target, s, u, v)
    })
}

fn sample(
    obs: &Observation,
    seed: u32,
    draws: usize,
    start: Option<Source>,
    predict: impl Fn(Source, f64, f64) -> [f64; 2],
) -> Result<Posterior, String> {
    pollster::block_on(sample_steps(
        obs,
        seed,
        draws,
        start,
        predict,
        async |_, _| Ok(()),
    ))
}

/// Same posterior as `fit`. A host can yield or cancel at a batch boundary
/// without restarting a chain or changing the RNG stream. Counts include warmup.
pub async fn fit_cooperative(
    obs: &Observation,
    atlas: &Atlas<'_>,
    seed: u32,
    draws: usize,
    checkpoint: impl AsyncFnMut(usize, usize) -> Result<(), String>,
) -> Result<Posterior, String> {
    sample_steps(
        obs,
        seed,
        draws,
        None,
        |s, u, v| atlas.predict(obs.target, s, u, v),
        checkpoint,
    )
    .await
}

async fn sample_steps(
    obs: &Observation,
    seed: u32,
    draws: usize,
    start: Option<Source>,
    predict: impl Fn(Source, f64, f64) -> [f64; 2],
    mut checkpoint: impl AsyncFnMut(usize, usize) -> Result<(), String>,
) -> Result<Posterior, String> {
    if !(128..=8192).contains(&draws) {
        return Err("Choose 128–8192 retained draws per chain".into());
    }
    if let Some(s) = start {
        s.validate(obs.target)?;
    }
    let model = Likelihood {
        rows: prepare(obs)?,
        target: obs.target,
        predict,
    };
    let (center, cost) = model.grid(start);
    let (mode, metric) = model.refine(center, cost);
    let mut samples = Vec::with_capacity(CHAINS * draws);
    let mut accepted = 0;
    let mut converged = true;
    for chain in 0..CHAINS {
        let mut rng = Rng((chain as u64) << 32 | u64::from(seed));
        // Disperse initial states, clipping only the starting point. Proposals
        // outside support are rejected, never projected or resampled.
        let mut x = metric.draw(mode, rng.noise(), 3.).map(|v| v.clamp(0., 1.));
        let mut cost = model.chi2(x, f64::INFINITY);
        let mut scale = 1.35;
        let mut kept_moves = 0;
        let steps = WARMUP + draws;
        for t in 0..steps {
            if t.is_multiple_of(32) {
                checkpoint(chain * steps + t, CHAINS * steps).await?;
            }
            let noise = rng.noise();
            // Alternate local random walks with an independence kernel. For
            // the latter include 2 log(q(old)/q(new)) in the chi² threshold.
            let independent = t % 4 == 0;
            let (trial, correction) = if independent {
                let width = 1.25;
                let next = metric.draw(mode, noise, width);
                (
                    next,
                    (metric.distance2(next, mode) - metric.distance2(x, mode)) / (width * width),
                )
            } else {
                (metric.draw(x, noise, scale), 0.)
            };
            let threshold = cost + correction - 2. * rng.uniform().ln();
            let next = model.chi2(trial, threshold);
            let moved = next <= threshold;
            if moved {
                x = trial;
                cost = next;
            }
            if t < WARMUP {
                // Robbins–Monro tuning stops completely before retention.
                if !independent {
                    let adjustment = (f64::from(moved) - 0.30) / ((t + 1) as f64).sqrt();
                    scale = (scale * adjustment.exp()).clamp(0.001, 10.);
                }
            } else {
                kept_moves += usize::from(moved);
                samples.push(decode(x, obs.target));
            }
        }
        accepted += kept_moves;
        converged &= (0.10..=0.75).contains(&(kept_moves as f64 / draws as f64));
    }
    let (mass_solar, rm) = summarize(&samples, |s| s.mass_solar)?;
    let (spin, rs) = summarize(&samples, |s| s.spin)?;
    let (inclination_deg, ri) = summarize(&samples, |s| s.inclination_deg)?;
    let r_hat = [rm, rs, ri];
    // A mixed chain is not a detection. Require the central 68% of each
    // marginal to cover less than half of its original prior probability.
    converged &= r_hat.iter().all(|&r| r <= 1.05)
        && mass_solar.high - mass_solar.low < 0.3 * obs.target.mass_scale()
        && spin.high - spin.low < 0.9
        && inclination_deg.low.to_radians().cos() - inclination_deg.high.to_radians().cos()
            < 0.5 * COS_SPAN;
    let best = Source {
        mass_solar: mass_solar.median,
        spin: spin.median,
        inclination_deg: inclination_deg.median,
    };
    let mut predicted = Vec::with_capacity(obs.samples.len());
    let mut residuals = Vec::with_capacity(obs.samples.len());
    let mut chi2 = 0.;
    for s in &obs.samples {
        let [re, im] = (model.predict)(best, s.u, s.v);
        let residual = [s.re - re, s.im - im];
        chi2 +=
            (residual[0].powi(2) + residual[1].powi(2)) / (s.sigma.powi(2) + MODEL_SIGMA.powi(2));
        predicted.push([re, im]);
        residuals.push(residual);
    }
    Ok(Posterior {
        best,
        mass_solar,
        spin,
        inclination_deg,
        acceptance: accepted as f64 / samples.len() as f64,
        reduced_chi2: chi2 / (2 * obs.samples.len() - 3) as f64,
        r_hat,
        samples,
        predicted,
        residuals,
        converged,
    })
}

fn summarize(
    samples: &[Source],
    value: impl Fn(&Source) -> f64,
) -> Result<(Interval, f64), String> {
    let mut ordered: Vec<_> = samples
        .iter()
        .enumerate()
        .map(|(i, s)| (value(s), i))
        .collect();
    ordered.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
    let quantile = |p: f64| {
        let x = p * (ordered.len() - 1) as f64;
        let i = x as usize;
        ordered[i].0 + x.fract() * (ordered[i + 1].0 - ordered[i].0)
    };
    let interval = Interval {
        low: quantile(0.16),
        median: quantile(0.5),
        high: quantile(0.84),
    };
    let mut scores = vec![0.; samples.len()];
    let location = split_r_hat(&ordered, &mut scores)?;
    for (v, _) in &mut ordered {
        *v = (*v - interval.median).abs();
    }
    ordered.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
    let scale = split_r_hat(&ordered, &mut scores)?;
    Ok((interval, location.max(scale)))
}

// Normal scores with average ranks for ties (including rejected steps).
// Inverse normal: Abramowitz & Stegun 26.2.23, absolute error < 4.5e-4.
fn normal_score(p: f64) -> f64 {
    if p == 0.5 {
        return 0.;
    }
    let t = (-2. * p.min(1. - p).ln()).sqrt();
    let z = t
        - ((0.010328 * t + 0.802853) * t + 2.515517)
            / (((0.001308 * t + 0.189269) * t + 1.432788) * t + 1.);
    z.copysign(p - 0.5)
}

fn split_r_hat(ordered: &[(f64, usize)], scores: &mut [f64]) -> Result<f64, String> {
    let mut first = 0;
    while first < ordered.len() {
        let mut end = first + 1;
        while end < ordered.len() && ordered[end].0 == ordered[first].0 {
            end += 1;
        }
        let rank = (first + end + 1) as f64 / 2.;
        let z = normal_score((rank - 0.375) / (scores.len() as f64 + 0.25));
        for &(_, i) in &ordered[first..end] {
            scores[i] = z;
        }
        first = end;
    }
    let draws = scores.len() / CHAINS;
    let half = draws / 2;
    let n = half as f64;
    let mut means = [0.; CHAINS * 2];
    let mut within = 0.;
    for (j, chain) in scores.chunks_exact(draws).enumerate() {
        for (k, part) in [&chain[..half], &chain[draws - half..]].iter().enumerate() {
            let mean = part.iter().sum::<f64>() / n;
            means[2 * j + k] = mean;
            within += part.iter().map(|x| (x - mean).powi(2)).sum::<f64>();
        }
    }
    let m = means.len() as f64;
    within /= m * (n - 1.);
    if within <= f64::EPSILON {
        return Err("No within-chain variation; cannot estimate a credible posterior".into());
    }
    let grand = means.iter().sum::<f64>() / m;
    let between = means.iter().map(|x| (x - grand).powi(2)).sum::<f64>() / (m - 1.);
    Ok(((n - 1.) / n + between / within).sqrt().max(1.))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SCHEMA;

    // Solvable calibrated experiment: each real component measures M/M₀;
    // the imaginary ones alternate between signed spin and cos(i).
    fn experiment() -> Observation {
        let samples = (0..16)
            .map(|i| Visibility {
                a: 0,
                b: 1,
                hour: i as f64 / 2.,
                u: 1. + i as f64 / 8.,
                v: if i % 2 == 0 { 1. } else { -1. },
                re: 1.12 + if i % 4 < 2 { 0.05 } else { -0.05 },
                im: if i % 2 == 0 { -0.31 } else { 0.52 },
                sigma: 0.05,
            })
            .collect();
        Observation {
            schema: SCHEMA.into(),
            target: Target::Sgra,
            frequency_ghz: 230.,
            samples,
        }
    }

    fn experiment_signal(s: Source, _: f64, v: f64) -> [f64; 2] {
        [
            s.mass_solar / Target::Sgra.mass_scale(),
            if v > 0. {
                s.spin
            } else {
                s.inclination_deg.to_radians().cos()
            },
        ]
    }

    #[test]
    fn summary_interpolates_p16_p50_p84_including_repeated_draws() {
        // Four chains of 128 draws. The stride permutes all 256 levels;
        // each accepted state is followed by one rejected proposal.
        let samples: [_; 4 * 128] = std::array::from_fn(|i| {
            let level = (17 * (i / 2) % 256) as f64;
            Source {
                mass_solar: 4e6 + 1e3 * level,
                spin: level / 256. - 0.5,
                inclination_deg: 20. + level / 4.,
            }
        });
        let (q, _) = summarize(&samples, |s| s.inclination_deg).unwrap();
        // Zero-based positions 81.76, 255.5 and 429.24 all straddle distinct levels.
        for (actual, expected) in [(q.low, 30.19), (q.median, 51.875), (q.high, 73.56)] {
            assert!((actual - expected).abs() < 1e-12, "{actual} vs {expected}");
        }
    }

    #[test]
    fn likelihood_and_reduced_chi2_add_atlas_variance_per_quadrature() {
        let mut obs = experiment();
        for (i, row) in obs.samples.iter_mut().enumerate() {
            row.sigma = if i % 4 < 2 { 0.01 } else { 0.04 };
        }
        // Four copies of each pair: equal real measurements, one imaginary
        // measurement of spin and one of cos(i). The atlas RMS is in Jy.
        let expected_chi2 = |s: Source| {
            let mass = s.mass_solar / obs.target.mass_scale();
            let imaginary =
                (s.spin + 0.31).powi(2) + (s.inclination_deg.to_radians().cos() - 0.52).powi(2);
            let pair = |re: f64, sigma: f64| {
                (2. * (re - mass).powi(2) + imaginary) / (sigma.powi(2) + 0.015_f64.powi(2))
            };
            4. * (pair(1.17, 0.01) + pair(1.07, 0.04))
        };

        let model = Likelihood {
            rows: prepare(&obs).unwrap(),
            target: obs.target,
            predict: experiment_signal,
        };
        let x = [0.5; 3];
        let cost = model.chi2(x, f64::INFINITY);
        let expected = expected_chi2(decode(x, obs.target));
        assert!(
            (cost - expected).abs() < 1e-12 * expected,
            "{cost} vs {expected}"
        );

        let posterior = sample(&obs, 2027, 1024, None, experiment_signal).unwrap();
        let reduced = posterior.reduced_chi2;
        let expected = expected_chi2(posterior.best) / 29.;
        assert!(
            (reduced - expected).abs() < 1e-12 * expected,
            "{reduced} vs {expected}"
        );
    }

    #[test]
    fn refinement_follows_a_correlated_off_grid_weighted_solution() {
        let mut obs = experiment();
        for (i, row) in obs.samples.iter_mut().enumerate() {
            let precise = i % 4 < 2;
            row.sigma = if precise { 0.01 } else { 0.04 };
            if row.v > 0. {
                row.im = if precise { -0.04 } else { -0.02 };
            }
        }
        let model = Likelihood {
            rows: prepare(&obs).unwrap(),
            target: obs.target,
            predict: |s, u, v| {
                let [mass, im] = experiment_signal(s, u, v);
                [mass - 0.7 * s.spin, if v > 0. { 0.1 * im } else { im }]
            },
        };
        let (grid, cost) = model.grid(None);
        let (mode, _) = model.refine(grid, cost);
        assert!(model.chi2(mode, f64::INFINITY) < cost);

        // In (M/M₀ − 0.7a, 0.1a, cos i) the three weighted means decouple.
        let w1 = 0.01_f64.hypot(0.015).powi(-2);
        let w2 = 0.04_f64.hypot(0.015).powi(-2);
        let mean = |a: f64, b: f64| (w1 * a + w2 * b) / (w1 + w2);
        let spin = mean(-0.04, -0.02) / 0.1;
        let mass = mean(1.17, 1.07) + 0.7 * spin;
        let s = decode(mode, obs.target);
        assert!((s.mass_solar / obs.target.mass_scale() - mass).abs() < 1e-6);
        assert!((s.spin - spin).abs() < 1e-6);
        assert!((s.inclination_deg.to_radians().cos() - 0.52).abs() < 1e-6);
    }

    #[test]
    fn refinement_moves_along_a_prior_face_without_leaving_support() {
        let obs = experiment();
        let model = Likelihood {
            rows: prepare(&obs).unwrap(),
            target: obs.target,
            predict: |s, u, v| {
                let [mass, im] = experiment_signal(s, u, v);
                [0.8 * mass, im]
            },
        };
        // The unconstrained solution M/M₀ = 1.12/0.8 lies beyond the upper face.
        let start = decode([0.3, 0.7, 0.5], obs.target);
        let (grid, cost) = model.grid(Some(start));
        let (mode, _) = model.refine(grid, cost);
        assert!(model.chi2(mode, f64::INFINITY) < cost);
        let s = decode(mode, obs.target);
        assert!((s.mass_solar / obs.target.mass_scale() - 1.3).abs() < 1e-12);
        assert!((s.spin + 0.31).abs() < 1e-6);
        assert!((s.inclination_deg.to_radians().cos() - 0.52).abs() < 1e-6);
    }

    #[test]
    fn cooperative_checkpoints_preserve_atlas_fit() {
        use std::task::Poll;

        let atlas = Atlas::new(include_bytes!("../data/kerr.bin")).unwrap();
        let mut obs = experiment();
        let source = decode([0.57, 0.31, 0.62], obs.target);
        for row in &mut obs.samples {
            [row.re, row.im] = atlas.predict(obs.target, source, row.u, row.v);
        }
        let pause = async |_, _| {
            let mut resumed = false;
            std::future::poll_fn(|cx| {
                if resumed {
                    Poll::Ready(Ok(()))
                } else {
                    resumed = true;
                    cx.waker().wake_by_ref();
                    Poll::Pending
                }
            })
            .await
        };
        let sync = fit(&obs, &atlas, 2027, 128).unwrap();
        let batch = pollster::block_on(fit_cooperative(&obs, &atlas, 2027, 128, pause)).unwrap();
        assert_eq!(batch.samples, sync.samples);
        assert_eq!(batch.best, sync.best);
        assert_eq!(batch.predicted, sync.predicted);
        assert_eq!(batch.reduced_chi2, sync.reduced_chi2);
        assert_eq!(batch.r_hat, sync.r_hat);
        assert_eq!(batch.converged, sync.converged);
    }

    #[test]
    fn recovers_gaussian_marginals_and_reports_original_row_residuals() {
        let obs = experiment();
        let scale = obs.target.mass_scale();
        let result = sample(&obs, 0, 1024, None, experiment_signal).unwrap();
        let rms = 0.05_f64.hypot(0.015);
        assert!(result.converged);
        for (q, center, se) in [
            (result.mass_solar, 1.12 * scale, rms * scale / 4.),
            (result.spin, -0.31, rms / 8_f64.sqrt()),
        ] {
            assert!((q.median - center).abs() < 0.3 * se);
            assert!(((q.high - q.low) / se - 2.).abs() < 0.4);
        }
        assert!((result.best.inclination_deg.to_radians().cos() - 0.52).abs() < 0.01);
        for (i, s) in obs.samples.iter().enumerate() {
            assert_eq!(
                result.residuals[i],
                [s.re - result.predicted[i][0], s.im - result.predicted[i][1]]
            );
        }
        let expected = 16. * (0.05 / rms).powi(2) / 29.;
        assert!((result.reduced_chi2 - expected).abs() < 0.02);
    }

    #[test]
    fn unconstrained_angle_retains_isotropic_prior_not_a_detection() {
        let obs = experiment();
        let result = sample(&obs, 42, 1024, None, |s, _, v| {
            [
                s.mass_solar / obs.target.mass_scale(),
                if v > 0. { s.spin } else { 0.52 },
            ]
        })
        .unwrap();
        let q = result.inclination_deg;
        assert!(!result.converged);
        assert!((q.median.to_radians().cos() - (COS_MIN_ANGLE - COS_SPAN / 2.)).abs() < 0.10);
        assert!(q.low.to_radians().cos() - q.high.to_radians().cos() > COS_SPAN / 2.);
    }

    #[test]
    fn refuses_conjugate_data_and_one_dimensional_coverage() {
        let mut obs = experiment();
        let s = obs.samples[0];
        obs.samples.push(Visibility {
            a: s.b,
            b: s.a,
            u: -s.u,
            v: -s.v,
            im: -s.im,
            ..s
        });
        assert!(prepare(&obs).is_err());
        obs.samples.last_mut().unwrap().hour = -1.;
        assert!(prepare(&obs).is_err());
        obs.samples.pop();
        for s in &mut obs.samples {
            s.v = 2. * s.u;
        }
        assert!(prepare(&obs).is_err());
    }

    #[test]
    fn folded_diagnostic_detects_equal_means_but_incompatible_scales() {
        let samples: Vec<_> = (0..CHAINS * 129)
            .map(|i| Source {
                spin: (if i % 2 == 0 { 1. } else { -1. }) * (if i < 129 { 0.8 } else { 0.1 })
                    + (i % 7) as f64 * 0.001,
                mass_solar: 4e6,
                inclination_deg: 45.,
            })
            .collect();
        assert!(summarize(&samples, |s| s.spin).unwrap().1 > 1.1);
    }
}
