//! Scene-linear emission; all positions and delays come from the ray map.
use crate::{Params, Vec2, Vec3, Vec4};
#[cfg(target_arch = "spirv")]
use spirv_std::num_traits::Float;

fn sat(x: f32) -> f32 {
    x.clamp(0.0, 1.0)
}

fn cubic(x: f32) -> f32 {
    x * x * (3.0 - 2.0 * x)
}

fn unit(x: f32) -> f32 {
    x - x.floor()
}

// Float lattice hash. Keep the lattice coordinates small even for long runs.
fn hash(i: f32, j: f32) -> f32 {
    let a = unit((i + 17.0) * 0.1031);
    let b = unit((j + 43.0) * 0.1030);
    let c = unit((i + 17.0) * 0.0973);
    let m = a * (b + 33.33) + b * (c + 33.33) + c * (a + 33.33);
    unit((a + b + 2.0 * m) * (c + m))
}

// The angular axis wraps at an integer cell boundary, not at a cut in phi.
fn noise(x: f32, y: f32, period: f32) -> f32 {
    let i = x.floor();
    let j = y.floor();
    let k = if j + 1.0 == period { 0.0 } else { j + 1.0 };
    let u = cubic(x - i);
    let v = cubic(y - j);
    let a = hash(i, j) * (1.0 - u) + hash(i + 1.0, j) * u;
    let b = hash(i, k) * (1.0 - u) + hash(i + 1.0, k) * u;
    a + (b - a) * v
}

fn band(x: f32, phase: f32, rings: f32, cells: f32, footprint: f32) -> f32 {
    let weight = cubic(sat(1.48 - footprint * rings));
    if weight <= 0.0 {
        return 0.0;
    }
    weight * (noise(x * rings + cells, unit(phase) * cells, cells) - 0.5)
}

// Relative units: divide by the Newtonian peak for the same ISCO and
// accretion rate, i.e. multiply the radial law by 7 (49/36)^3 r_isco^3.
// This keeps both senses of rotation visible without fitting the GR peak.
const PEAK_SCALE: f32 = 17.651_384;

// Keep the cinematic temperature profile unchanged.
fn cinematic_flux(x: f32) -> f32 {
    PEAK_SCALE * x * x * x * (1.0 - x.sqrt()).max(0.0)
}

// Page–Thorne zero-torque disk. In x = sqrt(r), D = x^3 - 3x + 2a,
// N = x^4 - 6x^2 + 8ax - 3a^2, the flux is proportional to
// integral[x0,x] N(s)/(s D(s)) ds / (x^4 D(x)), x0 = sqrt(r_isco).
struct PageThorne {
    x0: f32,
    d0: f32,
    slope: f32,
    span: f32,
}

impl PageThorne {
    // Evaluate both polynomials about the ISCO. Since N(x0) = 0 and
    // N' = 4D, all coefficients are nonnegative even at high spin.
    fn d(&self, t: f32) -> f32 {
        self.d0 + t * (self.slope + t * (3.0 * self.x0 + t))
    }

    fn sample(&self, u: f32) -> f32 {
        // t = s - x0 = span u^3 resolves the sharp inner region out to
        // r = 90. Pull 3 span^2 outside, retaining the quadratic onset.
        let u2 = u * u;
        let u3 = u2 * u;
        let t = self.span * u3;
        let n_over_t = 4.0 * self.d0 + t * (2.0 * self.slope + t * (4.0 * self.x0 + t));
        u2 * u3 * n_over_t / ((self.x0 + t) * self.d(t))
    }

    fn pair(&self, node: f32, weight: f32) -> f32 {
        weight * (self.sample(0.5 - 0.5 * node) + self.sample(0.5 + 0.5 * node))
    }

    fn integral(&self) -> f32 {
        // Sixteen-point Gauss–Legendre on [0,1], unrolled for Rust-GPU.
        let sum = self.pair(0.095_012_51, 0.189_450_6)
            + self.pair(0.281_603_5, 0.182_603_4)
            + self.pair(0.458_016_8, 0.169_156_5)
            + self.pair(0.617_876_2, 0.149_596)
            + self.pair(0.755_404_4, 0.124_629)
            + self.pair(0.865_631_2, 0.095_158_51)
            + self.pair(0.944_575, 0.062_253_52)
            + self.pair(0.989_400_9, 0.027_152_46);
        1.5 * self.span * self.span * sum
    }
}

