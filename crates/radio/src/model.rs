//! Optically thin equatorial emission and its Fourier-domain surrogate.
//! The dimensionless image depends only on spin and inclination. Mass and
//! distance enter through the angular pixel pitch, including during inference.

use crate::{rg_rad, Image, Source, Target, FIELD_RG, N, RAD_TO_UAS};
use horizon_optics::{params, transfer::transfer, Params, Vec2, Vec4};
use horizon_physics::Camera;

const CAMERA_RG: f64 = 120.0;
const HALF: f32 = FIELD_RG as f32 * 0.5;
const PITCH: f32 = FIELD_RG as f32 / N as f32;

fn camera(source: Source) -> Params {
    let cam = Camera {
        spin: source.spin,
        inclination: source.inclination_deg.to_radians(),
        radius: CAMERA_RG,
        fov: 2.0 * (0.5 * FIELD_RG / CAMERA_RG).atan(),
        ..Camera::default()
    };
    // Thin disk: request both equator crossings and high-quality integration.
    params(&cam, N as u32, N as u32, 0.0, 1.0, 2, true, 2)
}

// A compact, flat-spectrum surface emissivity, q^6 (1-q^4)^2 with q=r_ISCO/r.
// It vanishes smoothly at the inner edge. I_nu/nu^3 is invariant along a ray,
// hence the cube of the Keplerian emitter-to-camera frequency ratio g.
#[inline]
fn emission(isco: f32, hit: Vec4) -> f32 {
    if hit.w <= 0.0 {
        return 0.0; // no crossing, capture, integration limit or sky direction
    }
    let q = isco / hit.x;
    let q2 = q * q;
    let edge = 1.0 - q2 * q2;
    let gq2 = hit.z * q2;
    gq2 * gq2 * gq2 * edge * edge
}

#[inline]
fn intensity(p: &Params, x: f32, y: f32) -> f32 {
    let r2 = x * x + y * y;
    if r2 >= HALF * HALF {
        return 0.0;
    }
    // C1 radial window over the outer third of the field. Keep the central
    // image unmodified and avoid a sharp Fourier edge at the detector rim.
    let t = ((HALF - r2.sqrt()) * (3.0 / HALF)).min(1.0);
    let window = t * t * (3.0 - 2.0 * t);
    let (front, back) = transfer(p, Vec2::new(x, y) / HALF);
    window * (emission(p.disk.x, front) + emission(p.disk.x, back))
}

/// Trace an image for a valid source, normalized to 1 Jy of compact flux.
/// Pixels are averages over subcells, not samples of display-tonemapped RGB.
pub fn render(target: Target, source: Source) -> Image {
    let p = camera(source);
    let mut pixels = Vec::with_capacity(N * N);
    let mut flux = 0.0;
    for row in 0..N {
        let y = HALF - (row as f32 + 0.5) * PITCH;
        for col in 0..N {
            let x = (col as f32 + 0.5) * PITCH - HALF;
            // Resolve thin lensed images and grazing intersections more finely.
            // A fixed screen mask avoids sampling jumps as the model changes.
            let steps = if x * x + y * y < 64.0 || y.abs() < 2.0 {
                4
            } else {
                2
            };
            let step = PITCH / steps as f32;
            let mut sum = 0.0;
            for j in 0..steps {
                let sy = y - 0.5 * PITCH + (j as f32 + 0.5) * step;
                for i in 0..steps {
                    let sx = x - 0.5 * PITCH + (i as f32 + 0.5) * step;
                    sum += intensity(&p, sx, sy);
                }
            }
            let value = f64::from(sum) / f64::from(steps * steps);
            flux += value;
            pixels.push(value);
        }
    }
    for value in &mut pixels {
        *value /= flux;
    }
    Image {
        field_uas: FIELD_RG * rg_rad(source.mass_solar, target.distance_pc()) * RAD_TO_UAS,
        pixels,
    }
}

// Binary v1: spin-major, inclination-minor. Each plane is row-major complex
// (i16 LE, i16 LE), positive v plus a one-row interpolation halo at v = -1.
// At 15 Gλ, 1.3 × nominal Sgr A* and 2× padding, |k| < 32.8 bins. The cubic
// stencil reaches ±34, well below Nyquist (64). Keep the atlas borrowed: no
// decompression, native-endian assumptions or copies into the Wasm heap.
const MAGIC: &[u8; 8] = b"HZKERR01";
const FFT: usize = 2 * N;
const RADIUS: usize = 34;
const WIDTH: usize = 2 * RADIUS + 1;
const HEIGHT: usize = RADIUS + 2;
const PLANE: usize = WIDTH * HEIGHT;
const SCALE: f64 = i16::MAX as f64;
const SPINS: usize = 15;
const ANGLES: usize = 20;
const LEN: usize = MAGIC.len() + 4 * PLANE * ANGLES * SPINS;

