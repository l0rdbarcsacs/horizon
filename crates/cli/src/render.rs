use std::{
    fs::File,
    io::{self, BufWriter, Seek, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
    time::{Duration, Instant},
};

use clap::{Args, ValueEnum};
use exr::{
    block::{self, writer::ChunksWriter, UncompressedBlock},
    meta::header::Header,
    prelude::{ChannelDescription, SampleType},
};
use horizon_optics::{light, lumen, params, transfer::transfer, Params, Vec2, Vec3, Vec4};
use horizon_physics::{
    ray::{trace, Fate, Hit},
    Camera,
};
use rayon::prelude::*;
use serde_json::json;

use super::{finite, Result, View};

#[derive(Clone, Copy, PartialEq, ValueEnum)]
enum Precision {
    /// Interactive optics kernel, run on CPU.
    F32,
    /// Reference geodesics; the shared material and color model remains f32.
    F64,
}

#[derive(Clone, Copy, ValueEnum)]
#[repr(u32)]
enum Disk {
    Off = 0,
    Opaque = 1,
    Thin = 2,
    /// Finite-height plasma in the cinematic profile; opaque disk in scientific mode.
    Volume = 3,
}

#[derive(Args)]
struct Scene {
    #[command(flatten)]
    view: View,
    /// Coordinate time in GM/c³.
    #[arg(long, default_value_t = 0.0, allow_negative_numbers = true, value_parser = finite)]
    time: f64,
    /// Display exposure for PNG and benchmark sRGB metrics. EXR remains scene-linear.
    #[arg(long, default_value_t = 1.0)]
    exposure: f32,
    #[arg(long, value_enum, default_value = "opaque")]
    disk: Disk,
    /// Extinction multiplier for the volume, from 0 (vacuum) to 4.
    #[arg(long, default_value_t = 1.0)]
    opacity: f32,
    /// Plasma scale height H/r, from 0.01 to 0.18.
    #[arg(long, default_value_t = 0.065)]
    thickness: f32,
    /// Select scientific instead of cinematic coloration.
    #[arg(long)]
    scientific: bool,
}

#[derive(Clone, Copy, ValueEnum)]
enum Resolution {
    Hd,
    #[value(name = "4k")]
    Uhd,
    #[value(name = "8k")]
    EightK,
}

#[derive(Args)]
pub(super) struct Render {
    #[command(flatten)]
    scene: Scene,
    #[arg(long, default_value_t = 1920, value_parser = clap::value_parser!(u32).range(1..=16384))]
    width: u32,
    #[arg(long, default_value_t = 1080, value_parser = clap::value_parser!(u32).range(1..=16384))]
    height: u32,
    /// Standard 16:9 export dimensions instead of --width and --height.
    #[arg(long, value_enum, conflicts_with_all = ["width", "height"])]
    preset: Option<Resolution>,
    /// Ray solver; both modes use the same linear-light material model.
    #[arg(long, value_enum, default_value = "f32")]
    precision: Precision,
    /// Interactive integration budget: 0 fast, 1 normal, 2 high.
    #[arg(long, default_value_t = 2, value_parser = clap::value_parser!(u32).range(0..=2))]
    quality: u32,
    /// Stratified samples per pixel, a square number from 1 through 1024.
    #[arg(long, default_value_t = 1, value_parser = sample_count)]
    samples: u32,
    /// Browser scene JSON. Repeat in order for a keyframed camera path.
    #[arg(long = "scene", conflicts_with_all = ["spin","radius","inclination","azimuth","fov","yaw","pitch","roll","velocity","radial","time","disk","opacity","thickness","exposure","scientific","quality"])]
    snapshots: Vec<PathBuf>,
    /// Sample two or more scenes into numbered files, including both endpoints.
    #[arg(long, requires = "snapshots", value_parser = clap::value_parser!(u32).range(2..=65536))]
    frames: Option<u32>,
    /// Output file. Extension selects .png (sRGB8) or .exr (linear RGB32F).
    #[arg(short, long, default_value = "horizon.png")]
    output: PathBuf,
}

fn sample_count(value: &str) -> Result<u32, &'static str> {
    let samples = value.parse::<u32>().map_err(|_| "expected an integer")?;
    if (1..=1024).contains(&samples) && samples.isqrt().pow(2) == samples {
        Ok(samples)
    } else {
        Err("expected a perfect square in [1, 1024], e.g. 1, 4, 9, 256 or 1024")
    }
}

