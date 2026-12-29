//! Direct, naturally weighted Fourier synthesis and image-plane Högbom CLEAN.
use crate::{Image, Observation, Reconstruction, N, RAD_TO_UAS};
use std::f64::consts::{LN_2, TAU};

// A point at one edge contributes to the opposite edge at a lag of N - 1.
const LAGS: usize = 2 * N - 1;
const GAIN: f64 = 0.1;

// Even grids sample sky pixel centers (half-integers); odd grids sample PSF
// lags (integers). Start at the center and reflect by complex conjugation.
fn phasors<const W: usize>(step: f64) -> [[f64; 2]; W] {
    let (s, c) = step.sin_cos();
    let (mut im, mut re) = if W.is_multiple_of(2) {
        (step * 0.5).sin_cos()
    } else {
        (0.0, 1.0)
    };
    let mut phases = [[0.0; 2]; W];
    for i in W / 2..W {
        phases[i] = [re, im];
        phases[W - 1 - i] = [re, -im];
        (re, im) = (re * c - im * s, re * s + im * c);
    }
    phases
}

// Fill the requested leading rows of a W × W grid. Taking the real part
// includes the conjugate baseline without counting it as independent data.
// Return the thermal RMS (Jy/beam) for independent quadrature errors.
fn project<const W: usize>(
    obs: &Observation,
    values: impl Iterator<Item = [f64; 2]>,
    pixels: &mut [f64],
) -> f64 {
    let step = TAU * 1e9 * obs.target.field_uas() / (RAD_TO_UAS * N as f64);
    let mut weight_sum = 0.0;
    for (sample, [re, im]) in obs.samples.iter().zip(values) {
        let weight = 1.0 / sample.sigma.powi(2);
        weight_sum += weight;
        let east = phasors::<W>(step * sample.u);
        let south = phasors::<W>(-step * sample.v);
        for (row, &[cy, sy]) in pixels.as_chunks_mut::<W>().0.iter_mut().zip(&south) {
            let a = weight * (re * cy - im * sy);
            let b = weight * (re * sy + im * cy);
            for (pixel, &[cx, sx]) in row.iter_mut().zip(&east) {
                *pixel += a * cx - b * sx;
            }
        }
    }
    let variance = weight_sum.recip();
    for pixel in pixels {
        *pixel *= variance;
    }
    variance.sqrt()
}

fn sky_map(obs: &Observation, values: impl Iterator<Item = [f64; 2]>) -> (Image, f64) {
    let mut pixels = vec![0.0; N * N];
    let rms = project::<N>(obs, values, &mut pixels);
    (
        Image {
            field_uas: obs.target.field_uas(),
            pixels,
        },
        rms,
    )
}

/// Back-project unstandardized observed-minus-model residuals in Jy, in
/// sample order. The observation must be valid and have one residual per row.
pub fn residual_map(obs: &Observation, residuals: &[[f64; 2]]) -> Image {
    assert_eq!(obs.samples.len(), residuals.len());
    sky_map(obs, residuals.iter().copied()).0
}

fn dirty_beam(obs: &Observation) -> Vec<f64> {
    let mut beam = vec![0.0; LAGS * LAGS];
    // The PSF is invariant under simultaneous reversal of both axes.
    let (top_and_center, bottom) = beam.split_at_mut(N * LAGS);
    project::<LAGS>(obs, std::iter::repeat([1.0, 0.0]), top_and_center);
    for (dst, src) in bottom.iter_mut().rev().zip(top_and_center) {
        *dst = *src;
    }
    beam
}

// Crop the full lag plane with its origin under a component at (x, y).
fn shifted(beam: &[f64], x: usize, y: usize) -> impl Iterator<Item = &[f64]> {
    let start = (N - 1 - y) * LAGS + N - 1 - x;
    beam[start..].chunks(LAGS).take(N).map(|row| &row[..N])
}

