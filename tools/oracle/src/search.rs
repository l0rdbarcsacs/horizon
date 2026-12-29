//! An extreme learning machine proposes starting points. Its scores are never
//! substituted for a physical likelihood in the Monte Carlo chains.
use burn::{
    backend::{
        wgpu::{graphics::AutoGraphicsApi, init_setup, WgpuDevice},
        Wgpu,
    },
    tensor::{backend::Backend, Distribution, Tensor, TensorData},
};
use horizon_radio::{model::Atlas, oracle::MODEL_SIGMA, Observation, Source, Target, Visibility};

type Matrix = Tensor<Wgpu, 2>;
type Point = [f32; 3];
const TRAIN: usize = 1024;
const HOLDOUT: usize = 128;
const HIDDEN: usize = 128;
const POOL: usize = 32_768;
const GROUP: usize = 256;

// A Halton design spans the whole prior box without a Cartesian grid's
// aliasing. Coordinates are normalized mass, spin and inclination angle.
fn point(index: usize) -> Point {
    [2, 3, 5].map(|base| {
        let mut n = index + 1;
        let mut place = 1.0;
        let mut x = 0.0;
        while n != 0 {
            place /= base as f32;
            x += (n % base) as f32 * place;
            n /= base;
        }
        2.0 * x - 1.0
    })
}

fn source(target: Target, p: Point) -> Source {
    let [mass, spin, angle] = p.map(f64::from);
    Source {
        mass_solar: target.mass_scale() * (1.0 + 0.3 * mass),
        spin: 0.9 * spin,
        inclination_deg: 50.0 + 35.0 * angle,
    }
}

fn variance(row: &Visibility) -> f64 {
    row.sigma.powi(2) + MODEL_SIGMA.powi(2)
}

fn upload(data: Vec<f32>, width: usize, device: &WgpuDevice) -> Matrix {
    let shape = [data.len() / width, width];
    Matrix::from_data(TensorData::new(data, shape), device)
}

fn readback(tensor: Matrix) -> Result<Vec<f32>, String> {
    let values = tensor
        .into_data()
        .into_vec::<f32>()
        .map_err(|e| format!("Burn tensor readback failed: {e:?}"))?;
    if values.iter().any(|x| !x.is_finite()) {
        return Err("Non-finite Burn result during likelihood search".into());
    }
    Ok(values)
}

// The atlas is the same CPU reference used by the sampler. WGPU broadcasts
// the observed row and inverse errors across the batch of complex predictions.
fn likelihoods(
    obs: &Observation,
    atlas: &Atlas<'_>,
    device: &WgpuDevice,
) -> Result<Vec<f32>, String> {
    let width = obs.samples.len() * 2;
    let mut observed = Vec::with_capacity(width);
    let mut precision = Vec::with_capacity(width);
    for row in &obs.samples {
        observed.extend([row.re as f32, row.im as f32]);
        precision.extend([variance(row).sqrt().recip() as f32; 2]);
    }
    let mut predicted = Vec::with_capacity((TRAIN + HOLDOUT) * width);
    for i in 0..TRAIN + HOLDOUT {
        let src = source(obs.target, point(i));
        for row in &obs.samples {
            let [re, im] = atlas.predict(obs.target, src, row.u, row.v);
            predicted.extend([re as f32, im as f32]);
        }
    }
    let residual = (upload(predicted, width, device) - upload(observed, width, device))
        * upload(precision, width, device);
    // Monotone transform of -2 log L (up to constants) to compress its range.
    let mut scores = readback((residual.clone() * residual).mean_dim(1))?;
    for score in &mut scores {
        *score = score.ln_1p();
    }
    Ok(scores)
}

// Solve (HᵀH + λI) w = Hᵀy. Only this small dense factorization runs on the
// host in f64; ridge regularization also handles redundant hidden neurons.
fn ridge(gram: Vec<f32>, rhs: Vec<f32>) -> Result<Vec<f32>, String> {
    const LAMBDA: f64 = 0.1;
    let n = rhs.len();
    let mut l: Vec<_> = gram.into_iter().map(f64::from).collect();
    let mut w: Vec<_> = rhs.into_iter().map(f64::from).collect();
    for i in 0..n {
        for j in 0..=i {
            let dot: f64 = (0..j).map(|k| l[i * n + k] * l[j * n + k]).sum();
            let value = l[i * n + j] - dot;
            if i == j {
                if value + LAMBDA <= 0.0 {
                    return Err("Neural ridge system lost positive definiteness".into());
                }
                l[i * n + j] = (value + LAMBDA).sqrt();
                w[i] /= l[i * n + j];
            } else {
                l[i * n + j] = value / l[j * n + j];
                w[i] -= l[i * n + j] * w[j];
            }
        }
    }
    for i in (0..n).rev() {
        let dot: f64 = (i + 1..n).map(|j| l[j * n + i] * w[j]).sum();
        w[i] = (w[i] - dot) / l[i * n + i];
    }
    Ok(w.into_iter().map(|x| x as f32).collect())
}