fn scientific_flux(r: f32, isco: f32, spin: f32) -> f32 {
    if r <= isco {
        return 0.0;
    }
    let x0 = isco.sqrt();
    // N = x D - 3(x - a)^2 vanishes at x0. Rationalize both small
    // differences so adjacent f32 radii need not have distinct roots.
    let gap = (isco - 1.0) / (x0 + 1.0) + (1.0 - spin);
    let disk = PageThorne {
        x0,
        d0: 3.0 * gap * gap / x0,
        slope: 3.0 * (isco - 1.0),
        span: (r - isco) / (r.sqrt() + x0),
    };
    let scale = PEAK_SCALE * isco * isco * isco;
    scale * disk.integral() / (r * r * disk.d(disk.span))
}

// Three broad film responses approximated at discrete Planck frequencies.
// g^3 B_(nu/g)(T) = B_nu(g T); do NOT multiply this by another g^4.
fn thermal(t: f32) -> Vec3 {
    let inv = core::f32::consts::LOG2_E / t.max(0.10);
    Vec3::new(
        80.45 / ((4.40 * inv).exp2() - 1.0),
        130.0 / ((5.65 * inv).exp2() - 1.0),
        285.0 / ((7.60 * inv).exp2() - 1.0),
    )
}

fn emission(p: &Params, h: Vec4, pixel: f32) -> Vec3 {
    let r = h.x;
    if p.fx.x > 0.5 {
        // Bolometric radiance: the frequency integral supplies one more g.
        let f = scientific_flux(r, p.disk.x, p.hole.x);
        let g2 = h.z * h.z;
        return Vec3::splat(f * g2 * g2);
    }

    let f = cinematic_flux(p.disk.x / r);
    let orbit = r * r.sqrt() + p.hole.x;
    let age = (p.view.w - h.w) / orbit;
    let log_r = (r / p.disk.x).ln();
    let phase = (h.y - age) / core::f32::consts::TAU + 0.24 * log_r;

    // Project a pixel cone onto the emitting plane, including foreshortening.
    // This is an estimate (no screen derivatives in the shared CPU kernel).
    let ro = p.hole.y;
    let projected = ro * p.hole.z.sin() * (h.y - p.hole.w).cos();
    let height = ro * p.hole.z.cos();
    let d2 = (ro * ro + r * (r - 2.0 * projected)).max(0.0001);
    let dr = r - projected;
    let cone = pixel * (d2 * (1.0 + dr * dr / (height * height + 0.055 * d2))).sqrt() / r;
    let footprint = cone * (1.0 + 0.055 * age.abs() * r * r.sqrt() / orbit);

    // Differential rotation shears the eddies. The larger cells displace
    // much thinner striations rather than tinting a fixed pattern of rings.
    let flow = band(log_r, phase, 6.0, 7.0, footprint);
    let curl = band(
        log_r + flow * 0.050,
        phase + flow * 0.053,
        15.0,
        17.0,
        footprint,
    );
    let x = log_r + flow * 0.045 + curl * 0.020;
    let swirl = phase + 0.028 * curl;
    let braid = band(x, swirl, 37.0, 21.0, footprint);
    let thread = band(x + braid * 0.008, swirl, 83.0, 34.0, footprint);
    let mut structure = 0.65 * flow + 0.78 * curl + 1.12 * braid + 0.96 * thread;
    if p.fx.y > 0.5 {
        structure += 0.73 * band(x + thread * 0.004, swirl, 173.0, 59.0, footprint);
    }
    if p.fx.y > 1.5 {
        structure += 0.46 * band(x, swirl + 0.012 * braid, 351.0, 103.0, footprint);
    }

    // Dusty photosphere: bright compact strands embedded in a diffuse veil.
    // The optical band fades well before the outer edge of the physical disk.
    let radius = r / (5.5 + 1.16 * p.disk.x);
    let r2 = radius * radius;
    let r4 = r2 * r2;
    let window = (0.035 + 0.965 / (1.0 + r4 * r4)) * cubic(sat(5.0 * (1.0 - r / p.disk.y)));
    let temperature = h.z * f.sqrt().sqrt() * (1.0 + 0.12 * structure);
    let density = (3.15 * structure).exp2();
    thermal(temperature) * ((0.19 + 1.65 * density) * window)
}

