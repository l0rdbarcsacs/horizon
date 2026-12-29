#![cfg_attr(target_arch = "spirv", no_std)]

pub mod catalog;
pub mod light;
pub mod lumen;
mod plasma;
pub mod transfer;

pub use spirv_std::glam::{Vec2, Vec3, Vec4};

/// Shared host/shader uniform block. Each field occupies one 16-byte slot.
#[repr(C)]
#[derive(Clone, Copy)]
#[cfg_attr(
    not(target_arch = "spirv"),
    derive(Debug, bytemuck::Pod, bytemuck::Zeroable)
)]
pub struct Params {
    /// Map width and height in pixels, tan(vertical FOV / 2), coordinate time in GM/c³.
    pub view: Vec4,
    /// Spin, observer radius in GM/c², polar angle and azimuth in radians.
    pub hole: Vec4,
    /// Yaw and pitch in radians, azimuthal and outward velocities relative to the ZAMO.
    pub look: Vec4,
    /// ISCO, outer radius, exposure multiplier, disk mode (off, opaque, thin, volume).
    pub disk: Vec4,
    /// Scientific color flag, quality (fast, normal, high), pixel jitter in x and y.
    pub fx: Vec4,
    /// Image basis (cos roll, sin roll), extinction multiplier and pressure scale height H/r.
    pub lens: Vec4,
    /// Radial envelope at r/rg = 2, 4, 8, 16, 32 and 64.
    pub plasma: [Vec4; 6],
}

#[cfg(not(target_arch = "spirv"))]
impl Params {
    pub fn set_time(&mut self, time: f32) {
        self.view.w = time;
        if self.disk.w > 2.5 {
            self.plasma = plasma::envelope(time);
        }
    }
}

#[cfg(not(target_arch = "spirv"))]
#[allow(clippy::too_many_arguments)]
pub fn params(
    cam: &horizon_physics::Camera,
    w: u32,
    h: u32,
    time: f64,
    exposure: f32,
    disk: u32,
    scientific: bool,
    quality: u32,
) -> Params {
    // The scientific flux law is a surface measurement, not a volume emissivity.
    let disk = if scientific && disk == 3 { 1 } else { disk };
    let (sr, cr) = cam.roll.sin_cos();
    let mut p = Params {
        view: Vec4::new(
            w as f32,
            h as f32,
            (cam.fov * 0.5).tan() as f32,
            time as f32,
        ),
        hole: Vec4::new(
            cam.spin as f32,
            cam.radius as f32,
            cam.inclination as f32,
            cam.azimuth as f32,
        ),
        look: Vec4::new(
            cam.yaw as f32,
            cam.pitch as f32,
            cam.velocity as f32,
            cam.radial as f32,
        ),
        disk: Vec4::new(
            horizon_physics::isco(cam.spin) as f32,
            90.0,
            exposure,
            disk as f32,
        ),
        fx: Vec4::new(if scientific { 1.0 } else { 0.0 }, quality as f32, 0.0, 0.0),
        lens: Vec4::new(cr as f32, sr as f32, 1.0, 0.065),
        plasma: [Vec4::ONE; 6],
    };
    p.set_time(time as f32);
    p
}

/// Display sRGB for an aspect-corrected image-plane position, with +v pointing up.
#[cfg(not(target_arch = "spirv"))]
#[inline]
pub fn sample(p: &Params, uv: Vec2) -> Vec3 {
    let (hit, back) = transfer::transfer(p, uv);
    light::tonemap(p, light::radiance(p, uv, hit, back))
}

#[cfg(all(test, not(target_arch = "spirv")))]
mod tests {
    use super::{light, params, sample, transfer::transfer, Vec2, Vec4};
    use horizon_physics::{direction, Camera};

