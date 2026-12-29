//! Shared interferometry and inference contracts. An observation deliberately
//! contains no source parameters: the inverse problem starts at the telescope.
use serde::{Deserialize, Serialize};

pub mod array;
pub mod eht;
pub mod imaging;
pub mod model;
pub mod oracle;

pub const N: usize = 64;
pub const FIELD_RG: f64 = 36.0;
pub const RAD_TO_UAS: f64 = 206_264_806_247.096_36;
pub const SCHEMA: &str = "horizon.visibility.v1";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Target {
    #[default]
    Sgra,
    M87,
}

impl Target {
    pub fn distance_pc(self) -> f64 {
        match self {
            Self::Sgra => 8_200.,
            Self::M87 => 16_800_000.,
        }
    }
    pub fn mass_scale(self) -> f64 {
        match self {
            Self::Sgra => 4.0e6,
            Self::M87 => 6.5e9,
        }
    }
    pub fn declination_deg(self) -> f64 {
        match self {
            Self::Sgra => -29.0078,
            Self::M87 => 12.3911,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Sgra => "Sgr A*",
            Self::M87 => "M87*",
        }
    }
    pub fn field_uas(self) -> f64 {
        FIELD_RG * rg_rad(self.mass_scale(), self.distance_pc()) * RAD_TO_UAS
    }
}

/// Angular size of one gravitational radius, in radians (small-angle limit).
pub fn rg_rad(mass_solar: f64, distance_pc: f64) -> f64 {
    horizon_physics::tg(mass_solar) * 299_792_458. / (distance_pc * 3.085_677_581_491_367e16)
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    pub mass_solar: f64,
    pub spin: f64,
    pub inclination_deg: f64,
}

impl Source {
    pub fn validate(self, target: Target) -> Result<(), String> {
        if !(0.7..=1.3).contains(&(self.mass_solar / target.mass_scale())) {
            return Err("Mass must be 70–130% of the nominal target mass".into());
        }
        if !(-0.9..=0.9).contains(&self.spin) || !(15.0..=85.0).contains(&self.inclination_deg) {
            return Err("Spin must be −0.9 to 0.9 and inclination 15° to 85°".into());
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    pub target: Target,
    pub source: Source,
    pub frequency_ghz: f64,
    pub hours: f64,
    pub stations: u16,
    pub sigma: f64,
    pub seed: u32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            target: Target::Sgra,
            source: Source {
                mass_solar: 4.0e6,
                spin: 0.45,
                inclination_deg: 57.0,
            },
            frequency_ghz: 230.,
            hours: 8.,
            stations: 255,
            sigma: 0.025,
            seed: 42,
        }
    }
}

impl Settings {
    pub fn validate(&self) -> Result<(), String> {
        self.source.validate(self.target)?;
        if !(86.0..=345.0).contains(&self.frequency_ghz) || !(1.0..=12.0).contains(&self.hours) {
            return Err("Choose 86–345 GHz and 1–12 hours".into());
        }
        if self.stations > 255 || self.stations.count_ones() < 2 {
            return Err("Select at least two observatories".into());
        }
        if !(0.001..=0.20).contains(&self.sigma) {
            return Err("RMS noise must be 0.001–0.20 Jy per quadrature".into());
        }
        Ok(())
    }
}

/// Row-major linear brightness, upper left first, east right and north up.
/// Coordinates are angular offsets at pixel centers; units are Jy/pixel for
/// source maps. Dirty and restored maps use Jy/beam; the beam has unit peak.
#[derive(Clone, Debug, Serialize)]
pub struct Image {
    pub field_uas: f64,
    pub pixels: Vec<f64>,
}

/// u,v in Gλ; real, imaginary and independent per-component uncertainty in Jy.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Visibility {
    pub a: u8,
    pub b: u8,
    pub hour: f64,
    pub u: f64,
    pub v: f64,
    pub re: f64,
    pub im: f64,
    pub sigma: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Observation {
    pub schema: String,
    pub target: Target,
    pub frequency_ghz: f64,
    pub samples: Vec<Visibility>,
}

impl Observation {
    pub fn validate(&self) -> Result<(), String> {
        if self.schema != SCHEMA || !(86.0..=345.0).contains(&self.frequency_ghz) {
            return Err("Unsupported visibility schema or observing frequency".into());
        }
        if self.samples.is_empty() || self.samples.len() > 2048 {
            return Err("An observation must contain 1–2048 independent visibilities".into());
        }
        for (i, row) in self.samples.iter().enumerate() {
            if row.a >= 8
                || row.b >= 8
                || row.a == row.b
                || !(-12.0..=12.0).contains(&row.hour)
                || !(0.0..=15.0).contains(&row.u.hypot(row.v))
                || !(1e-6..=10.0).contains(&row.sigma)
                || !(-100.0..=100.0).contains(&row.re)
                || !(-100.0..=100.0).contains(&row.im)
            {
                return Err(format!(
                    "Invalid baseline, time, spatial frequency, flux or uncertainty at row {}",
                    i + 1
                ));
            }
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct Reconstruction {
    pub dirty: Image,
    pub beam: Image,
    pub restored: Image,
    pub residual: Image,
    pub iterations: usize,
    pub resolution_uas: f64,
}

#[derive(Clone, Copy, Debug, Serialize)]
pub struct Interval {
    pub low: f64,
    pub median: f64,
    pub high: f64,
}

#[derive(Clone, Debug, Serialize)]
pub struct Posterior {
    pub best: Source,
    pub mass_solar: Interval,
    pub spin: Interval,
    pub inclination_deg: Interval,
    pub acceptance: f64,
    pub reduced_chi2: f64,
    pub r_hat: [f64; 3],
    pub samples: Vec<Source>,
    pub predicted: Vec<[f64; 2]>,
    pub residuals: Vec<[f64; 2]>,
    pub converged: bool,
}