/// Read-only, quantized Kerr spectra. Construct once and reuse across chains.
pub struct Atlas<'a> {
    samples: &'a [[u8; 4]],
}

// Four-point Lagrange weights for samples at -1, 0, 1, 2. Exact at FFT nodes.
#[inline]
fn cubic(t: f64) -> [f64; 4] {
    let a = 1.0 - t;
    let b = 2.0 - t;
    let c = 1.0 + t;
    [
        -t * a * b / 6.0,
        c * a * b * 0.5,
        c * t * b * 0.5,
        -c * t * a / 6.0,
    ]
}

// Precompute the reciprocal Lagrange denominators for a nonuniform window.
const fn spin_window(nodes: [f64; 4]) -> ([f64; 4], [f64; 4]) {
    let [a, b, c, d] = nodes;
    let scales = [
        1.0 / ((a - b) * (a - c) * (a - d)),
        1.0 / ((b - a) * (b - c) * (b - d)),
        1.0 / ((c - a) * (c - b) * (c - d)),
        1.0 / ((d - a) * (d - b) * (d - c)),
    ];
    (nodes, scales)
}

#[inline]
fn spin_stencil(spin: f64) -> (usize, [f64; 4]) {
    let index = if spin <= 0.6 {
        6.0 + spin * (1.0 / 0.15)
    } else {
        10.0 + (spin - 0.6) * (1.0 / 0.075)
    };
    let s = (index as usize).min(SPINS - 2);
    let s0 = s.saturating_sub(1).min(SPINS - 4);
    let t = index - s0 as f64 - 1.0;

    // Measure from node s0 + 1 in units of the current cell's physical step.
    // Only the two windows crossing spin 0.6 have an unequal outer spacing.
    let (nodes, [ka, kb, kc, kd]) = match s {
        9 => const { spin_window([-1.0, 0.0, 1.0, 1.5]) },
        10 => const { spin_window([-2.0, 0.0, 1.0, 2.0]) },
        _ => return (s0, cubic(t)),
    };
    let [a, b, c, d] = nodes.map(|x| t - x);
    (
        s0,
        [
            b * c * d * ka,
            a * c * d * kb,
            a * b * d * kc,
            a * b * c * kd,
        ],
    )
}

impl<'a> Atlas<'a> {
    pub fn new(bytes: &'a [u8]) -> Result<Self, String> {
        if bytes.len() != LEN || !bytes.starts_with(MAGIC) {
            return Err(format!(
                "Invalid Kerr atlas: expected HZKERR01, {LEN} bytes"
            ));
        }
        Ok(Self {
            samples: bytes[MAGIC.len()..].as_chunks::<4>().0,
        })
    }

    #[inline]
    fn interpolate(&self, base: usize, wx: [f64; 4], wy: [f64; 4]) -> [f64; 2] {
        let mut re = 0.0;
        let mut im = 0.0;
        for (j, weight) in wy.into_iter().enumerate() {
            let start = base + j * WIDTH;
            let row = &self.samples[start..start + 4];
            let mut r = 0.0;
            let mut i = 0.0;
            for (&[a, b, c, d], w) in row.iter().zip(wx) {
                r += w * f64::from(i16::from_le_bytes([a, b]));
                i += w * f64::from(i16::from_le_bytes([c, d]));
            }
            re += weight * r;
            im += weight * i;
        }
        [re, im]
    }

