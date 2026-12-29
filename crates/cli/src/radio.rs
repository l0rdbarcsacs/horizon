//! Native observation, aperture synthesis and inference. Only the observation
//! crosses the forward/inverse boundary; no injected source is serialized.
use std::{
    fs::File,
    io::{self, BufReader, Read, Write},
    path::{Path, PathBuf},
};

use clap::Args;
use horizon_radio::{
    array, eht, imaging, model::Atlas, oracle, Image, Observation, Settings, Source, Target, N,
};

use super::{finite, Result};

#[derive(Args)]
pub(super) struct Observe {
    /// Sky position and distance: sgra (Sgr A*) or m87 (M87*).
    #[arg(long, default_value = "sgra", value_parser = parse_target)]
    target: Target,
    /// Solar masses, within 70–130% of the target default (4e6 or 6.5e9).
    #[arg(long, value_parser = finite)]
    mass: Option<f64>,
    /// Dimensionless Kerr spin, -0.9 to +0.9.
    #[arg(long, default_value_t = Settings::default().source.spin, allow_negative_numbers = true, value_parser = finite)]
    spin: f64,
    /// Degrees, 15–85 (default 57 for Sgr A*, 17 for M87*).
    #[arg(long, value_parser = finite)]
    inclination: Option<f64>,
    /// Observing frequency in GHz, 86–345.
    #[arg(long, default_value_t = Settings::default().frequency_ghz, value_parser = finite)]
    frequency: f64,
    /// Earth rotation synthesis duration in hours, 1–12.
    #[arg(long, default_value_t = Settings::default().hours, value_parser = finite)]
    hours: f64,
    /// Decimal bitmask: ALMA 1, APEX 2, SMT 4, LMT 8, JCMT 16, SMA 32, PV 64, SPT 128.
    #[arg(long, default_value_t = Settings::default().stations, value_parser = clap::value_parser!(u16).range(1..=255))]
    stations: u16,
    /// Independent RMS noise per real and imaginary component in Jy, 0.001–0.20.
    #[arg(long, default_value_t = Settings::default().sigma, value_parser = finite)]
    sigma: f64,
    /// Thermal noise seed.
    #[arg(long, default_value_t = Settings::default().seed)]
    seed: u32,
    /// Visibility JSON without source parameters; - writes to stdout.
    #[arg(short, long, default_value = "-")]
    output: PathBuf,
    /// Also export complex visibilities, amplitudes and phases as CSV.
    #[arg(long)]
    csv: Option<PathBuf>,
    /// Source brightness PNG (Jy/pixel), north up and east right.
    #[arg(long)]
    image: Option<PathBuf>,
    /// Compare normalized M87* amplitudes to EHT April 11, 2017 (CSV; not fitted).
    #[arg(long)]
    eht: Option<PathBuf>,
}

fn parse_target(value: &str) -> Result<Target, &'static str> {
    match value {
        "sgra" => Ok(Target::Sgra),
        "m87" => Ok(Target::M87),
        _ => Err("expected sgra or m87"),
    }
}

impl Observe {
    pub(super) fn run(self) -> Result<()> {
        let settings = Settings {
            target: self.target,
            source: Source {
                mass_solar: self.mass.unwrap_or_else(|| self.target.mass_scale()),
                spin: self.spin,
                inclination_deg: self.inclination.unwrap_or(match self.target {
                    Target::Sgra => Settings::default().source.inclination_deg,
                    Target::M87 => 17.0,
                }),
            },
            frequency_ghz: self.frequency,
            hours: self.hours,
            stations: self.stations,
            sigma: self.sigma,
            seed: self.seed,
        };
        check_paths(
            None,
            &[
                Some(&self.output),
                self.csv.as_deref(),
                self.image.as_deref(),
                self.eht.as_deref(),
            ],
        )?;
        let (image, observation) = array::observe(&settings)?;
        if let Some(path) = self.csv {
            export(path, |out| {
                out.write_all(array::csv(&observation).as_bytes())?;
                Ok(())
            })?;
        }
        if let Some(path) = self.image {
            map(path, &image, "Source", "Jy/pixel")?;
        }
        if let Some(path) = self.eht {
            let mut source = settings.source;
            if self.target != Target::M87 {
                source.mass_solar = Target::M87.mass_scale();
            }
            eprintln!(
                "M87* comparison ({} solar masses): EHT-HOPS, April 11 2017, 229.0707 GHz. Amplitudes relative to short baselines; not used in inference. Data: https://github.com/eventhorizontelescope/2019-D01-01 (PDDL)",
                source.mass_solar
            );
            export(path, |out| {
                writeln!(
                    out,
                    "baseline_glambda,measured_relative_amplitude,model_relative_amplitude,count"
                )?;
                for bin in eht::comparison(source) {
                    writeln!(
                        out,
                        "{},{},{},{}",
                        bin.baseline, bin.measured, bin.model, bin.count
                    )?;
                }
                Ok(())
            })?;
        }
        json(self.output, &observation)
    }
}

