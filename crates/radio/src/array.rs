//! Synthetic, phase-referenced very-long-baseline interferometry. Each scan
//! measures one complex visibility per jointly visible station pair, not its
//! Hermitian reflection as a second datum.
use crate::{model, Image, Observation, Settings, Visibility, N, RAD_TO_UAS, SCHEMA};
use std::f64::consts::TAU;
use std::fmt::Write;

pub const STATIONS: [&str; 8] = ["ALMA", "APEX", "SMT", "LMT", "JCMT", "SMA", "PV", "SPT"];

// EHT 2017 array, Earth-centred Earth-fixed metres (X at Greenwich, Y at
// 90° E, Z north). Keep separate antenna positions even on the same mountain.
//                                              Latitude, longitude (east +)
const ECEF_M: [[f64; 3]; 8] = [
    [2_225_061.164, -5_440_057.370, -2_481_681.151], // ALMA  Chile    −23.03, −67.75
    [2_225_039.530, -5_441_197.630, -2_479_303.360], // APEX  Chile    −23.01, −67.76
    [-1_828_796.200, -5_054_406.800, 3_427_865.200], // SMT   Arizona   32.70, −109.89
    [-768_713.964, -5_988_541.798, 2_063_275.947],   // LMT   Mexico    18.99, −97.31
    [-5_464_584.680, -2_493_001.170, 2_150_653.980], // JCMT  Hawaii    19.82, −155.48
    [-5_464_555.493, -2_492_927.989, 2_150_797.177], // SMA   Hawaii    19.82, −155.48
    [5_088_967.745, -301_681.185, 3_825_012.205],    // PV    Spain     37.07, −3.39
    [809.456, -816.532, -6_359_569.478],             // SPT   Pole     −89.99, −45.25
];

const SCANS: usize = 16;
const MIN_ELEVATION_DEG: f64 = 10.0;
// Greenwich hour angle in sidereal hours, not wall time. Centre near Chilean
// transit so the track spans Spain setting and Hawaii rising on both targets.
const CENTRE_HOUR: f64 = 5.0;

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn zenith([x, y, z]: [f64; 3]) -> [f64; 3] {
    // WGS84 ellipsoid normal (neglecting station height in the normal only).
    const E2: f64 = 0.006_694_379_990_14;
    let normal = [x, y, z / (1.0 - E2)];
    let length = dot(normal, normal).sqrt();
    normal.map(|component| component / length)
}

/// Tangent frame in ECEF. Hour angle increases westward, but image x and
/// the u axis point east, toward increasing right ascension.
fn frame(hour: f64, declination: f64) -> [[f64; 3]; 3] {
    let (sh, ch) = (hour * TAU / 24.0).sin_cos();
    let (sd, cd) = declination.sin_cos();
    [
        [sh, ch, 0.0],
        [-sd * ch, sd * sh, cd],
        [cd * ch, -cd * sh, sd],
    ]
}

