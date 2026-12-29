//! Native diagnostics, interferometry and reference exports for HORIZON.
mod radio;
mod render;

use std::{
    error::Error,
    f64::consts::{FRAC_PI_2, PI, SQRT_2},
    fs::File,
    io::{self, BufWriter, Write},
    path::PathBuf,
};

use clap::{Args, Parser, Subcommand, ValueEnum};
use horizon_physics::{flash, horizon, ray::trace, shadow_angle, tg, Camera};
use serde_json::json;

type Result<T, E = Box<dyn Error>> = std::result::Result<T, E>;

#[derive(Parser)]
#[command(
    name = "horizon-cli",
    version,
    about = "HORIZON • geodesics, offline rendering and radio interferometry",
    after_help = "Input angles are degrees; output angles are radians. Distances: GM/c². Times: GM/c³ unless marked seconds. Set RAYON_NUM_THREADS to bound CPU parallelism."
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Compare the HZ-001 two-image delay with independent multiprecision quadrature (JSON).
    Flash {
        /// Black-hole mass in solar masses, used only to convert the proper delay to seconds.
        #[arg(long, default_value_t = 4e6, value_parser = finite)]
        mass: f64,
    },
    /// Trace a backward f64 ray. CSV path on stdout, constants and disk crossings on stderr.
    Ray {
        #[command(flatten)]
        camera: View,
        /// Horizontal image coordinate (2x/width - 1) * aspect; positive right.
        #[arg(long, default_value_t = 0.0, allow_negative_numbers = true, value_parser = finite)]
        u: f64,
        /// Vertical image coordinate 1 - 2y/height; positive up.
        #[arg(long, default_value_t = 0.0, allow_negative_numbers = true, value_parser = finite)]
        v: f64,
        /// Write the trajectory here instead of stdout.
        #[arg(short, long)]
        output: Option<PathBuf>,
    },
    /// Render tiled sRGB PNG or scene-linear float RGB OpenEXR, up to 16384 per side.
    Render(render::Render),
    /// Sample a ray-traced source with a virtual Earth-rotation array.
    Observe(radio::Observe),
    /// Reconstruct a radio image from a visibility observation.
    Reconstruct(radio::Reconstruct),
    /// Fit mass, spin and inclination using only measured complex visibilities.
    Infer(radio::Infer),
    /// Time a camera sequence and compare each interactive quality with f64 (JSON lines).
    Benchmark(render::Benchmark),
    /// Export validated Schwarzschild transfer or static-observer shadow data (CSV).
    Tables {
        #[arg(long, value_enum, default_value = "transfer")]
        kind: Table,
        /// Number of logarithmically spaced samples, including both endpoints.
        #[arg(long, default_value_t = 256, value_parser = clap::value_parser!(u32).range(2..=65536))]
        samples: u32,
        /// Write the table here instead of stdout.
        #[arg(short, long)]
        output: Option<PathBuf>,
    },
}

#[derive(Args)]
struct View {
    /// Dimensionless Kerr spin, -0.998 to +0.998.
    #[arg(long, default_value_t = 0.0, allow_negative_numbers = true, value_parser = finite)]
    spin: f64,
    /// Boyer-Lindquist observer radius outside the outer horizon, in GM/c².
    #[arg(long, default_value_t = Camera::default().radius, value_parser = finite)]
    radius: f64,
    /// Polar angle from +Z in degrees, excluding the coordinate poles.
    #[arg(long, default_value_t = Camera::default().inclination.to_degrees(), value_parser = finite)]
    inclination: f64,
    /// Observer azimuth in degrees.
    #[arg(long, default_value_t = 0.0, allow_negative_numbers = true, value_parser = finite)]
    azimuth: f64,
    /// Vertical field of view in degrees, 0.0001 to 179.9999.
    #[arg(long, default_value_t = Camera::default().fov.to_degrees(), value_parser = finite)]
    fov: f64,
    /// Degrees to the right of the inward sightline.
    #[arg(long, default_value_t = 0.0, allow_negative_numbers = true, value_parser = finite)]
    yaw: f64,
    /// Degrees above the inward sightline, applied before yaw.
    #[arg(long, default_value_t = 0.0, allow_negative_numbers = true, value_parser = finite)]
    pitch: f64,
    /// Degrees of image-plane rotation before pitch and yaw.
    #[arg(long, default_value_t = 0.0, allow_negative_numbers = true, value_parser = finite)]
    roll: f64,
    /// Azimuthal velocity in the ZAMO frame (units of c).
    #[arg(long, default_value_t = 0.0, allow_negative_numbers = true, value_parser = finite)]
    velocity: f64,
    /// Outward radial velocity in the ZAMO frame (units of c); negative for infall.
    #[arg(long, default_value_t = 0.0, allow_negative_numbers = true, value_parser = finite)]
    radial: f64,
}