#[derive(Args)]
pub(super) struct Reconstruct {
    /// Visibility JSON from observe (maximum 1 MiB); - reads stdin.
    #[arg(short, long, default_value = "-")]
    input: PathBuf,
    /// Restored CLEAN image in Jy/beam (PNG); - writes to stdout.
    #[arg(short, long, default_value = "-")]
    output: PathBuf,
    /// Maximum Högbom CLEAN iterations; 0 keeps the dirty image.
    #[arg(long, default_value_t = 80, value_parser = clap::value_parser!(u32).range(0..=500))]
    iterations: u32,
    /// Naturally weighted dirty image PNG (Jy/beam).
    #[arg(long)]
    dirty: Option<PathBuf>,
    /// Unit-peak dirty beam PNG.
    #[arg(long)]
    beam: Option<PathBuf>,
    /// Signed CLEAN residual PNG (Jy/beam).
    #[arg(long)]
    residual: Option<PathBuf>,
}

impl Reconstruct {
    pub(super) fn run(self) -> Result<()> {
        check_paths(
            Some(&self.input),
            &[
                Some(&self.output),
                self.dirty.as_deref(),
                self.beam.as_deref(),
                self.residual.as_deref(),
            ],
        )?;
        let observation = load(&self.input)?;
        let image = imaging::reconstruct(&observation, self.iterations as usize)?;
        if let Some(path) = self.dirty {
            map(path, &image.dirty, "Dirty image", "Jy/beam")?;
        }
        if let Some(path) = self.beam {
            map(path, &image.beam, "Dirty beam", "unit peak")?;
        }
        if let Some(path) = self.residual {
            map(path, &image.residual, "CLEAN residual", "Jy/beam")?;
        }
        map(self.output, &image.restored, "Restored image", "Jy/beam")?;
        eprintln!(
            "CLEAN: {} iterations, restoring beam FWHM {:.3} microarcseconds",
            image.iterations, image.resolution_uas
        );
        Ok(())
    }
}

#[derive(Args)]
pub(super) struct Infer {
    /// Visibility JSON from observe (maximum 1 MiB); - reads stdin.
    #[arg(short, long, default_value = "-")]
    input: PathBuf,
    /// Posterior JSON including samples, predictions and residuals; - writes to stdout.
    #[arg(short, long, default_value = "-")]
    output: PathBuf,
    /// Retained draws per chain after warmup, 128–8192.
    #[arg(long, default_value_t = 384, value_parser = clap::value_parser!(u32).range(128..=8192))]
    draws: u32,
    /// Sampler seed, independent of the synthetic observation.
    #[arg(long, default_value_t = 42)]
    seed: u32,
    /// Export the retained posterior samples as CSV.
    #[arg(long)]
    csv: Option<PathBuf>,
    /// Signed observed-minus-model dirty image PNG (Jy/beam).
    #[arg(long)]
    image: Option<PathBuf>,
}

impl Infer {
    pub(super) fn run(self) -> Result<()> {
        check_paths(
            Some(&self.input),
            &[
                Some(&self.output),
                self.csv.as_deref(),
                self.image.as_deref(),
            ],
        )?;
        let observation = load(&self.input)?;
        let atlas = Atlas::new(include_bytes!("../../radio/data/kerr.bin"))?;
        let draws = self.draws as usize;
        let fit = oracle::fit(&observation, &atlas, self.seed, draws)?;
        if !fit.converged {
            eprintln!("Warning: convergence or identification checks failed; do not rely on the intervals.");
        }
        if let Some(path) = self.csv {
            export(path, |out| {
                writeln!(out, "chain,draw,mass_solar,spin,inclination_deg")?;
                for (i, source) in fit.samples.iter().enumerate() {
                    writeln!(
                        out,
                        "{},{},{},{},{}",
                        i / draws + 1,
                        i % draws + 1,
                        source.mass_solar,
                        source.spin,
                        source.inclination_deg
                    )?;
                }
                Ok(())
            })?;
        }
        if let Some(path) = self.image {
            let residual = imaging::residual_map(&observation, &fit.residuals);
            map(path, &residual, "Observed minus model", "Jy/beam")?;
        }
        json(self.output, &fit)
    }
}