// Orthographic charts overlap on the sphere. Weight out the limb of each
// chart and use the spherical metric to keep the point spread circular.
fn stars(x: f32, y: f32, z: f32, pixel: f32, richness: f32, scale: f32) -> Vec3 {
    let weight = cubic(sat((z.abs() - 0.38) * 2.6));
    if weight <= 0.0 {
        return Vec3::ZERO;
    }
    let u = x * scale + if z > 0.0 { 53.0 } else { -137.0 };
    let v = y * scale + scale * 2.0;
    let i = u.floor();
    let j = v.floor();
    if hash(i, j) > richness {
        return Vec3::ZERO;
    }
    let dx = (u - i - 0.21 - 0.58 * hash(i + 91.0, j)) / scale;
    let dy = (v - j - 0.21 - 0.58 * hash(i, j + 73.0)) / scale;
    let dz = (dx * x + dy * y) / z;
    let d2 = dx * dx + dy * dy + dz * dz;
    let large = scale < 40.0;
    let power = hash(i + 13.0, j + 131.0);
    let p2 = power * power;
    let bright = p2 * p2 * p2;
    let width = if large { 0.00074 } else { 0.00036 };
    let sigma = width * (1.0 + 0.52 * bright);
    let variance = sigma * sigma + 0.19 * pixel * pixel;
    // Keep unresolved field stars below the bright measured catalog sources.
    let peak = if large {
        0.084 + 0.45 * bright
    } else {
        0.041 + 0.33 * bright
    };
    let mut light = peak * sigma * sigma / variance * (-0.72135 * d2 / variance).exp2();
    if large {
        light += 0.010 * bright * (-0.72135 * d2 / (variance + 0.000005)).exp2();
    }
    // Suppress the tails before they meet a cell boundary on coarse displays.
    let taper = cubic(sat((0.21 - d2.sqrt() * scale) * 25.0));
    let tint = hash(i + 53.0, j - 29.0) - 0.56;
    Vec3::new(
        1.0 + tint * 0.72,
        0.97 - tint * tint * 0.54,
        1.0 - tint * 1.25,
    ) * (light * weight * taper)
}

fn sky(d: Vec3, pixel: f32) -> Vec3 {
    // A tilted galactic plane. Noise lives in world space so that the same
    // dust lanes and point sources appear in every lensed image of the sky.
    let latitude = 0.112 * d.x + 0.365 * d.y + 0.924 * d.z;
    let mut haze = Vec3::new(0.0030, 0.0042, 0.0064);
    let mut richness = 0.16;
    if latitude.abs() < 0.24 {
        let along = 0.93 * d.y - 0.37 * d.z;
        let t = latitude + 0.31 * d.x;
        let cloud = noise(13.0 * along, 31.0 * t, 1024.0) - 0.5;
        let grain = noise(61.0 * along, 119.0 * t, 1024.0) - 0.5;
        let b = latitude + 0.055 * cloud + 0.018 * grain;
        let lane = (1.0 - 0.83 * (-4900.0 * b * b).exp2()) * (-211.0 * b * b).exp2();
        let dust = lane * (1.6 * cloud + 1.15 * grain).exp2();
        richness += 0.42 * dust;
        haze += Vec3::new(0.019, 0.022, 0.031) * dust;
    }
    let mut col = haze;
    col += stars(d.x, d.y, d.z, pixel, richness, 91.0);
    col += stars(d.y, d.z, d.x, pixel, richness, 83.0);
    col += stars(d.z, d.x, d.y, pixel, richness, 97.0);
    col += stars(d.x, d.y, d.z, pixel, 0.16, 23.0);
    col += stars(d.y, d.z, d.x, pixel, 0.16, 27.0);
    col += stars(d.z, d.x, d.y, pixel, 0.16, 21.0);
    col
}

/// Linear HDR. Opaque surfaces stop at the first hit. In thin mode the
/// map contains either another emitting crossing or the escaped direction.
pub fn radiance(p: &Params, uv: Vec2, hit: Vec4, back: Vec4) -> Vec3 {
    #[cfg(not(target_arch = "spirv"))]
    let catalog = if back.w == 0.0 && !(p.disk.w == 1.0 && hit.x > 0.0) {
        crate::catalog::sample(Vec3::new(back.x, back.y, back.z))
    } else {
        Vec3::ZERO
    };
    #[cfg(target_arch = "spirv")]
    let catalog = Vec3::ZERO;
    radiance_with_stars(p, uv, hit, back, catalog)
}