fn finite(s: &str) -> Result<f64, &'static str> {
    let x = s.parse::<f64>().map_err(|_| "expected a number")?;
    x.is_finite().then_some(x).ok_or("expected a finite number")
}

impl View {
    fn camera(&self) -> Result<Camera> {
        if self.spin.abs() > 0.998 {
            return Err("--spin must be in [-0.998, 0.998]".into());
        }
        if self.radius <= horizon(self.spin) || !(self.radius as f32).is_finite() {
            return Err("--radius must be finite and outside the outer horizon".into());
        }
        if !(0.0001..=179.9999).contains(&self.inclination) {
            return Err("--inclination must be in [0.0001, 179.9999] degrees".into());
        }
        if !(0.0001..=179.9999).contains(&self.fov) {
            return Err("--fov must be in [0.0001, 179.9999] degrees".into());
        }
        if self.radial.hypot(self.velocity) >= 1.0 {
            return Err("the combined radial and azimuthal speed must be below c".into());
        }
        Ok(Camera {
            spin: self.spin,
            radius: self.radius,
            inclination: self.inclination.to_radians(),
            azimuth: (self.azimuth % 360.0).to_radians(),
            fov: self.fov.to_radians(),
            yaw: (self.yaw % 360.0).to_radians(),
            pitch: (self.pitch % 360.0).to_radians(),
            roll: (self.roll % 360.0).to_radians(),
            velocity: self.velocity,
            radial: self.radial,
        })
    }
}

fn one_flash(mass: f64) -> Result<()> {
    if mass <= 0.0 {
        return Err("--mass must be positive".into());
    }
    let solution = flash::solve();
    let reference = horizon_reference::delay();
    let error = (solution.delay - reference).abs();
    let in_bounds = (PI * SQRT_2 / 3.0) < solution.delay && solution.delay < 2.0 * PI / 3.0;
    let valid = in_bounds && error <= 1e-6 && (solution.g - 5_f64.sqrt() / 2.0).abs() <= 1e-9;
    writeln!(
        io::stdout().lock(),
        "{}",
        json!({
            "experiment": "HZ-001", "mass_solar": mass, "solution": solution,
            "reference_delay_tg": reference, "absolute_error_tg": error,
            "observer_delay_seconds": solution.delay * tg(mass),
            "shadow_angle_rad": shadow_angle(6.0), "validated": valid
        })
    )?;
    if !valid {
        return Err(
            "HZ-001 violates the analytical bounds, redshift or 1e-6 tg delay tolerance".into(),
        );
    }
    Ok(())
}

fn csv(path: Option<PathBuf>, write: impl FnOnce(&mut dyn Write) -> Result<()>) -> Result<()> {
    if let Some(file) = path {
        let mut out = BufWriter::new(File::create(file)?);
        write(&mut out)?;
        out.flush()?;
    } else {
        let mut out = BufWriter::new(io::stdout().lock());
        write(&mut out)?;
        out.flush()?;
    }
    Ok(())
}