fn load(path: &Path) -> Result<Observation> {
    fn decode(input: impl Read) -> Result<Observation> {
        // Limit the stream itself: stdin and pipes have no useful metadata length.
        let mut bounded = input.take(1024 * 1024 + 1);
        let parsed = serde_json::from_reader::<_, Observation>(&mut bounded);
        if bounded.limit() == 0 {
            return Err("Visibility JSON exceeds 1 MiB".into());
        }
        let observation = parsed?;
        observation.validate()?;
        Ok(observation)
    }

    if path == Path::new("-") {
        decode(io::stdin().lock())
    } else {
        let file = File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
        decode(BufReader::new(file))
    }
}

// Resolve aliases before the first write, including hard links on Unix and
// paths to the same not-yet-created file through different parent directories.
#[derive(PartialEq)]
enum Destination {
    Stdout,
    Path(PathBuf),
    #[cfg(unix)]
    Inode(u64, u64),
}

fn destination(path: &Path) -> io::Result<Destination> {
    if path == Path::new("-") {
        return Ok(Destination::Stdout);
    }
    let metadata = match path.metadata() {
        Ok(metadata) => metadata,
        Err(e) if e.kind() == io::ErrorKind::NotFound && !path.is_symlink() => {
            let name = path.file_name().ok_or(io::ErrorKind::InvalidInput)?;
            let parent = path
                .parent()
                .filter(|p| !p.as_os_str().is_empty())
                .unwrap_or_else(|| Path::new("."));
            return Ok(Destination::Path(parent.canonicalize()?.join(name)));
        }
        Err(e) => return Err(e),
    };
    if metadata.is_dir() {
        return Err(io::ErrorKind::IsADirectory.into());
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        Ok(Destination::Inode(metadata.dev(), metadata.ino()))
    }
    #[cfg(not(unix))]
    {
        Ok(Destination::Path(path.canonicalize()?))
    }
}

fn check_paths(input: Option<&Path>, outputs: &[Option<&Path>]) -> Result<()> {
    let mut seen = Vec::with_capacity(outputs.len() + 1);
    let input_file = input.filter(|p| *p != Path::new("-"));
    for path in input_file
        .into_iter()
        .chain(outputs.iter().copied().flatten())
    {
        let id = destination(path).map_err(|e| format!("{}: {e}", path.display()))?;
        if seen.contains(&id) {
            return Err(format!(
                "{}: use distinct files for input and each output, and only one stdout output",
                path.display()
            )
            .into());
        }
        seen.push(id);
    }
    Ok(())
}

fn export(path: PathBuf, write: impl FnOnce(&mut dyn Write) -> Result<()>) -> Result<()> {
    super::csv((path != Path::new("-")).then_some(path), write)
}

fn json(path: PathBuf, value: &impl serde::Serialize) -> Result<()> {
    export(path, |out| {
        serde_json::to_writer(&mut *out, value)?;
        writeln!(out)?;
        Ok(())
    })
}

fn map(path: PathBuf, image: &Image, name: &str, units: &str) -> Result<()> {
    export(path, |out| {
        let peak = image.pixels.iter().fold(0.0_f64, |p, x| p.max(x.abs()));
        let mut rgb = [0_u8; N * N * 3];
        if peak > 0.0 {
            for (pixel, &x) in rgb.as_chunks_mut::<3>().0.iter_mut().zip(&image.pixels) {
                let intensity = (x.abs() / peak).sqrt();
                let color = if x < 0.0 {
                    [87., 179., 255.]
                } else {
                    [255., 188., 99.]
                };
                pixel.copy_from_slice(&color.map(|c| (c * intensity).round() as u8));
            }
        }
        let mut encoder = png::Encoder::new(out, N as u32, N as u32);
        encoder.set_color(png::ColorType::Rgb);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.set_source_srgb(png::SrgbRenderingIntent::Perceptual);
        encoder.add_text_chunk("Title".into(), name.into())?;
        encoder.add_text_chunk("Description".into(), format!(
            "North up, east right; field {} microarcseconds; peak absolute value {peak} {units}; square-root display, positive amber, negative blue.",
            image.field_uas
        ))?;
        let mut writer = encoder.write_header()?;
        writer.write_image_data(&rgb)?;
        writer.finish()?;
        Ok(())
    })
}