#[derive(Clone, Copy)]
struct Frame {
    camera: Camera,
    p: Params,
    width: u32,
    height: u32,
}

impl Scene {
    fn frame(&self, width: u32, height: u32, precision: Precision, quality: u32) -> Result<Frame> {
        let camera = self.view.camera()?;
        if !self.exposure.is_finite() || self.exposure <= 0.0 {
            return Err("--exposure must be finite and greater than zero".into());
        }
        if !(self.time as f32).is_finite() {
            return Err("--time exceeds the material model's f32 range".into());
        }
        if !(0.0..=4.0).contains(&self.opacity) {
            return Err("--opacity must be in [0, 4]".into());
        }
        if !(0.01..=0.18).contains(&self.thickness) {
            return Err("--thickness must be in [0.01, 0.18]".into());
        }
        let mut p = params(
            &camera,
            width,
            height,
            self.time,
            self.exposure,
            self.disk as u32,
            self.scientific,
            quality,
        );
        p.lens.z = self.opacity;
        p.lens.w = self.thickness;
        if precision == Precision::F32 {
            let radius = p.hole.y;
            let spin = p.hole.x;
            if radius <= 1.0 + (1.0 - spin * spin).sqrt() || !radius.powi(4).is_finite() {
                return Err(
                    "--radius cannot resolve the exterior Kerr metric at f32 precision".into(),
                );
            }
            if 1.0 - p.look.z * p.look.z - p.look.w * p.look.w <= 0.0 {
                return Err("observer speed rounds to the speed of light at f32 precision".into());
            }
        }
        Ok(Frame {
            camera,
            p,
            width,
            height,
        })
    }
}

#[derive(Clone, Copy, Default)]
struct Sample {
    hdr: Vec3,
    // Keep the original radial, redshift and delay observables for comparison,
    // before the shared material's conversion to single precision.
    primary: [f64; 3],
    // Positive for a second disk crossing, otherwise the optics fate code.
    background: i8,
}

fn material_hit(hit: &Hit) -> Vec4 {
    Vec4::new(hit.r as f32, hit.phi as f32, hit.g as f32, hit.delay as f32)
}

impl Frame {
    #[inline]
    fn uv(&self, x: f64, y: f64) -> (f64, f64) {
        let h = f64::from(self.height);
        ((2.0 * x - f64::from(self.width)) / h, (h - 2.0 * y) / h)
    }

    // Use the independent f64 orbit, with the same plasma material as the live
    // renderer. Its azimuth already includes dragging, so no rotation is due.
    fn volume(&self, path: &horizon_physics::ray::Trace) -> Vec4 {
        let Some(first) = path.points.first() else {
            return Vec4::ZERO;
        };
        let position = |point: &horizon_physics::ray::Sample| {
            let (st, ct) = point.theta.sin_cos();
            let (sp, cp) = (point.phi - self.camera.azimuth).sin_cos();
            let inv_sigma = (point.r * point.r + (self.camera.spin * ct).powi(2)).recip();
            (
                Vec4::new(
                    point.r.recip() as f32,
                    (st * cp) as f32,
                    (st * sp) as f32,
                    ct as f32,
                ),
                inv_sigma,
            )
        };
        let mut acc = Vec4::ZERO;
        let mut prev = first;
        let (mut q, mut inv_sigma) = position(first);
        for point in &path.points[1..] {
            let (next, next_inv) = position(point);
            // dλ_Mino = dλ_affine / Σ. Integrate on the adaptive camera path.
            let h = (point.affine - prev.affine) * 0.5 * (inv_sigma + next_inv);
            acc = lumen::march(
                &self.p,
                q,
                next,
                Vec2::new(0.0, -prev.t as f32),
                Vec2::new(0.0, (prev.t - point.t) as f32),
                h as f32,
                path.energy as f32,
                path.lz as f32,
                acc,
            );
            q = next;
            inv_sigma = next_inv;
            prev = point;
        }
        acc
    }