// Counter-based SplitMix64: removing a telescope does not shift the noise
// sequence on any other baseline. Midpoints keep the logarithm finite.
fn uniform(counter: u64) -> f64 {
    let mut z = counter.wrapping_add(0x9e37_79b9_7f4a_7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^= z >> 31;
    ((z >> 12) as f64 + 0.5) / (1_u64 << 52) as f64
}

fn noise(seed: u32, scan: usize, a: usize, b: usize, sigma: f64) -> [f64; 2] {
    let baseline = scan * STATIONS.len() * STATIONS.len() + a * STATIONS.len() + b;
    let key = (u64::from(seed) << 32) | ((baseline as u64) << 1);
    let radius = sigma * (-2.0 * uniform(key).ln()).sqrt();
    let (s, c) = (TAU * uniform(key + 1)).sin_cos();
    [radius * c, radius * s]
}

/// Project all available baselines and initialise the receiver noise before
/// spending time on a source render that might have no usable measurements.
fn track(settings: &Settings) -> Vec<Visibility> {
    let count = settings.stations.count_ones() as usize;
    let mut samples = Vec::with_capacity(SCANS * count * (count - 1) / 2);
    let up = ECEF_M.map(zenith);
    let cutoff = MIN_ELEVATION_DEG.to_radians().sin();
    let dec = settings.target.declination_deg().to_radians();
    // Frequencies in GHz cancel the 1e9 wavelengths per Gλ.
    let scale = settings.frequency_ghz / 299_792_458.0;
    for scan in 0..SCANS {
        let hour = CENTRE_HOUR + settings.hours * (scan as f64 / (SCANS - 1) as f64 - 0.5);
        let [east, north, sight] = frame(hour, dec);
        let projected: [Option<[f64; 2]>; 8] = std::array::from_fn(|i| {
            (settings.stations & (1 << i) != 0 && dot(up[i], sight) >= cutoff)
                .then(|| [dot(ECEF_M[i], east), dot(ECEF_M[i], north)])
        });
        for (a, first) in projected.iter().enumerate() {
            let Some([ua, va]) = first else { continue };
            for (b, second) in projected.iter().enumerate().skip(a + 1) {
                let Some([ub, vb]) = second else { continue };
                let [re, im] = noise(settings.seed, scan, a, b, settings.sigma);
                samples.push(Visibility {
                    a: a as u8,
                    b: b as u8,
                    hour,
                    u: (ub - ua) * scale,
                    v: (vb - va) * scale,
                    re,
                    im,
                    sigma: settings.sigma,
                });
            }
        }
    }
    samples
}

pub fn observe(settings: &Settings) -> Result<(Image, Observation), String> {
    settings.validate()?;
    let mut samples = track(settings);
    if samples.is_empty() {
        return Err(format!(
            "No selected pair sees {} together above {MIN_ELEVATION_DEG}°. Select more stations or extend the track.",
            settings.target.name()
        ));
    }
    let image = model::render(settings.target, settings.source);
    for row in &mut samples {
        let [re, im] = visibility(&image, row.u, row.v);
        row.re += re;
        row.im += im;
    }
    let observation = Observation {
        schema: SCHEMA.into(),
        target: settings.target,
        frequency_ghz: settings.frequency_ghz,
        samples,
    };
    Ok((image, observation))
}

/// Complex phasors at pixel centres, generated by a single rotation per step.
fn phasors(step: f64) -> [[f64; 2]; N] {
    let (ds, dc) = step.sin_cos();
    let (mut s, mut c) = (-0.5 * (N - 1) as f64 * step).sin_cos();
    std::array::from_fn(|_| {
        let value = [c, s];
        (c, s) = (c * dc - s * ds, s * dc + c * ds);
        value
    })
}

/// Exact finite Fourier sum in Jy at (u, v) in Gλ. The kernel is
/// exp(−2πi(ux + vy)); increasing row indices run south, opposite to y.
pub fn visibility(image: &Image, u: f64, v: f64) -> [f64; 2] {
    let step = TAU * 1e9 * image.field_uas / (RAD_TO_UAS * N as f64);
    let x = phasors(-step * u);
    let y = phasors(step * v);
    let (mut re, mut im) = (0.0, 0.0);
    for (row, [cy, sy]) in image.pixels.as_chunks::<N>().0.iter().zip(y) {
        let (mut r, mut i) = (0.0, 0.0);
        for (flux, [cx, sx]) in row.iter().zip(&x) {
            r += flux * cx;
            i += flux * sx;
        }
        re += r * cy - i * sy;
        im += r * sy + i * cy;
    }
    [re, im]
}

/// Export a validated observation without rounding the measured quadratures.
pub fn csv(obs: &Observation) -> String {
    let mut text = String::from("hour,station_a,station_b,u_glambda,v_glambda,re_jy,im_jy,sigma_jy,amplitude_jy,phase_deg\n");
    for row in &obs.samples {
        writeln!(
            text,
            "{},{},{},{},{},{},{},{},{},{}",
            row.hour,
            STATIONS[row.a as usize],
            STATIONS[row.b as usize],
            row.u,
            row.v,
            row.re,
            row.im,
            row.sigma,
            row.re.hypot(row.im),
            row.im.atan2(row.re).to_degrees()
        )
        .expect("writing to a String is infallible");
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Target;

    #[test]
    fn pixel_centres_east_and_north_both_advance_negative_phase() {
        let mut image = Image {
            field_uas: RAD_TO_UAS * N as f64 * 5e-10,
            pixels: vec![0.0; N * N],
        };
        // Half a pixel east and half a pixel north of the phase centre.
        image.pixels[(N / 2 - 1) * N + N / 2] = 2.0;
        assert_eq!(visibility(&image, 0.0, 0.0), [2.0, 0.0]);
        for (u, v) in [(1.0, 0.0), (0.0, 1.0), (0.4, 0.6)] {
            let [re, im] = visibility(&image, u, v);
            assert!(re.abs() < 1e-12 && (im + 2.0).abs() < 1e-12);
            let [re, im] = visibility(&image, -u, -v);
            assert!(re.abs() < 1e-12 && (im - 2.0).abs() < 1e-12);
        }
    }

    #[test]
    fn greenwich_rotation_and_north_axis() {
        // Equatorial source at Greenwich transit, then 6 h to the west.
        let baseline = [1.0, 2.0, 3.0];
        let at_transit = frame(0.0, 0.0).map(|axis| dot(baseline, axis));
        assert_eq!(at_transit, [2.0, 3.0, 1.0]);
        let [u, v, w] = frame(6.0, 0.0).map(|axis| dot(baseline, axis));
        assert!((u - 1.0).abs() < 1e-12 && (w + 2.0).abs() < 1e-12);
        assert_eq!(v, 3.0);
    }

    #[test]
    fn default_tracks_span_local_and_intercontinental_scales() {
        for target in [Target::Sgra, Target::M87] {
            let rows = track(&Settings {
                target,
                ..Settings::default()
            });
            assert!((100..=220).contains(&rows.len()));
            assert!(rows.iter().all(|r| r.a < r.b));
            assert!(rows.iter().any(|r| r.u.hypot(r.v) < 0.003));
            assert!(rows.iter().any(|r| r.u.hypot(r.v) > 7.0));
            assert_eq!(rows.iter().any(|r| r.b == 7), target == Target::Sgra);
        }
    }

    #[test]
    fn removing_stations_preserves_common_noise_and_geometry() {
        let full = track(&Settings::default());
        let mut settings = Settings {
            stations: 0b1100,
            ..Settings::default()
        };
        let pair = track(&settings);
        let common = full.iter().filter(|r| r.a == 2 && r.b == 3);
        assert!(pair.len() > 1);
        assert!(common
            .map(|r| (r.hour, r.u, r.v, r.re, r.im))
            .eq(pair.iter().map(|r| (r.hour, r.u, r.v, r.re, r.im))));
        settings.seed += 1;
        let changed = track(&settings);
        assert!(pair
            .iter()
            .zip(changed)
            .all(|(a, b)| a.re != b.re && a.im != b.im));
    }

    #[test]
    fn csv_reports_correlated_flux_and_signed_phase_in_degrees() {
        let observation = Observation {
            schema: SCHEMA.into(),
            target: Target::Sgra,
            frequency_ghz: 230.0,
            samples: vec![Visibility {
                a: 0,
                b: 2,
                hour: 5.0,
                u: 1.0,
                v: -2.0,
                re: -0.5,
                im: -0.5,
                sigma: 0.01,
            }],
        };
        let text = csv(&observation);
        let mut columns = text.lines().nth(1).unwrap().split(',');
        let amplitude = columns.nth(8).unwrap().parse::<f64>().unwrap();
        let phase = columns.next().unwrap().parse::<f64>().unwrap();
        assert!((amplitude - 0.5_f64.sqrt()).abs() < 1e-12);
        assert!((phase + 135.0).abs() < 1e-12);
    }

    #[test]
    fn no_baseline_or_no_common_sky_returns_an_error() {
        let mut settings = Settings {
            stations: 1,
            ..Settings::default()
        };
        assert!(observe(&settings).is_err());
        settings.stations = (1 << 4) | (1 << 6); // Hawaii and Spain never overlap on Sgr A*.
        assert!(observe(&settings).unwrap_err().contains("Sgr A*"));
        settings.target = Target::M87;
        settings.source.mass_solar = settings.target.mass_scale();
        settings.stations = 1 | (1 << 7); // M87* is below the South Pole horizon.
        assert!(observe(&settings).unwrap_err().contains("M87*"));
    }
}