    /// Complex flux in Jy for a valid source and a baseline of at most 15 Gλ.
    /// Convention: exp(-2πi(ux+vy)), x east, y north. Reflect both coordinates
    /// for negative v, then conjugate. No trigonometry or allocation per sample.
    #[inline]
    pub fn predict(&self, target: Target, source: Source, u: f64, v: f64) -> [f64; 2] {
        let bins = rg_rad(source.mass_solar, target.distance_pc())
            * (FIELD_RG * 1e9 * FFT as f64 / N as f64);
        let sign = 1.0_f64.copysign(v);
        let x = RADIUS as f64 + sign * u * bins;
        let y = v.abs() * bins;
        let wx = cubic(x - x.floor());
        let wy = cubic(y - y.floor());
        // The extra v=-1 row absorbs the stencil's -1 shift along y.
        let offset = y as usize * WIDTH + x as usize - 1;

        // Refine where ISCO motion accelerates and the disk becomes edge-on.
        let (s0, ws) = spin_stencil(source.spin);
        let angle = if source.inclination_deg <= 63.0 {
            (source.inclination_deg - 15.0) / 6.0
        } else {
            8.0 + (source.inclination_deg - 63.0) * 0.5
        };
        let a = (angle as usize).min(ANGLES - 2);
        let da = angle - a as f64;
        let at_spin = |idx| {
            if da == 1.0 {
                return self.interpolate(idx + PLANE, wx, wy);
            }
            let p = self.interpolate(idx, wx, wy);
            if da == 0.0 {
                return p;
            }
            let q = self.interpolate(idx + PLANE, wx, wy);
            [p[0] + da * (q[0] - p[0]), p[1] + da * (q[1] - p[1])]
        };
        let mut re = 0.0;
        let mut im = 0.0;
        for (i, weight) in ws.into_iter().enumerate() {
            if weight == 0.0 {
                continue;
            }
            let [r, j] = at_spin(((s0 + i) * ANGLES + a) * PLANE + offset);
            re += weight * r;
            im += weight * j;
        }
        [re / SCALE, sign * im / SCALE]
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod bake {
    use super::{
        render, Image, Source, Target, ANGLES, FFT, HEIGHT, LEN, MAGIC, N, PLANE, RADIUS, SCALE,
        SPINS, WIDTH,
    };
    use std::{f64::consts::TAU, thread};

    // In-place radix-2 Cooley-Tukey. Forward, unnormalized: the zero bin is
    // exactly the sum of the image in Jy, not the mean over the padded field.
    fn fft(row: &mut [[f64; 2]]) {
        for i in 0..FFT {
            let j = i.reverse_bits() >> (usize::BITS - FFT.ilog2());
            if j > i {
                row.swap(i, j);
            }
        }
        let mut span = 2;
        while span <= FFT {
            let (sin, cos) = (-TAU / span as f64).sin_cos();
            for chunk in row.chunks_exact_mut(span) {
                let (left, right) = chunk.split_at_mut(span / 2);
                let (mut c, mut s) = (1.0, 0.0);
                for (p, q) in left.iter_mut().zip(right) {
                    let re = c * q[0] - s * q[1];
                    let im = s * q[0] + c * q[1];
                    *q = [p[0] - re, p[1] - im];
                    *p = [p[0] + re, p[1] + im];
                    (c, s) = (c * cos - s * sin, s * cos + c * sin);
                }
            }
            span *= 2;
        }
    }

    pub(super) fn encode(image: &Image, out: &mut [u8]) {
        let mut grid = vec![[0.0; 2]; FFT * FFT];
        for (row, pixels) in grid
            .as_chunks_mut::<FFT>()
            .0
            .iter_mut()
            .zip(image.pixels.as_chunks::<N>().0.iter().rev())
        {
            for (z, &value) in row.iter_mut().zip(pixels) {
                z[0] = value;
            }
            fft(row);
        }
        // Transpose once for contiguous column transforms. Keep the result
        // transposed and address the spectrum [kx][ky] when packing it.
        for y in 0..FFT {
            for x in 0..y {
                grid.swap(y * FFT + x, x * FFT + y);
            }
        }
        for col in grid.as_chunks_mut::<FFT>().0 {
            fft(col);
        }
        for y in 0..HEIGHT {
            let ky = y as isize - 1;
            for x in 0..WIDTH {
                let kx = x as isize - RADIUS as isize;
                let i = kx.rem_euclid(FFT as isize) as usize;
                let j = ky.rem_euclid(FFT as isize) as usize;
                let [r, im] = grid[i * FFT + j];
                // Pixel centers at (index + 1/2 - N/2) on both axes. Use the
                // signed frequencies here: the half-pixel shift is not periodic.
                let phase = TAU * (N as f64 - 1.0) / (2.0 * FFT as f64) * (kx + ky) as f64;
                let (s, c) = phase.sin_cos();
                let pack = |v: f64| ((v.clamp(-1.0, 1.0) * SCALE).round() as i16).to_le_bytes();
                let pos = 4 * (y * WIDTH + x);
                out[pos..pos + 2].copy_from_slice(&pack(c * r - s * im));
                out[pos + 2..pos + 4].copy_from_slice(&pack(s * r + c * im));
            }
        }
    }

    /// Build the atlas offline. Workers own disjoint bands of the final buffer;
    /// the file order and all numerical reductions are independent of scheduling.
    pub fn bake() -> Vec<u8> {
        let mut data = vec![0; LEN];
        data[..MAGIC.len()].copy_from_slice(MAGIC);
        let workers = thread::available_parallelism().map_or(1, usize::from);
        let batch = (SPINS * ANGLES).div_ceil(workers);
        thread::scope(|scope| {
            for (group, block) in data[MAGIC.len()..]
                .chunks_mut(batch * PLANE * 4)
                .enumerate()
            {
                scope.spawn(move || {
                    for (local, plane) in block
                        .as_chunks_mut::<{ PLANE * 4 }>()
                        .0
                        .iter_mut()
                        .enumerate()
                    {
                        let node = group * batch + local;
                        let s = (node / ANGLES) as f64;
                        let a = (node % ANGLES) as f64;
                        let source = Source {
                            mass_solar: Target::Sgra.mass_scale(),
                            spin: if s <= 10.0 {
                                (s - 6.0) * 0.15
                            } else {
                                0.6 + (s - 10.0) * 0.075
                            },
                            inclination_deg: if a <= 8.0 {
                                15.0 + a * 6.0
                            } else {
                                63.0 + (a - 8.0) * 2.0
                            },
                        };
                        encode(&render(Target::Sgra, source), plane);
                    }
                });
            }
        });
        data
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub use bake::bake;

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    use super::*;
    use crate::{array::visibility, Settings};

    #[test]
    fn dark_captured_ray_and_blueshifted_approaching_side() {
        let p = camera(Source {
            spin: 0.0,
            ..Settings::default().source
        });
        assert_eq!(intensity(&p, 0.0, 0.0), 0.0);
        let approaching = intensity(&p, -9.0, 0.0);
        let receding = intensity(&p, 9.0, 0.0);
        assert!(approaching > receding && receding > 0.0);
    }

    #[test]
    fn spin_stencil_reproduces_a_cubic_in_physical_spin() {
        // Physical spins in bake order, independent of the fractional index mapping.
        const NODES: [f64; SPINS] = [
            -0.9, -0.75, -0.6, -0.45, -0.3, -0.15, 0.0, 0.15, 0.3, 0.45, 0.6, 0.675, 0.75, 0.825,
            0.9,
        ];
        let p = |x: f64| 1.0 + x * (2.0 + x * (3.0 + 4.0 * x));
        let samples = NODES.map(p);
        let check = |spin: f64| {
            let (first, weights) = spin_stencil(spin);
            let got: f64 = weights
                .into_iter()
                .zip(&samples[first..first + 4])
                .map(|(w, y)| w * y)
                .sum();
            let expected = p(spin);
            assert!(
                (got - expected).abs() < 1e-12,
                "spin {spin}: {got} vs {expected}"
            );
            first
        };

        for spin in NODES {
            check(spin);
        }
        // Any four nodes can reproduce a cubic. Also check the window inside
        // each cell, including the two straddling the step change at 0.6.
        for (cell, pair) in NODES.windows(2).enumerate() {
            let first = cell.clamp(1, SPINS - 3) - 1;
            for t in [0.25, 0.5, 0.75] {
                let spin = pair[0] + t * (pair[1] - pair[0]);
                assert_eq!(check(spin), first, "spin {spin}");
            }
        }
    }

    #[test]
    fn fft_matches_direct_visibility_at_both_frequency_signs_and_prior_limits() {
        let target = Target::Sgra;
        let source = Source {
            mass_solar: 1.3 * target.mass_scale(),
            spin: 0.9,
            inclination_deg: 85.0,
        };
        let mut image = Image {
            field_uas: FIELD_RG * rg_rad(source.mass_solar, target.distance_pc()) * RAD_TO_UAS,
            pixels: vec![0.0; N * N],
        };
        image.pixels[28 * N + 37] = 0.7;
        image.pixels[36 * N + 30] = 0.3;
        let mut bytes = vec![0; LEN];
        bytes[..MAGIC.len()].copy_from_slice(MAGIC);
        bake::encode(&image, &mut bytes[LEN - 4 * PLANE..]);
        let atlas = Atlas::new(&bytes).unwrap();
        let bin = RAD_TO_UAS * N as f64 / (image.field_uas * 1e9 * FFT as f64);
        for (u, v, tolerance) in [
            (0.0, 0.0, 1e-12),
            (-29.0 * bin, 12.0 * bin, 2e-5),
            (-3.0 * bin, -32.0 * bin, 2e-5),
            (15.0, 0.0, 0.002),
            (0.0, -15.0, 0.002),
            (-8.125, 11.4, 0.002),
            (4.25, -0.11, 0.002),
        ] {
            let expected = visibility(&image, u, v);
            let got = atlas.predict(target, source, u, v);
            for i in 0..2 {
                assert!(
                    (expected[i] - got[i]).abs() < tolerance,
                    "({u},{v}): {got:?} vs {expected:?}"
                );
            }
        }
    }
}