fn ray(out: &mut dyn Write, cam: &Camera, u: f64, v: f64) -> Result<()> {
    let path = trace(cam, u, v);
    writeln!(out, "affine,t_tg,r_rg,theta_rad,phi_rad,p_r,p_theta")?;
    for s in &path.points {
        writeln!(
            out,
            "{},{},{},{},{},{},{}",
            s.affine, s.t, s.r, s.theta, s.phi, s.pr, s.ptheta
        )?;
    }
    writeln!(
        io::stderr().lock(),
        "{}",
        json!({
            "camera": cam, "u": u, "v": v, "fate": path.fate,
            "energy": path.energy, "lz": path.lz, "carter": path.carter,
            "residual": path.residual, "error": path.error, "steps": path.steps,
            "turns": path.turns, "hits": path.hits
        })
    )?;
    Ok(())
}

#[derive(Clone, Copy, ValueEnum)]
enum Table {
    /// Inward turning rays between r=6 and r=12, down to periapsis 3.0001.
    Transfer,
    /// Shadow half-angle for static observers from r=2.001 to r=1024.
    Shadow,
}

// With x² = 1 - rp/r the simple radial root cancels analytically. Integrating
// both legs on [0,1] also keeps the zero-length tangent leg well-defined.
fn turning_path(rp: f64, b: f64) -> Result<(f64, f64)> {
    let legs = [(1.0 - rp / 6.0).sqrt(), (1.0 - rp / 12.0).sqrt()];
    let integrand = |u: f64| {
        let mut phi = 0.0;
        let mut time = 0.0;
        for scale in legs {
            let x2 = (u * scale).powi(2);
            let r = rp / (1.0 - x2);
            let q = 2.0 * (rp - 3.0) + x2 * (6.0 - rp - 2.0 * x2);
            let dphi = 2.0 * scale * (rp / q).sqrt();
            phi += dphi;
            time += dphi * r * r / (b * (1.0 - 2.0 / r));
        }
        (phi, time)
    };
    // Nested trapezoids plus Richardson extrapolation (composite Simpson).
    let (p0, t0) = integrand(0.0);
    let (p1, t1) = integrand(1.0);
    let mut trap = ((p0 + p1) / 2.0, (t0 + t1) / 2.0);
    let mut previous = trap;
    for level in 1..=17 {
        let n = 1_u32 << level;
        let h = 1.0 / f64::from(n);
        let mut refined = (trap.0 / 2.0, trap.1 / 2.0);
        for i in (1..n).step_by(2) {
            let (phi, time) = integrand(h * f64::from(i));
            refined.0 += h * phi;
            refined.1 += h * time;
        }
        let path = (
            (4.0 * refined.0 - trap.0) / 3.0,
            (4.0 * refined.1 - trap.1) / 3.0,
        );
        if level >= 5
            && (previous.0 - path.0).abs() <= 1e-11 * path.0
            && (previous.1 - path.1).abs() <= 1e-11 * path.1
        {
            return Ok(path);
        }
        previous = path;
        trap = refined;
    }
    Err(format!("transfer quadrature failed to converge at periapsis {rp}").into())
}