    fn reference(&self, u: f64, v: f64) -> (Vec4, Vec4, [f64; 3]) {
        let path = trace(&self.camera, u, v);
        let mut hit = Vec4::ZERO;
        let mut primary = [0.0; 3];
        if self.p.disk.w > 2.5 {
            hit = self.volume(&path);
        } else if self.p.disk.w > 0.5 {
            if let Some(first) = path.hits.first() {
                hit = material_hit(first);
                primary = [first.r, first.g, first.delay];
            }
            if self.p.disk.w > 1.5 {
                if let Some(second) = path.hits.get(1) {
                    return (hit, material_hit(second), primary);
                }
            }
        }
        let back = match path.fate {
            Fate::Escaped => {
                let sky = path
                    .points
                    .last()
                    .expect("escaped ray has a terminal direction");
                let (st, ct) = sky.theta.sin_cos();
                let (sp, cp) = sky.phi.sin_cos();
                Vec4::new((st * cp) as f32, (st * sp) as f32, ct as f32, 0.0)
            }
            Fate::Captured => Vec4::new(0.0, 0.0, 0.0, -1.0),
            Fate::Unresolved => Vec4::new(0.0, 0.0, 0.0, -2.0),
        };
        (hit, back, primary)
    }

    #[inline]
    fn sample(&self, x: f64, y: f64, precision: Precision) -> Sample {
        let (u, v) = self.uv(x, y);
        let uv = Vec2::new(u as f32, v as f32);
        let (hit, back, primary) = match precision {
            Precision::F32 => {
                let (hit, back) = transfer(&self.p, uv);
                // In the volume the record is integrated RGBA, not a surface event.
                let primary = if self.p.disk.w > 2.5 {
                    [0.0; 3]
                } else {
                    [f64::from(hit.x), f64::from(hit.z), f64::from(hit.w)]
                };
                (hit, back, primary)
            }
            Precision::F64 => self.reference(u, v),
        };
        Sample {
            hdr: light::radiance(&self.p, uv, hit, back),
            primary,
            background: if back.w > 0.0 { 1 } else { back.w as i8 },
        }
    }
}

struct Raster {
    frame: Frame,
    precision: Precision,
    grid: u32,
    unresolved: AtomicU64,
}

impl Render {
    fn dimensions(&self) -> (u32, u32) {
        match self.preset {
            Some(Resolution::Hd) => (1920, 1080),
            Some(Resolution::Uhd) => (3840, 2160),
            Some(Resolution::EightK) => (7680, 4320),
            None => (self.width, self.height),
        }
    }

