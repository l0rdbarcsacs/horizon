//! Optical subset of the web scene manifest. UI and benchmark state are not
//! inputs to the renderer. The same snapshot drives TITAN and offline renders.
use horizon_optics::{params, Params};
use horizon_physics::{horizon, Camera};
use serde::Deserialize;
use std::{
    f64::consts::{PI, TAU},
    fs::File,
    io::{self, BufReader, Read},
    path::Path,
};

#[derive(Clone, Copy, Debug, Deserialize)]
pub struct Shot {
    pub cam: Camera,
    pub time: f64,
    pub disk: u32,
    pub scientific: bool,
    pub quality: u32,
    pub opacity: f32,
    pub thickness: f32,
    pub exposure: f32,
}

impl Shot {
    pub fn load(path: &Path) -> io::Result<Self> {
        #[derive(Deserialize)]
        struct Manifest {
            schema: String,
            #[serde(flatten)]
            shot: Shot,
        }
        let input = File::open(path)?;
        const LIMIT: u64 = 16 * 1024 * 1024;
        if input.metadata()?.len() > LIMIT {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Scene exceeds 16 MiB",
            ));
        }
        let manifest: Manifest = serde_json::from_reader(BufReader::new(input.take(LIMIT)))?;
        let s = manifest.shot;
        let c = s.cam;
        if manifest.schema != "horizon.scene.v1"
            || !c.is_valid()
            || c.spin.abs() > 0.998
            || c.radius < horizon(c.spin) + 0.05 - 1e-12
            || c.radius > 4096.
            || !(1_f64.to_radians()..=170_f64.to_radians()).contains(&c.fov)
            || !(1_f64.to_radians()..=179_f64.to_radians()).contains(&c.inclination)
            || c.pitch.abs() > 89_f64.to_radians()
            || c.yaw.abs() > TAU
            || c.roll.abs() > TAU
            || c.azimuth.abs() > TAU
            || 1. - (c.radial as f32).powi(2) - (c.velocity as f32).powi(2) <= 0.
            || !(0.0..=4.).contains(&s.opacity)
            || !(0.01..=0.18).contains(&s.thickness)
            || !(0.05..=8.).contains(&s.exposure)
            || s.disk > 3
            || s.quality > 2
            || !(s.time as f32).is_finite()
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Invalid HORIZON camera, materials or scene version",
            ));
        }
        Ok(s)
    }

    pub fn optics(self, width: u32, height: u32) -> Params {
        let mut p = params(
            &self.cam,
            width,
            height,
            self.time,
            self.exposure,
            self.disk,
            self.scientific,
            self.quality,
        );
        p.lens.z = self.opacity;
        p.lens.w = self.thickness;
        p
    }

    /// Equal-duration keyframes. Interpolate the height *above* the horizon
    /// so a change of spin cannot move the camera into the hole. Controls
    /// describe an optical camera path, not a geodesic of a massive particle.
    pub fn interpolate(self, next: Self, phase: f64) -> Self {
        if phase <= 0. {
            return self;
        }
        if phase >= 1. {
            return next;
        }
        let t = phase * phase * (3. - 2. * phase);
        let mix = |a: f64, b: f64| (1. - t) * a + t * b;
        let arc = |a: f64, b: f64| a + t * ((b - a + PI).rem_euclid(TAU) - PI);
        let (a, b) = (self.cam, next.cam);
        let spin = mix(a.spin, b.spin);
        let cam = Camera {
            spin,
            radius: horizon(spin) + mix(a.radius - horizon(a.spin), b.radius - horizon(b.spin)),
            inclination: mix(a.inclination, b.inclination),
            azimuth: arc(a.azimuth, b.azimuth),
            fov: 2. * mix((a.fov * 0.5).tan(), (b.fov * 0.5).tan()).atan(),
            yaw: arc(a.yaw, b.yaw),
            pitch: mix(a.pitch, b.pitch),
            roll: arc(a.roll, b.roll),
            velocity: mix(a.velocity, b.velocity),
            radial: mix(a.radial, b.radial),
        };
        let blend = |a: f32, b: f32| mix(a as f64, b as f64) as f32;
        Self {
            cam,
            time: self.time + (next.time - self.time) * phase,
            opacity: blend(self.opacity, next.opacity),
            thickness: blend(self.thickness, next.thickness),
            exposure: blend(self.exposure, next.exposure),
            ..self
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn path_takes_the_short_arc_and_remains_exterior_across_zero_spin() {
        let cam = Camera {
            spin: -0.95,
            radius: 1.5,
            azimuth: 179_f64.to_radians(),
            ..Camera::default()
        };
        let first = Shot {
            cam,
            time: 10.,
            disk: 3,
            scientific: false,
            opacity: 1.,
            exposure: 1.,
            thickness: 0.05,
            quality: 1,
        };
        let last = Shot {
            cam: Camera {
                spin: 0.95,
                azimuth: -cam.azimuth,
                ..cam
            },
            time: 40.,
            ..first
        };
        let mid = first.interpolate(last, 0.5);
        assert!(mid.cam.is_valid() && mid.cam.radius > 2.05);
        assert!((mid.cam.azimuth - PI).abs() < 1e-10);
        assert_eq!(mid.time, 25.);
    }
}