fn features(points: impl Iterator<Item = Point>, weights: Matrix) -> Matrix {
    let inputs = points.flat_map(|[m, s, i]| [m, s, i, 1.0]).collect();
    upload(inputs, 4, &weights.device()).matmul(weights).tanh()
}

fn minimum(scores: &[f32]) -> usize {
    (0..scores.len())
        .min_by(|&i, &j| scores[i].total_cmp(&scores[j]))
        .unwrap()
}

// Split the query budget between the full box and successively smaller
// neighborhoods of the coarse optimum. Truncate the box at prior boundaries.
fn proposal(index: usize, center: Point) -> Point {
    let x = point(TRAIN + HOLDOUT + index);
    let radius = [1.0, 0.3, 0.12, 0.05][index / (POOL / 4)];
    if radius == 1.0 {
        return x;
    }
    std::array::from_fn(|j| {
        let low = (center[j] - radius).max(-1.0);
        let high = (center[j] + radius).min(1.0);
        low + (high - low) * (0.5 + 0.5 * x[j])
    })
}

fn chi_square(obs: &Observation, atlas: &Atlas<'_>, src: Source) -> f64 {
    obs.samples
        .iter()
        .map(|row| {
            let [re, im] = atlas.predict(obs.target, src, row.u, row.v);
            ((row.re - re).powi(2) + (row.im - im).powi(2)) / variance(row)
        })
        .sum()
}

pub(super) fn initialize(
    obs: &Observation,
    atlas: &Atlas<'_>,
    seed: u32,
) -> Result<Source, String> {
    let device = WgpuDevice::default();
    let setup = init_setup::<AutoGraphicsApi>(&device, Default::default());
    let info = setup.adapter.get_info();
    eprintln!(
        "Burn/WGPU: {} ({:?}, {:?})",
        info.name, info.backend, info.device_type
    );
    <Wgpu as Backend>::seed(&device, seed.into());
    let scores = likelihoods(obs, atlas, &device)?;
    let (train, holdout) = scores.split_at(TRAIN);
    let center = point(minimum(train));
    let mean = train.iter().sum::<f32>() / TRAIN as f32;
    let y = upload(train.iter().map(|&v| v - mean).collect(), 1, &device);
    let weights = Matrix::random([4, HIDDEN], Distribution::Uniform(-2.0, 2.0), &device);
    let h = features((0..TRAIN).map(point), weights.clone());
    let ht = h.clone().transpose();
    let gram = ht.clone().matmul(h);
    let rhs = ht.matmul(y);
    let readout = upload(ridge(readback(gram)?, readback(rhs)?)?, 1, &device);

    let queries = (TRAIN..TRAIN + HOLDOUT)
        .map(point)
        .chain((0..POOL).map(|i| proposal(i, center)));
    let estimates = readback(features(queries, weights).matmul(readout))?;
    let (validation, candidates) = estimates.split_at(HOLDOUT);
    let mse = validation
        .iter()
        .zip(holdout)
        .map(|(&pred, &actual)| (pred + mean - actual).powi(2))
        .sum::<f32>()
        / HOLDOUT as f32;
    let baseline = holdout.iter().map(|&v| (mean - v).powi(2)).sum::<f32>() / HOLDOUT as f32;
    eprintln!("Neural search: {TRAIN} train, {HOLDOUT} holdout, log(1 + mean chi-square) RMSE {:.5} (constant {:.5})", mse.sqrt(), baseline.sqrt());

    // One winner per independent group keeps the shortlist diverse. Rescore
    // in f64, retaining the physical incumbent even if the network is poor.
    let mut best = source(obs.target, center);
    let initial = chi_square(obs, atlas, best);
    let mut cost = initial;
    for (group, chunk) in candidates.as_chunks::<GROUP>().0.iter().enumerate() {
        let index = group * GROUP + minimum(chunk);
        let candidate = source(obs.target, proposal(index, center));
        let score = chi_square(obs, atlas, candidate);
        if score < cost {
            best = candidate;
            cost = score;
        }
    }
    best.validate(obs.target)?;
    eprintln!("{POOL} neural proposals, {} atlas checks including incumbent; chi-square {initial:.3} -> {cost:.3}", POOL / GROUP + 1);
    Ok(best)
}

#[cfg(test)]
mod tests {
    use super::ridge;

    #[test]
    fn coincident_hidden_units_share_the_ridge_weight() {
        let weights = ridge(vec![2.0; 4], vec![3.0; 2]).unwrap();
        for w in weights {
            assert!((w - 3.0 / 4.1).abs() < 1e-6);
        }
    }
}