    pub(super) fn run(self) -> Result<()> {
        let (width, height) = self.dimensions();
        let extension = self
            .output
            .extension()
            .and_then(|ext| ext.to_str())
            .unwrap_or_default();
        let linear = extension.eq_ignore_ascii_case("exr");
        if !linear && !extension.eq_ignore_ascii_case("png") {
            return Err("--output must end in .png or .exr".into());
        }
        if self.snapshots.is_empty() {
            let frame = self
                .scene
                .frame(width, height, self.precision, self.quality)?;
            return self.write_frame(frame, &self.output, linear);
        }
        let shots = self
            .snapshots
            .iter()
            .map(|path| horizon_scene::Shot::load(path))
            .collect::<io::Result<Vec<_>>>()?;
        let frame = |shot: horizon_scene::Shot| Frame {
            camera: shot.cam,
            p: shot.optics(width, height),
            width,
            height,
        };
        if shots.len() == 1 && self.frames.is_none() {
            if self.output.try_exists()?
                && self.output.canonicalize()? == self.snapshots[0].canonicalize()?
            {
                return Err("Output must not overwrite the scene".into());
            }
            return self.write_frame(frame(shots[0]), &self.output, linear);
        }
        let frames = self.frames.ok_or("Multiple scenes require --frames")?;
        if shots.len() < 2 || shots.len() > frames as usize {
            return Err("Supply at least two keyframes and at least one frame per keyframe".into());
        }
        if shots.iter().any(|s| {
            (s.disk, s.scientific, s.quality)
                != (shots[0].disk, shots[0].scientific, shots[0].quality)
        }) {
            return Err("All keyframes must share disk, display profile and quality".into());
        }
        let stem = self
            .output
            .file_stem()
            .and_then(|s| s.to_str())
            .ok_or("Invalid sequence name")?;
        for index in 0..frames {
            let x = f64::from(index) * (shots.len() - 1) as f64 / f64::from(frames - 1);
            let left = (x as usize).min(shots.len() - 2);
            let shot = shots[left].interpolate(shots[left + 1], x - left as f64);
            let path = self
                .output
                .with_file_name(format!("{stem}-{index:05}.{extension}"));
            self.write_frame(frame(shot), &path, linear)?;
        }
        Ok(())
    }

    fn write_frame(&self, mut frame: Frame, output: &Path, linear: bool) -> Result<()> {
        if linear {
            frame.p.disk.z = 1.0;
        }
        let raster = Raster {
            frame,
            precision: self.precision,
            grid: self.samples.isqrt(),
            unresolved: AtomicU64::new(0),
        };
        let start = Instant::now();
        let file = if self.frames.is_some() {
            File::create_new(output)?
        } else {
            File::create(output)?
        };
        let mut writer = BufWriter::new(file);
        if linear {
            raster.exr(&mut writer)?;
        } else {
            raster.png(&mut writer)?;
        }
        writer.flush()?;
        eprintln!(
            "{}: {}x{}, {} spp, {} unresolved rays, {:.3} s",
            output.display(),
            frame.width,
            frame.height,
            self.samples,
            raster.unresolved.into_inner(),
            start.elapsed().as_secs_f64()
        );
        Ok(())
    }
}

impl Raster {
    fn pixel(&self, x: usize, y: usize) -> io::Result<Vec3> {
        let mut sum = Vec3::ZERO;
        let step = 1.0 / f64::from(self.grid);
        for sy in 0..self.grid {
            for sx in 0..self.grid {
                let px = x as f64 + (f64::from(sx) + 0.5) * step;
                let py = y as f64 + (f64::from(sy) + 0.5) * step;
                let sample = self.frame.sample(px, py, self.precision);
                if sample.background == -2 {
                    self.unresolved.fetch_add(1, Ordering::Relaxed);
                }
                sum += sample.hdr;
            }
        }
        if !sum.is_finite() {
            return Err(io::Error::other(format!(
                "non-finite radiance at ({x},{y})"
            )));
        }
        Ok(sum / (self.grid * self.grid) as f32)
    }

    fn png(&self, out: impl Write) -> Result<()> {
        let mut encoder = png::Encoder::new(out, self.frame.width, self.frame.height);
        encoder.set_color(png::ColorType::Rgb);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.set_source_srgb(png::SrgbRenderingIntent::Perceptual);
        let mut writer = encoder.write_header()?;
        let mut stream = writer.stream_writer()?;
        // PNG requires rows in order. Keep only one strip of display pixels;
        // within a strip the workers can steal work even on a single wide row.
        let w = self.frame.width as usize;
        let h = self.frame.height as usize;
        let rows = h.min(32);
        let mut strip = vec![0_u8; 3 * w * rows];
        for y in (0..h).step_by(rows) {
            let active = &mut strip[..3 * w * rows.min(h - y)];
            active.par_chunks_exact_mut(3).enumerate().try_for_each(
                |(i, rgb)| -> io::Result<()> {
                    let hdr = self.pixel(i % w, y + i / w)?;
                    let display = light::tonemap(&self.frame.p, hdr);
                    if !display.is_finite() {
                        return Err(io::Error::other("non-finite display color"));
                    }
                    rgb.copy_from_slice(&display.to_array().map(|c| (255.0 * c).round() as u8));
                    Ok(())
                },
            )?;
            stream.write_all(active)?;
        }
        stream.finish()?;
        writer.finish()?;
        Ok(())
    }

