//! Bake HYG v4.1 once, without any catalogue parser or image codec in the renderer.
use std::error::Error;
use std::f64::consts::{FRAC_PI_2, PI, TAU};
use std::fs::File;
use std::io::{BufWriter, Write};

const WIDTH: usize = 2048;
const HEIGHT: usize = 1024;
const STEP: f64 = PI / HEIGHT as f64;
// Peak-channel flux in equatorial texel areas: 3.2 * STEP² preserves the
// original V=3 solid-angle integral of 1.25 * (π / 640)².
const FLUX_AT_THREE: f64 = 3.2;

type Rgb = [f64; 3];

/// Ballesteros B-V temperature, then three blackbody samples relative to a
/// 6500 K white point. Colour the source without changing its peak-channel flux.
fn colour(bv: Option<f64>) -> Rgb {
    let Some(bv) = bv else { return [1.0; 3] };
    let index = 0.92 * bv.clamp(-0.4, 2.0);
    let temperature = 4600.0 * (1.0 / (index + 1.7) + 1.0 / (index + 0.62));
    let rgb = [610.0, 550.0, 465.0].map(|nm| {
        let c = 14_387_769.0_f64 / nm;
        (c / 6500.0).exp_m1() / (c / temperature).exp_m1()
    });
    let peak = rgb[0].max(rgb[1]).max(rgb[2]);
    rgb.map(|v| v / peak)
}

/// RGB mantissas and a common base-two exponent biased by 32. Black texels
/// are all zero for compression. Linear RGB = (RGB / 255) * 2^(A - 32).
fn pack(rgb: Rgb) -> [u8; 4] {
    let peak = rgb[0].max(rgb[1]).max(rgb[2]);
    if peak == 0.0 {
        return [0; 4];
    }
    let exponent = peak.log2().ceil().max(-32.0);
    let scale = 255.0 * (-exponent).exp2();
    let [r, g, b] = rgb.map(|c| (c * scale).round() as u8);
    [r, g, b, (exponent + 32.0) as u8]
}

/// High nibble: black texels to skip. Low nibble: verbatim RGBE texels.
/// Either run can continue in the next span, including across row boundaries.
fn write_spans(
    mut writer: impl Write,
    texels: impl Iterator<Item = [u8; 4]>,
) -> std::io::Result<()> {
    let mut texels = texels.peekable();
    let mut literals = [[0; 4]; 15];
    while texels.peek().is_some() {
        let mut skip = 0;
        while skip < 15 && texels.next_if_eq(&[0; 4]).is_some() {
            skip += 1;
        }
        let mut count = 0;
        while count < literals.len() {
            let Some(pixel) = texels.next_if(|p| *p != [0; 4]) else {
                break;
            };
            literals[count] = pixel;
            count += 1;
        }
        writer.write_all(&[(skip << 4) | count as u8])?;
        writer.write_all(literals[..count].as_flattened())?;
    }
    Ok(())
}

struct Atlas {
    pixels: Vec<Rgb>,
    kernel: Vec<(usize, f64)>,
}

impl Atlas {
    fn new() -> Self {
        Self {
            pixels: vec![[0.0; 3]; WIDTH * HEIGHT],
            kernel: Vec::new(),
        }
    }