/// Shared compositor for a decoded linear stellar catalog, sampled on the
/// host above or from the GPU catalog texture at the escaped direction.
pub fn radiance_with_stars(p: &Params, uv: Vec2, hit: Vec4, back: Vec4, stars: Vec3) -> Vec3 {
    let tan = p.view.z;
    let pixel = (2.0 * tan / p.view.y) / (1.0 + tan * tan * uv.dot(uv)).sqrt();
    let mut color = Vec3::ZERO;
    if p.disk.w > 0.5 && hit.x > 0.0 {
        color = emission(p, hit, pixel);
        if p.disk.w < 1.5 {
            return color;
        }
    }
    if back.w > 0.0 && p.disk.w > 1.5 {
        color += emission(p, back, pixel);
    } else if back.w == 0.0 {
        color += stars;
        if p.fx.x <= 0.5 {
            color += sky(Vec3::new(back.x, back.y, back.z), pixel);
        }
    }
    color
}

fn display(x: f32, raw: bool) -> f32 {
    // A soft toe keeps dark copper visible; the shoulder tends to white
    // without clipping the Doppler-boosted side to a flat solid band.
    let y = if raw {
        sat(x)
    } else {
        x * (2.25 * x + 0.15) / (x * (2.25 * x + 0.9) + 0.60)
    };
    if y <= 0.003_130_8 {
        12.92 * y
    } else {
        1.055 * y.powf(1.0 / 2.4) - 0.055
    }
}

/// Display transform only. Exposure never enters the linear EXR values.
pub fn tonemap(p: &Params, hdr: Vec3) -> Vec3 {
    let raw = p.fx.x > 0.5;
    let rgb = hdr * p.disk.z;
    Vec3::new(
        display(rgb.x, raw),
        display(rgb.y, raw),
        display(rgb.z, raw),
    )
}

#[cfg(all(test, not(target_arch = "spirv")))]
mod tests {
    use super::*;
    use horizon_physics::Camera;

    fn scene() -> Params {
        crate::params(&Camera::default(), 1440, 900, 60.0, 1.0, 1, false, 2)
    }

    fn reference_flux(r: f64, spin: f64) -> f64 {
        let isco = horizon_physics::isco(spin);
        let x0 = isco.sqrt();
        let x = r.sqrt();
        let integral = if spin == 0.0 {
            // Schwarzschild: the integrand reduces to 1 - 3/(x^2 - 3).
            let k = 3.0_f64.sqrt();
            x - x0 - 0.5 * k * (((x - k) * (x0 + k)) / ((x + k) * (x0 - k))).ln()
        } else {
            // Independent closed form: integrate the simple poles at zero
            // and the three distinct roots of x^3 - 3x + 2a.
            let mut value = x - x0 - 1.5 * spin * (x / x0).ln();
            for i in 0..3 {
                let angle = ((-spin).acos() + f64::from(i) * core::f64::consts::TAU) / 3.0;
                let root = 2.0 * angle.cos();
                let residue = -(root - spin).powi(2) / (root * (root * root - 1.0));
                value += residue * ((x - root) / (x0 - root)).ln();
            }
            value
        };
        let scale = 7.0 * (49.0 * isco / 36.0).powi(3);
        scale * integral / (r * r * (x.powi(3) - 3.0 * x + 2.0 * spin))
    }

    #[test]
    fn scientific_disk_matches_schwarzschild_and_signed_kerr_profiles() {
        for spin in [0.0, -0.998, 0.998, -0.9999, 0.9999] {
            let edge = horizon_physics::isco(spin) as f32;
            for r in [1.02 * edge, 1.25 * edge, 1.6 * edge, 2.0 * edge, 30.0, 90.0] {
                let expected = reference_flux(f64::from(r), spin);
                let actual = scientific_flux(r, edge, spin as f32);
                assert!(
                    (f64::from(actual) / expected - 1.0).abs() < 1.0e-5,
                    "a={spin} r={r}: {actual} vs {expected}"
                );
            }
        }
    }