    fn exr(&self, out: impl Write + Seek) -> Result<()> {
        let size = (self.frame.width as usize, self.frame.height as usize);
        let channels = ["B", "G", "R"]
            .into_iter()
            .map(|name| ChannelDescription::named(name, SampleType::F32))
            .collect();
        let header = Header::new("HORIZON".into(), size, channels);
        block::write(
            out,
            std::iter::once(header).collect(),
            true,
            |meta, writer| {
                // One real EXR tile in flight. Each row is planar in header order;
                // the block compressor handles byte order and the file offset table.
                for (number, index) in block::enumerate_ordered_header_block_indices(&meta.headers)
                {
                    let w = index.pixel_size.width();
                    let mut data = vec![0_u8; 12 * index.pixel_size.area()];
                    data.par_chunks_exact_mut(12 * w).enumerate().try_for_each(
                        |(dy, row)| -> io::Result<()> {
                            let y = index.pixel_position.y() + dy;
                            for dx in 0..w {
                                let c = self.pixel(index.pixel_position.x() + dx, y)?;
                                for (plane, value) in [c.z, c.y, c.x].into_iter().enumerate() {
                                    let offset = (plane * w + dx) * 4;
                                    row[offset..offset + 4].copy_from_slice(&value.to_ne_bytes());
                                }
                            }
                            Ok(())
                        },
                    )?;
                    let chunk =
                        UncompressedBlock { index, data }.compress_to_chunk(&meta.headers)?;
                    writer.write_chunk(number, chunk)?;
                }
                Ok(())
            },
        )?;
        Ok(())
    }
}

#[derive(Args)]
pub(super) struct Benchmark {
    #[command(flatten)]
    scene: Scene,
    #[arg(long, default_value_t = 64, value_parser = clap::value_parser!(u32).range(1..=16384))]
    width: u32,
    #[arg(long, default_value_t = 36, value_parser = clap::value_parser!(u32).range(1..=16384))]
    height: u32,
    /// Frames in the deterministic yaw sweep, one coordinate tg apart.
    #[arg(long, default_value_t = 4, value_parser = clap::value_parser!(u32).range(1..=10000))]
    frames: u32,
    /// Total yaw change in degrees from the initial camera to the final frame.
    #[arg(long, default_value_t = 12.0, allow_negative_numbers = true, value_parser = finite)]
    sweep: f64,
}

#[derive(Default)]
struct Comparison {
    elapsed: Duration,
    unresolved: u32,
    back_mismatches: u32,
    hit_mismatches: u32,
    common: u32,
    hit_error: [f64; 3],
    squared_error: f64,
    srgb_error: f64,
}

impl Comparison {
    fn record(&mut self, p: &Params, actual: Sample, expected: Sample) {
        self.unresolved += u32::from(actual.background == -2);
        self.back_mismatches += u32::from(actual.background != expected.background);
        let hit = actual.primary[0] > 0.0;
        let reference_hit = expected.primary[0] > 0.0;
        self.hit_mismatches += u32::from(hit != reference_hit);
        if hit && reference_hit {
            self.common += 1;
            for (i, error) in self.hit_error.iter_mut().enumerate() {
                *error += (actual.primary[i] - expected.primary[i]).abs();
            }
        }
        self.squared_error += (actual.hdr - expected.hdr).as_dvec3().length_squared();
        let display_delta = light::tonemap(p, actual.hdr) - light::tonemap(p, expected.hdr);
        self.srgb_error += f64::from(display_delta.abs().element_sum());
    }
}