    // Outside the photon sphere the static-frame loss cone follows from b_c² = 27.
    // Boost the photon (1, -sight) from the observer to the static tetrad in f64.
    fn assert_schwarzschild_fate(cam: &Camera, uv: Vec2) {
        let [nr, _, nphi] = direction(cam, f64::from(uv.x), f64::from(uv.y));
        let gamma = (1.0 - cam.radial.powi(2) - cam.velocity.powi(2))
            .sqrt()
            .recip();
        let dot = cam.radial * nr + cam.velocity * nphi;
        let radial =
            (nr - gamma * cam.radial * (1.0 - gamma * dot / (gamma + 1.0))) / (gamma * (1.0 - dot));
        let r = cam.radius;
        let captured = radial < -(1.0 - 27.0 * (1.0 - 2.0 / r) / (r * r)).sqrt();

        let p = params(cam, 1600, 900, 0.0, 1.0, 0, false, 2);
        let (_, back) = transfer(&p, uv);
        if captured {
            assert_eq!(back, Vec4::new(0.0, 0.0, 0.0, -1.0), "{cam:?} at {uv:?}");
        } else {
            assert_eq!(back.w, 0.0, "{cam:?} at {uv:?}");
            assert!(
                (back.truncate().length_squared() - 1.0).abs() < 1.0e-3,
                "{back:?}"
            );
        }
    }

    #[test]
    fn external_shadow_changes_from_capture_to_escape_across_critical_impact() {
        for radius in [6.0, 24.0, 120.0] {
            let cam = Camera {
                radius,
                fov: 1.8,
                ..Camera::default()
            };
            let sin_sq = 27.0 * (1.0 - 2.0 / radius) / (radius * radius);
            let edge = (sin_sq / (1.0 - sin_sq)).sqrt() / (cam.fov * 0.5).tan();
            assert_schwarzschild_fate(&cam, Vec2::ZERO);
            for scale in [0.95, 1.05] {
                let offset = (scale * edge) as f32;
                assert_schwarzschild_fate(&cam, Vec2::new(offset, 0.0));
                assert_schwarzschild_fate(&cam, Vec2::new(-0.8, 0.6) * offset);
            }
        }
    }

    #[test]
    fn pointing_and_aberration_move_the_loss_cone() {
        for (yaw, pitch, velocity, radial, u, v) in [
            (0.45, -0.30, 0.0, 0.0, -1.0, 0.61),
            (0.45, -0.30, 0.0, 0.0, 0.0, 0.0),
            (0.46, 0.0, 0.45, 0.0, 0.0, 0.0),
            (-0.46, 0.0, 0.45, 0.0, 0.0, 0.0),
            (0.0, 0.0, 0.0, -0.6, 0.5, 0.0),
            (0.0, 0.0, 0.0, 0.6, 0.5, 0.0),
        ] {
            let cam = Camera {
                yaw,
                pitch,
                velocity,
                radial,
                ..Camera::default()
            };
            assert_schwarzschild_fate(&cam, Vec2::new(u, v));
        }
    }

    #[test]
    fn disk_sky_and_shadow_have_finite_radiance_and_bounded_display_color() {
        for (spin, disk, scientific) in [(0.0, 1, false), (0.98, 2, true), (-0.9, 0, false)] {
            let cam = Camera {
                spin,
                ..Camera::default()
            };
            let p = params(&cam, 1600, 900, 93.5, 1.5, disk, scientific, 1);
            let foreground = Vec2::new(0.85, -0.4);
            for uv in [Vec2::ZERO, foreground, Vec2::new(-1.55, 0.87)] {
                let (hit, back) = transfer(&p, uv);
                let hdr = light::radiance(&p, uv, hit, back);
                assert!(hdr.is_finite(), "{p:?} at {uv:?}: {hdr:?}");
                if disk == 1 && uv == foreground {
                    assert!(hit.x >= p.disk.x && hit.x <= p.disk.y && hit.z > 0.0);
                    assert!(hdr.max_element() > 0.0);
                }
                let color = sample(&p, uv);
                assert!(
                    color.is_finite() && color.min_element() >= 0.0 && color.max_element() <= 1.0,
                    "{p:?} at {uv:?}: {color:?}"
                );
            }
        }
    }
}