    #[test]
    fn zero_torque_onset_resolves_the_first_radius_outside_isco() {
        for spin in [-1.0, -0.998, 0.0, 0.998, 0.9999] {
            let edge = horizon_physics::isco(spin);
            let r0 = edge as f32;
            let r = r0.next_up();
            assert_eq!(scientific_flux(r0, r0, spin as f32), 0.0);
            assert_eq!(scientific_flux(r0.next_down(), r0, spin as f32), 0.0);
            // N'(x0) = 4D(x0) gives I ~ 2 (x - x0)^2 / x0.
            let x0 = edge.sqrt();
            let d0 = x0.powi(3) - 3.0 * x0 + 2.0 * spin;
            let expected =
                7.0 * (49.0_f64 / 36.0).powi(3) * f64::from(r - r0).powi(2) / (2.0 * x0 * d0);
            let actual = scientific_flux(r, r0, spin as f32);
            assert!((f64::from(actual) / expected - 1.0).abs() < 2.0e-5);
        }
    }

    #[test]
    fn bolometric_shift_and_additive_crossings() {
        let mut p = scene();
        p.fx.x = 1.0;
        p.hole.x = 0.0;
        p.disk.x = 6.0;
        let a = Vec4::new(9.0, 0.4, 1.5, 18.0);
        let b = Vec4::new(12.0, 2.9, 0.5, 47.0);
        let first = reference_flux(9.0, 0.0) as f32 * 1.5_f32.powi(4);
        let second = reference_flux(12.0, 0.0) as f32 * 0.5_f32.powi(4);
        let opaque = radiance(&p, Vec2::ZERO, a, b);
        assert!((opaque - Vec3::splat(first)).length() < 0.00001);
        p.disk.w = 2.0;
        let thin = radiance(&p, Vec2::ZERO, a, b);
        assert!((thin - Vec3::splat(first + second)).length() < 0.00001);
        p.disk.w = 0.0;
        assert_eq!(radiance(&p, Vec2::ZERO, a, b), Vec3::ZERO);
    }

    #[test]
    fn opaque_disk_occults_the_catalog_while_thin_disk_transmits_it() {
        let mut p = scene();
        let hit = Vec4::new(9.0, 0.0, 0.91, 20.0);
        let sky = Vec4::new(-1.0, 0.0, 0.0, 0.0);
        let star = Vec3::new(2.0, 1.0, 0.7);
        let disk = radiance_with_stars(&p, Vec2::ZERO, hit, sky, star);
        assert_eq!(
            disk,
            radiance_with_stars(&p, Vec2::ZERO, hit, sky, Vec3::ZERO)
        );
        p.disk.w = 2.0;
        let through = radiance_with_stars(&p, Vec2::ZERO, hit, sky, star);
        let field = radiance_with_stars(&p, Vec2::ZERO, Vec4::ZERO, sky, star);
        assert!((through - disk - field).length() < 0.00001);
        assert!(field.cmpge(star).all());
        p.fx.x = 1.0;
        assert_eq!(
            radiance_with_stars(&p, Vec2::ZERO, Vec4::ZERO, sky, star),
            star
        );
    }

    #[test]
    fn advection_uses_retarded_time_and_wraps_in_azimuth() {
        let mut p = scene();
        let mut h = Vec4::new(8.0, 1.25, 1.1, 25.0);
        let captured = Vec4::new(0.0, 0.0, 0.0, -1.0);
        let a = radiance(&p, Vec2::ZERO, h, captured);
        p.view.w += 15.0;
        let b = radiance(&p, Vec2::ZERO, h, captured);
        assert!((a - b).length() > 0.001);
        h.w += 15.0;
        assert_eq!(radiance(&p, Vec2::ZERO, h, captured), a);
        h.y += core::f32::consts::TAU;
        assert!((radiance(&p, Vec2::ZERO, h, captured) - a).length() < 0.001);
    }

    #[test]
    fn capture_is_black_and_exposure_is_display_only() {
        let mut p = scene();
        let captured = Vec4::new(0.0, 0.0, 0.0, -1.0);
        let dark = radiance(&p, Vec2::ZERO, Vec4::ZERO, captured);
        assert_eq!(tonemap(&p, dark), Vec3::ZERO);
        let hit = Vec4::new(8.5, 0.32, 1.6, 21.0);
        let light = radiance(&p, Vec2::ZERO, hit, captured);
        let dim = tonemap(&p, light);
        p.disk.z = 2.0;
        let bright = tonemap(&p, light);
        assert_eq!(radiance(&p, Vec2::ZERO, hit, captured), light);
        assert!(bright.cmpgt(dim).all() && bright.max_element() <= 1.0);
        assert!(bright.x > bright.y && bright.y > bright.z);
    }
}