fn table(out: &mut dyn Write, kind: Table, samples: u32) -> Result<()> {
    let critical = 3.0 * 3_f64.sqrt();
    match kind {
        Table::Shadow => {
            writeln!(
                out,
                "radius_rg,shadow_angle_rad,impact_rg,impact_abs_error_rg"
            )?;
            let mut last = PI;
            for i in 0..samples {
                let f = f64::from(i) / f64::from(samples - 1);
                let r = 2.0 + 0.001 * 1_022_000_f64.powf(f);
                let angle = shadow_angle(r);
                let b = r * angle.sin() / (1.0 - 2.0 / r).sqrt();
                let error = (b - critical).abs();
                if !(angle > 0.0
                    && angle < last
                    && (r - 3.0) * (FRAC_PI_2 - angle) >= 0.0
                    && error <= 1e-10)
                {
                    return Err(
                        format!("critical-impact or shadow branch check failed at r={r}").into(),
                    );
                }
                writeln!(out, "{r},{angle},{b},{error}")?;
                last = angle;
            }
        }
        Table::Transfer => {
            writeln!(
                out,
                "periapsis_rg,impact_rg,observer_angle_rad,sweep_rad,travel_tg"
            )?;
            let mut previous = None;
            for i in 0..samples {
                let f = f64::from(i) / f64::from(samples - 1);
                let rp = 3.0 + 3.0 * 30_000_f64.powf(-f);
                let b = rp / (1.0 - 2.0 / rp).sqrt();
                let angle = (b * (2_f64 / 3.0).sqrt() / 6.0).min(1.0).asin();
                let (phi, time) = turning_path(rp, b)?;
                if !(b > critical && phi.is_finite() && time.is_finite()) {
                    return Err(format!("invalid turning ray at periapsis {rp}").into());
                }
                if let Some((old_b, old_phi, old_time)) = previous {
                    // Fermat relation dT/dPhi=b: the secant must lie between
                    // the two endpoint impacts, up to quadrature uncertainty.
                    let dp = phi - old_phi;
                    let dt = time - old_time;
                    let tolerance = time * 1e-10;
                    if !(dp > 0.0
                        && b < old_b
                        && dt >= b * dp - tolerance
                        && dt <= old_b * dp + tolerance)
                    {
                        return Err(format!(
                            "time/angle consistency check failed at periapsis {rp}"
                        )
                        .into());
                    }
                }
                writeln!(out, "{rp},{b},{angle},{phi},{time}")?;
                previous = Some((b, phi, time));
            }
        }
    }
    Ok(())
}

fn main() -> Result<()> {
    match Cli::parse().command {
        Command::Flash { mass } => one_flash(mass),
        Command::Ray {
            camera,
            u,
            v,
            output,
        } => {
            let cam = camera.camera()?;
            csv(output, |out| ray(out, &cam, u, v))
        }
        Command::Render(args) => args.run(),
        Command::Observe(args) => args.run(),
        Command::Reconstruct(args) => args.run(),
        Command::Infer(args) => args.run(),
        Command::Benchmark(args) => args.run(),
        Command::Tables {
            kind,
            samples,
            output,
        } => csv(output, |out| table(out, kind, samples)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn camera(args: &[&str]) -> Result<Camera> {
        let cli = Cli::try_parse_from(
            ["horizon-cli", "ray"]
                .into_iter()
                .chain(args.iter().copied()),
        )?;
        let Command::Ray { camera, .. } = cli.command else {
            unreachable!()
        };
        camera.camera()
    }

    #[test]
    fn reject_singular_and_superluminal_cameras() {
        assert!(camera(&["--radius", "2"]).is_err());
        assert!(camera(&["--spin", "NaN"]).is_err());
        assert!(camera(&["--inclination", "180"]).is_err());
        assert!(camera(&["--fov", "0"]).is_err());
        assert!(camera(&["--velocity", "0.8", "--radial", "-0.6"]).is_err());
        let kerr = camera(&["--spin", "-0.9", "--radius", "1.6", "--yaw", "-90"]).unwrap();
        assert!((kerr.yaw + FRAC_PI_2).abs() < 1e-14);
    }

    #[test]
    fn transfer_reproduces_both_hz001_arcs() {
        let solution = flash::solve();
        for (arrival, degrees) in [(solution.a, 170_f64), (solution.b, 190_f64)] {
            let (phi, t) = turning_path(arrival.periapsis, arrival.impact.abs()).unwrap();
            assert!((phi - degrees.to_radians()).abs() < 1e-7);
            assert!((t - arrival.travel).abs() < 1e-6);
        }
    }

    #[test]
    fn shadow_table_selects_the_large_branch_inside_the_photon_sphere() {
        let mut bytes = Vec::new();
        table(&mut bytes, Table::Shadow, 2).unwrap();
        let text = String::from_utf8(bytes).unwrap();
        let mut angles = text
            .lines()
            .skip(1)
            .map(|line| line.split(',').nth(1).unwrap().parse::<f64>().unwrap());
        assert!(angles.next().unwrap() > FRAC_PI_2);
        assert!(angles.next().unwrap() < FRAC_PI_2);
    }
}