    fn add(&mut self, ra_hours: f64, dec_deg: f64, mag: f64, rgb: Rgb) {
        let flux = FLUX_AT_THREE * 10.0_f64.powf(0.4 * (3.0 - mag));
        // Resolve bright cores across neighbouring samples, even when a star
        // falls exactly on a texel. Keep faint stars compact; above V=3 flux,
        // grow the PSF area rather than clipping (Sirius peaks near 10).
        let visibility = (flux / FLUX_AT_THREE).sqrt().min(1.0);
        let variance = 0.48_f64.powi(2)
            + (0.75_f64.powi(2) - 0.48_f64.powi(2)) * visibility
            + (flux - FLUX_AT_THREE).max(0.0) / (TAU * 12.0);
        let sigma_sq = variance * STEP * STEP;
        let radius = (2.3 + 0.7 * visibility) * sigma_sq.sqrt();
        let limit = (0.5 * radius).sin().powi(2);
        let dec = dec_deg.to_radians();
        let cos_dec = dec.cos();
        let cx = ra_hours * WIDTH as f64 / 24.0 - 0.5;
        let cy = (FRAC_PI_2 - dec) / STEP - 0.5;
        let first = (cy - radius / STEP).ceil().max(0.0) as usize;
        let last = ((cy + radius / STEP).floor() as usize).min(HEIGHT - 1);

        // Haversine distance keeps the PSF round even near the poles. Solve
        // for the supported longitude span on each row, crossing 0h as needed.
        self.kernel.clear();
        let mut integral = 0.0;
        for y in first..=last {
            let lat = FRAC_PI_2 - (y as f64 + 0.5) * STEP;
            let area = lat.cos(); // solid angle in equatorial texel units
            let scale = area * cos_dec;
            let vertical = ((lat - dec) * 0.5).sin().powi(2);
            let range = ((limit - vertical) / scale).clamp(0.0, 1.0);
            let extent = 2.0 * range.sqrt().asin() / STEP;
            let left = (cx - extent).ceil() as i32;
            let right = ((cx + extent).floor() as i32).min(left + WIDTH as i32 - 1);
            for x in left..=right {
                let half_lon = (x as f64 - cx) * STEP * 0.5;
                let hav = vertical + scale * half_lon.sin().powi(2);
                // Taper the Gaussian smoothly to zero at its angular cutoff.
                // A hard cutoff makes neighbours blink in at subpixel offsets.
                let edge = (3.0 * (limit - hav) / limit).clamp(0.0, 1.0);
                let weight = (-2.0 * hav / sigma_sq).exp() * edge * edge * (3.0 - 2.0 * edge);
                let index = y * WIDTH + x.rem_euclid(WIDTH as i32) as usize;
                self.kernel.push((index, weight));
                integral += weight * area;
            }
        }
        // Normalize the actual discrete kernel, not a continuous approximation.
        // Neighbours and multiple systems add before quantization.
        let gain = flux / integral;
        for &(index, weight) in &self.kernel {
            let intensity = gain * weight;
            for (channel, value) in self.pixels[index].iter_mut().zip(rgb) {
                *channel += intensity * value;
            }
        }
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args_os().skip(1);
    let (Some(source), Some(destination), None) = (args.next(), args.next(), args.next()) else {
        return Err("usage: horizon-sky <source.csv> <destination.bin>".into());
    };
    if source == destination {
        return Err("the catalogue and output file must be distinct".into());
    }
    let mut reader = csv::ReaderBuilder::new()
        .trim(csv::Trim::All)
        .from_path(source)?;
    let headers = reader.headers()?;
    let column = |key: &str| {
        headers
            .iter()
            .position(|h| h == key)
            .ok_or_else(|| format!("missing HYG column: {key}"))
    };
    let (id, ra, dec, mag, ci) = (
        column("id")?,
        column("ra")?,
        column("dec")?,
        column("mag")?,
        column("ci")?,
    );
    let mut atlas = Atlas::new();
    let mut record = csv::StringRecord::new();
    let mut count = 0;
    while reader.read_record(&mut record)? {
        // HYG id 0 is Sol. Missing photometry is not a zero-magnitude star.
        if &record[id] == "0" || record[mag].is_empty() {
            continue;
        }
        let number = |field: usize| {
            record[field]
                .parse::<f64>()
                .ok()
                .filter(|v| v.is_finite())
                .ok_or_else(|| {
                    format!(
                        "invalid numeric value '{}' for HYG id {}",
                        &record[field], &record[id]
                    )
                })
        };
        let (hours, degrees) = (number(ra)?, number(dec)?);
        if !(0.0..=24.0).contains(&hours) || !(-90.0..=90.0).contains(&degrees) {
            return Err(format!("invalid J2000 position for HYG id {}", &record[id]).into());
        }
        let bv = if record[ci].is_empty() {
            None
        } else {
            Some(number(ci)?)
        };
        atlas.add(hours, degrees, number(mag)?, colour(bv));
        count += 1;
    }
    if count == 0 {
        return Err("no stellar photometry found".into());
    }
    let mut writer = BufWriter::new(File::create(destination)?);
    write_spans(&mut writer, atlas.pixels.into_iter().map(pack))?;
    writer.flush()?;
    eprintln!("Baked {count} HYG stars into {WIDTH} x {HEIGHT} RGBE texels");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bright_cores_are_resolved_at_texel_centres_and_corners() {
        let mut atlas = Atlas::new();
        let half_step = STEP.to_degrees() * 0.5;
        atlas.add(6.0 + half_step / 15.0, -half_step, -1.46, [1.0; 3]);
        atlas.add(12.0, 0.0, -1.46, [1.0; 3]);
        let row = WIDTH * (HEIGHT / 2);
        let centre = row + WIDTH / 4;
        let peak = atlas.pixels[centre][0];
        let neighbour = atlas.pixels[centre + 1][0];
        let diagonal = atlas.pixels[centre + WIDTH + 1][0];
        let corner = atlas.pixels[row + WIDTH / 2][0];
        assert!((8.0..12.0).contains(&peak), "{peak}");
        assert!(peak > neighbour && neighbour > diagonal && diagonal > 0.6 * peak);
        assert!((0.9..1.0).contains(&(corner / peak)), "{corner} vs {peak}");
    }

    #[test]
    fn wrapped_polar_and_coincident_sources_preserve_integrated_flux() {
        let mut atlas = Atlas::new();
        atlas.add(0.0, 0.0, 3.0, [1.0; 3]);
        atlas.add(24.0, 0.0, 5.5, [1.0; 3]);
        atlas.add(9.42, 89.98, 3.0, [1.0; 3]);
        let equator = WIDTH * (HEIGHT / 2);
        assert!(atlas.pixels[equator][0] > 0.0);
        assert!(atlas.pixels[equator + WIDTH - 1][0] > 0.0);
        let mut integral = 0.0;
        for (y, row) in atlas.pixels.as_chunks::<WIDTH>().0.iter().enumerate() {
            let area = ((y as f64 + 0.5) * STEP).sin();
            for &rgb in row {
                let [r, _, _, e] = pack(rgb);
                integral += area * f64::from(r) / 255.0 * (f64::from(e) - 32.0).exp2();
            }
        }
        let expected = FLUX_AT_THREE * 2.1;
        assert!((integral / expected - 1.0).abs() < 0.005, "{integral}");
    }
}