impl Frame {
    fn timed_strip(&self, start: usize, dest: &mut [Sample], precision: Precision) -> Duration {
        let width = self.width as usize;
        let now = Instant::now();
        dest.par_iter_mut()
            .enumerate()
            .for_each(|(offset, sample)| {
                let i = start + offset;
                *sample = self.sample(
                    (i % width) as f64 + 0.5,
                    (i / width) as f64 + 0.5,
                    precision,
                );
            });
        now.elapsed()
    }
}

impl Benchmark {
    pub(super) fn run(self) -> Result<()> {
        let base = self
            .scene
            .frame(self.width, self.height, Precision::F32, 0)?;
        let pixels = self.width * self.height;
        let capacity = (pixels as usize).min(16384);
        let mut reference = vec![Sample::default(); capacity];
        let mut interactive = vec![Sample::default(); capacity];
        let threads = rayon::current_num_threads();
        let mut out = io::stdout().lock();
        for index in 0..self.frames {
            let fraction = f64::from(index) / f64::from((self.frames - 1).max(1));
            let mut frame = base;
            frame.camera.yaw += ((self.sweep * fraction) % 360.0).to_radians();
            frame.p.look.x = frame.camera.yaw as f32;
            frame
                .p
                .set_time((self.scene.time + f64::from(index)) as f32);
            let mut elapsed = Duration::ZERO;
            let mut unresolved = 0_usize;
            let mut stats: [Comparison; 3] = Default::default();
            for start in (0..pixels as usize).step_by(capacity) {
                let count = capacity.min(pixels as usize - start);
                let truth = &mut reference[..count];
                let test = &mut interactive[..count];
                frame.p.fx.y = 2.0;
                elapsed += frame.timed_strip(start, truth, Precision::F64);
                unresolved += truth.iter().filter(|s| s.background == -2).count();
                for (quality, comparison) in stats.iter_mut().enumerate() {
                    frame.p.fx.y = quality as f32;
                    comparison.elapsed += frame.timed_strip(start, test, Precision::F32);
                    for (&actual, &expected) in test.iter().zip(truth.iter()) {
                        comparison.record(&frame.p, actual, expected);
                    }
                }
            }
            let channels = f64::from(pixels) * 3.0;
            for (quality, stat) in stats.iter().enumerate() {
                if !(stat.squared_error.is_finite()
                    && stat.srgb_error.is_finite()
                    && stat.hit_error.iter().all(|e| e.is_finite()))
                {
                    return Err(format!(
                        "non-finite benchmark result in frame {index} at quality {quality}"
                    )
                    .into());
                }
                let mean_hit = |i: usize| {
                    (stat.common > 0).then(|| stat.hit_error[i] / f64::from(stat.common))
                };
                writeln!(
                    out,
                    "{}",
                    json!({
                        "frame": index, "threads": threads, "width": self.width, "height": self.height,
                        "yaw_rad": frame.camera.yaw, "time_tg": frame.p.view.w, "quality": quality,
                        "f64_ms": elapsed.as_secs_f64() * 1000.0,
                        "f32_ms": stat.elapsed.as_secs_f64() * 1000.0,
                        "f32_rays_per_second": f64::from(pixels) / stat.elapsed.as_secs_f64(),
                        "f64_unresolved": unresolved, "f32_unresolved": stat.unresolved,
                        "background_mismatches": stat.back_mismatches, "hit_mismatches": stat.hit_mismatches,
                        "common_hits": stat.common, "radius_mae_rg": mean_hit(0), "g_mae": mean_hit(1),
                        "delay_mae_tg": mean_hit(2), "linear_rgb_rmse": (stat.squared_error / channels).sqrt(),
                        "srgb_mae": stat.srgb_error / channels
                    })
                )?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Cli, Command};
    use clap::Parser;

    #[test]
    fn bounded_dimensions_and_square_strata() {
        for (flag, bad) in [
            ("--width", "0"),
            ("--height", "16385"),
            ("--samples", "2"),
            ("--samples", "0"),
            ("--samples", "1089"),
        ] {
            assert!(Cli::try_parse_from(["horizon-cli", "render", flag, bad]).is_err());
        }
        let cli =
            Cli::try_parse_from(["horizon-cli", "render", "--width", "16384", "--height", "1"])
                .unwrap();
        let Command::Render(r) = cli.command else {
            unreachable!()
        };
        let frame = r
            .scene
            .frame(r.width, r.height, r.precision, r.quality)
            .unwrap();
        assert_eq!(frame.uv(0.5, 0.5), (-16383.0, 0.0));
        assert_eq!(frame.uv(16383.5, 0.5), (16383.0, 0.0));
    }

    #[test]
    fn cinema_grid_and_sample_limits_are_independent() {
        let cli = Cli::try_parse_from([
            "horizon-cli",
            "render",
            "--preset",
            "8k",
            "--samples",
            "1024",
        ])
        .unwrap();
        let Command::Render(r) = cli.command else {
            unreachable!()
        };
        assert_eq!(r.dimensions(), (7680, 4320));
        assert_eq!(r.samples.isqrt(), 32);
        assert!(
            Cli::try_parse_from(["horizon-cli", "render", "--preset", "8k", "--height", "1"])
                .is_err()
        );
    }

    #[test]
    fn odd_edge_tiles_match_the_tonemapped_png_across_strip_boundaries() -> Result<()> {
        use exr::block::reader::ChunksReader;
        use std::io::Cursor;

        let cli = Cli::try_parse_from(["horizon-cli", "render", "--exposure", "0.5"])?;
        let Command::Render(r) = cli.command else {
            unreachable!()
        };
        let frame = r.scene.frame(65, 33, r.precision, 0)?;
        let raster = Raster {
            frame,
            precision: r.precision,
            grid: 1,
            unresolved: AtomicU64::new(0),
        };
        let mut png = Vec::new();
        raster.png(&mut png)?;
        let mut reader = png::Decoder::new(png.as_slice()).read_info()?;
        let mut display = vec![0; reader.output_buffer_size()];
        let info = reader.next_frame(&mut display)?;
        assert_eq!((info.width, info.height), (65, 33));

        let mut exr = Cursor::new(Vec::new());
        raster.exr(&mut exr)?;
        exr.rewind()?;
        let mut covered = 0;
        block::read(exr, true)?
            .all_chunks(true)?
            .decompress_sequential(true, |_, tile| {
                let w = tile.index.pixel_size.width();
                for (y, row) in tile.data.chunks_exact(w * 12).enumerate() {
                    for x in 0..w {
                        let channel = |i: usize| {
                            let off = 4 * (w * i + x);
                            f32::from_ne_bytes(row[off..off + 4].try_into().unwrap())
                        };
                        let hdr = Vec3::new(channel(2), channel(1), channel(0));
                        let rgb = light::tonemap(&frame.p, hdr)
                            .to_array()
                            .map(|c| (255.0 * c).round() as u8);
                        let p = tile.index.pixel_position;
                        let offset = 3 * ((p.y() + y) * 65 + p.x() + x);
                        assert_eq!(display[offset..offset + 3], rgb);
                        covered += 1;
                    }
                }
                Ok(())
            })?;
        assert_eq!(covered, 65 * 33);
        Ok(())
    }
    #[test]
    fn f32_rejects_observer_whose_radius_rounds_onto_the_horizon() {
        let cli = Cli::try_parse_from(["horizon-cli", "render", "--radius", "2.00000001"]).unwrap();
        let Command::Render(r) = cli.command else {
            unreachable!()
        };
        assert!(r.scene.frame(1, 1, Precision::F32, 0).is_err());
        assert_eq!(
            r.scene
                .frame(1, 1, Precision::F64, 0)
                .unwrap()
                .camera
                .radius,
            2.00000001
        );
    }
}