/// Reconstruct at the nominal target field. Each iteration removes 10% of
/// the strongest signed peak until it is within three thermal RMS of zero.
/// `iterations` in the result counts actual subtractions. The displayed PSF
/// has zero lag at (N/2, N/2); sky maps retain the half-pixel phase center.
pub fn reconstruct(obs: &Observation, iterations: usize) -> Result<Reconstruction, String> {
    obs.validate()?;
    if iterations > 500 {
        return Err("Choose 0–500 CLEAN iterations".into());
    }
    let longest = obs
        .samples
        .iter()
        .map(|s| s.u.hypot(s.v))
        .fold(0.0, f64::max);
    // Circular, unit-peak restoring Gaussian with nominal FWHM λ/Bmax.
    let resolution_uas = RAD_TO_UAS * 1e-9 / longest;
    if !resolution_uas.is_finite() {
        return Err("Imaging requires a nonzero projected baseline".into());
    }
    let (dirty, rms) = sky_map(obs, obs.samples.iter().map(|s| [s.re, s.im]));
    let psf = dirty_beam(obs);
    let mut beam = Image {
        field_uas: dirty.field_uas,
        pixels: Vec::with_capacity(N * N),
    };
    for row in shifted(&psf, N / 2, N / 2) {
        beam.pixels.extend_from_slice(row);
    }
    let pixel_to_fwhm = dirty.field_uas / N as f64 / resolution_uas;
    let gaussian: [f64; LAGS] = std::array::from_fn(|i| {
        let offset = i.abs_diff(N - 1) as f64 * pixel_to_fwhm;
        (-4.0 * LN_2 * offset * offset).exp()
    });
    let mut residual = dirty.clone();
    let mut restored = Image {
        field_uas: dirty.field_uas,
        pixels: vec![0.0; N * N],
    };
    let mut performed = 0;
    for _ in 0..iterations {
        let mut index = 0;
        let mut peak: f64 = 0.0;
        for (i, &value) in residual.pixels.iter().enumerate() {
            if value.abs() > peak.abs() {
                peak = value;
                index = i;
            }
        }
        if peak.abs() <= 3.0 * rms {
            break;
        }
        let (x, y) = (index % N, index / N);
        let flux = GAIN * peak;
        for (row, response) in residual
            .pixels
            .as_chunks_mut::<N>()
            .0
            .iter_mut()
            .zip(shifted(&psf, x, y))
        {
            for (pixel, &p) in row.iter_mut().zip(response) {
                *pixel -= flux * p;
            }
        }
        // Restore each delta as we find it; no component list or FFT needed.
        let gx = &gaussian[N - 1 - x..];
        let gy = &gaussian[N - 1 - y..];
        for (row, &cy) in restored.pixels.as_chunks_mut::<N>().0.iter_mut().zip(gy) {
            let amplitude = flux * cy;
            for (pixel, &cx) in row.iter_mut().zip(gx) {
                *pixel += amplitude * cx;
            }
        }
        performed += 1;
    }
    for (pixel, &remainder) in restored.pixels.iter_mut().zip(&residual.pixels) {
        *pixel += remainder;
    }
    Ok(Reconstruction {
        dirty,
        beam,
        restored,
        residual,
        iterations: performed,
        resolution_uas,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{array::visibility, Target, Visibility, SCHEMA};

    fn observation(target: Target, samples: Vec<Visibility>) -> Observation {
        Observation {
            schema: SCHEMA.into(),
            target,
            frequency_ghz: 230.0,
            samples,
        }
    }

    #[test]
    fn point_near_edge_subtracts_the_whole_psf_without_wrapping() {
        let target = Target::Sgra;
        let mut sky = Image {
            field_uas: target.field_uas(),
            pixels: vec![0.0; N * N],
        };
        let point = 2 * N + N - 2;
        sky.pixels[point] = 0.75;
        let pixel = sky.field_uas / N as f64;
        let longest = RAD_TO_UAS * 1e-9 / (8.0 * pixel);
        let samples = [(1.0, 0.0), (0.21, 0.77), (-0.45, 0.58), (0.38, -0.13)]
            .into_iter()
            .enumerate()
            .map(|(i, (u, v))| {
                let (u, v) = (u * longest, v * longest);
                let [re, im] = visibility(&sky, u, v);
                Visibility {
                    a: 0,
                    b: i as u8 + 1,
                    hour: 0.0,
                    u,
                    v,
                    re,
                    im,
                    sigma: 0.0001,
                }
            })
            .collect();
        let obs = observation(target, samples);
        let result = reconstruct(&obs, 1).unwrap();
        assert_eq!(result.iterations, 1);
        assert!((result.dirty.pixels[point] - 0.75).abs() < 1e-12);
        assert!((result.restored.pixels[point] - 0.75).abs() < 1e-12);
        for (residual, dirty) in result.residual.pixels.iter().zip(&result.dirty.pixels) {
            assert!((residual - 0.9 * dirty).abs() < 1e-12);
        }
        let half = point - 4;
        let component = result.restored.pixels[half] - result.residual.pixels[half];
        assert!((component - 0.075 / 2.0).abs() < 1e-12);
        let clean = reconstruct(&obs, 500).unwrap();
        assert!(clean.iterations < 500);
        assert!(clean.residual.pixels.iter().all(|r| r.abs() <= 0.00015));
        assert!((clean.restored.pixels[point] - 0.75).abs() < 1e-12);
    }

    #[test]
    fn masked_array_uses_only_remaining_inverse_variance_weights() {
        let target = Target::M87;
        let period = RAD_TO_UAS * 1e-9 * N as f64 / (10.0 * target.field_uas());
        let east = Visibility {
            a: 0,
            b: 2,
            hour: 0.0,
            u: period,
            v: 0.0,
            re: 2.0,
            im: 0.0,
            sigma: 0.1,
        };
        let north = Visibility {
            b: 6,
            u: 0.0,
            v: period,
            re: 0.0,
            im: 1.0,
            sigma: 0.2,
            ..east
        };
        let mut obs = observation(
            target,
            vec![
                east,
                north,
                Visibility {
                    b: 4,
                    re: 10.0,
                    ..east
                },
            ],
        );
        obs.samples.retain(|s| s.b != 4);
        let result = reconstruct(&obs, 0).unwrap();
        assert_eq!(result.dirty.pixels, result.restored.pixels);
        assert_eq!(result.dirty.pixels, result.residual.pixels);
        let origin = (N / 2) * N + N / 2;
        assert!((result.beam.pixels[origin] - 1.0).abs() < 1e-12);
        assert!((result.beam.pixels[origin + 5] + 0.6).abs() < 1e-12);
        // Both phases are +π/2 at 2.5 pixels east and north of center.
        let offset = origin - 3 * N + 2;
        assert!((result.dirty.pixels[offset] + 0.2).abs() < 1e-12);
        let residual = residual_map(&obs, &[[0.0, 1.0], [0.0, -1.0]]);
        assert!((residual.pixels[offset] + 0.6).abs() < 1e-12);
        assert!(reconstruct(&obs, 501).is_err());
        obs.samples.clear();
        assert!(reconstruct(&obs, 1).is_err());
    }
}
