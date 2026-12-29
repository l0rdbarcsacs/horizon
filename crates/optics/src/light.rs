//! Scene-linear emission; all positions and delays come from the ray map.
use crate::{Params, Vec2, Vec3, Vec4};
#[cfg(target_arch = "spirv")]
use spirv_std::num_traits::Float;

#[path = "atmosphere.rs"]
mod atmosphere;

fn sat(x: f32) -> f32 {
    // f32::clamp contains an assertion that forces Rust-GPU to inline its
    // entire call tree. These limits are constant and inputs are finite.
    #[cfg(target_arch = "spirv")]
    {
        x.max(0.0).min(1.0)
    }
    #[cfg(not(target_arch = "spirv"))]
    {
        x.clamp(0.0, 1.0)
    }
}

pub(crate) fn cubic(x: f32) -> f32 {
    x * x * (3.0 - 2.0 * x)
}

pub(crate) fn unit(x: f32) -> f32 {
    x - x.floor()
}

// Float lattice hash. Keep the lattice coordinates small even for long runs.
#[cfg_attr(target_arch = "spirv", inline(never))]
fn hash(i: f32, j: f32) -> f32 {
    let a = unit((i + 17.0) * 0.1031);
    let b = unit((j + 43.0) * 0.1030);
    let c = unit((i + 17.0) * 0.0973);
    let m = a * (b + 33.33) + b * (c + 33.33) + c * (a + 33.33);
    unit((a + b + 2.0 * m) * (c + m))
}

// The angular axis wraps at an integer cell boundary, not at a cut in phi.
#[cfg_attr(target_arch = "spirv", inline(never))]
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

// Keep each octave a call in WGSL: expanding all hash trees inside every
// integration branch can overwhelm the browser's software shader compiler.
#[cfg_attr(target_arch = "spirv", inline(never))]
pub(crate) fn band(x: f32, phase: f32, rings: f32, cells: f32, footprint: f32) -> f32 {
    let weight = cubic(sat(1.48 - footprint * rings));
    if weight <= 0.0 {
        return 0.0;
    }
    weight * (noise(x * rings + cells, unit(phase) * cells, cells) - 0.5)
}

// Twist the coordinates inside isolated eddies. Use tan(angle/2) for the
// rotation; both displacement and slope vanish before the cell boundary.
fn eddy(x: f32, phase: f32) -> Vec2 {
    let u = x * 7.5;
    let v = unit(phase) * 24.0;
    let curl = hash(u.floor() + 37.0, v.floor()) - 0.5;
    let dx = unit(u) - 0.5 + 0.14 * curl;
    let dy = unit(v) - 0.5 - 0.12 * curl;
    let falloff = (1.0 - 5.6 * (dx * dx + dy * dy)).max(0.0);
    let t = 3.7 * curl * falloff * falloff;
    Vec2::new(-(dy + t * dx) / 7.5, (dx - t * dy) / 24.0) * (2.0 * t / (1.0 + t * t))
}

// A luminous fold on a turbulent sheet, not another octave of density.
// Broaden the crest before it becomes subpixel and fade the whole response,
// rather than letting a flattened noise field turn into a bright surface.
fn filament(x: f32, phase: f32, footprint: f32) -> f32 {
    let weight = cubic(sat(1.42 - footprint * 84.0));
    if weight <= 0.0 {
        return 0.0;
    }
    let d = noise(x * 48.0 + 83.0, unit(phase) * 117.0, 117.0) - 0.56;
    weight * (1.0 / (1.0 + (38.0 + 116.0 * weight) * d * d) - 0.36)
}

// Log-radius and azimuth in turns give the same aspect ratio at every
// radius. The large plumes carry the smaller, more slowly slipping wisps.
#[cfg_attr(target_arch = "spirv", inline(never))]
fn plasma(x: f32, phi: f32, age: f32, cone: f32, quality: f32) -> f32 {
    let phase = phi - age / core::f32::consts::TAU + 0.13 * x;
    let footprint = cone * (1.0 + 0.12 * age.abs());
    let plume = band(x, phase, 5.7, 17.0, footprint);
    let drift = phase + 0.013 * plume + 0.004 * age;
    let roll = band(x + 0.055 * plume, drift, 12.9, 43.0, footprint);
    let turn = eddy(x + 0.063 * plume, drift);
    let stream = x + 0.082 * plume + 0.034 * roll + turn.x;
    let azimuth = phase + 0.012 * roll + turn.y;
    let wake = band(stream, azimuth, 24.7, 68.0, footprint);
    let arc = stream + 0.018 * wake;
    let swirl = azimuth + 0.005 * wake;
    let braid = band(arc, swirl, 52.3, 91.0, footprint);
    let knot = band(
        arc + 0.009 * braid,
        swirl - 0.003 * age,
        46.0,
        218.0,
        footprint,
    );
    let folded = arc + 0.007 * knot + 0.006 * braid;
    let sheet = filament(folded, swirl, footprint);
    let thread = band(folded, swirl, 106.0, 163.0, footprint);
    let mut fine = 0.68 * sheet + 0.73 * thread;
    if quality > 0.5 {
        fine += 0.59 * band(folded + 0.004 * thread, swirl, 192.0, 279.0, footprint);
    }
    if quality > 1.5 {
        fine += 0.40 * band(folded, swirl + 0.002 * knot, 378.0, 421.0, footprint);
    }
    let cloud = 0.74 * plume + 0.69 * roll + 0.68 * wake;
    cloud + 0.78 * braid + 0.67 * knot + (1.0 + 0.65 * knot) * fine
}

// Differential rotation would wind a single texture down to subpixel
// rings. Overlap finite-lived realizations in *emission* time. A shared
// lifetime across radii bounds shear; each parcel still moves at Ω(r).
fn turbulence(p: &Params, h: Vec4, cone: f32) -> f32 {
    let edge = p.disk.x;
    let lifetime = 7.5 * (edge * edge.sqrt() + p.hole.x);
    let clock = (p.view.w - h.w) / lifetime;
    let epoch = clock.floor();
    let t = clock - epoch;
    let mix = cubic(sat(2.0 * t - 0.5));
    let orbit = h.x * h.x.sqrt() + p.hole.x;
    let travel = lifetime / orbit;
    let x = (h.x / edge).ln();
    // Reduce in radians before the fine angular octaves amplify roundoff.
    let tau = core::f32::consts::TAU;
    let phi = (h.y - tau * (h.y / tau).floor()) / tau;
    let mut structure = 0.0;
    if mix < 1.0 {
        let a = x + 2.7 * unit(epoch * 0.618_034);
        structure = (1.0 - mix) * plasma(a, phi, t * travel, cone, p.fx.y);
    }
    if mix > 0.0 {
        let b = x + 2.7 * unit((epoch + 1.0) * 0.618_034);
        structure += mix * plasma(b, phi, (t - 1.0) * travel, cone, p.fx.y);
    }
    // Preserve the contrast of the independent fields during the dissolve.
    structure / (1.0 - 2.0 * mix * (1.0 - mix)).sqrt()
}

// Relative units: divide by the Newtonian peak for the same ISCO and
// accretion rate, i.e. multiply the radial law by 7 (49/36)^3 r_isco^3.
// This keeps both senses of rotation visible without fitting the GR peak.
const PEAK_SCALE: f32 = 17.651_384;

// Newtonian zero-torque envelope used only by the cinematic disk.
pub(crate) fn cinematic_flux(x: f32) -> f32 {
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
#[cfg_attr(target_arch = "spirv", inline(never))]
pub(crate) fn thermal(t: f32) -> Vec3 {
    let inv = core::f32::consts::LOG2_E / t.max(0.10);
    let red = 55.0 / ((4.02 * inv).exp2() - 1.0);
    let gold = 119.0 / ((5.50 * inv).exp2() - 1.0);
    let blue = 265.0 / ((7.25 * inv).exp2() - 1.0);
    // Overlapping passbands retain color in the receding copper shadows
    // and let the hot strands approach ivory without a white clip.
    Vec3::new(
        red,
        0.13 * red + 0.87 * gold,
        0.05 * red + 0.16 * gold + 0.94 * blue,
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

    photosphere(p, h, pixel)
}

pub(crate) fn photosphere(p: &Params, h: Vec4, pixel: f32) -> Vec3 {
    let r = h.x;
    let f = cinematic_flux(p.disk.x / r);

    // Project a pixel cone onto the emitting plane, including foreshortening.
    // This is an estimate (no screen derivatives in the shared CPU kernel).
    let ro = p.hole.y;
    let projected = ro * p.hole.z.sin() * (h.y - p.hole.w).cos();
    let height = ro * p.hole.z.cos();
    let d2 = (ro * ro + r * (r - 2.0 * projected)).max(0.0001);
    let dr = r - projected;
    let cone = pixel * (d2 * (1.0 + dr * dr / (height * height + 0.095 * d2))).sqrt() / r;
    let structure = turbulence(p, h, cone);

    // The diffuse photosphere shines through the gaps between hot knots.
    // Temper the rare overlap of several bright folds in scene-linear light.
    // The optical band fades well before the outer edge of the physical disk.
    let radius = r / (5.5 + 1.16 * p.disk.x);
    let r2 = radius * radius;
    let r4 = r2 * r2;
    let window = (0.035 + 0.965 / (1.0 + r4 * r4)) * cubic(sat(5.0 * (1.0 - r / p.disk.y)));
    let temperature = h.z * f.sqrt().sqrt() * (1.02 + 0.09 * structure);
    let density = (2.85 * structure).exp2();
    let radiance = 0.36 + 1.51 * density / (1.0 + 0.095 * density);
    thermal(temperature) * (radiance * window)
}

/// Fraction of the escaped sky transmitted by the volume or photosphere.
#[inline]
pub fn sky_transmission(p: &Params, hit: Vec4) -> f32 {
    if p.disk.w > 2.5 {
        return 1.0 - hit.w;
    }
    if hit.x <= 0.0 || p.disk.w < 0.5 || p.disk.w > 1.5 {
        return 1.0;
    }
    if p.fx.x > 0.5 {
        return 0.0;
    }
    // Keep the larger luminous region of retrograde disks opaque longer.
    let start = (15.0 + p.disk.x).max(18.0);
    cubic(sat((hit.x - start) / (42.0 - start)))
}

/// Linear HDR. Only thin disks can supply a second emitting crossing.
pub fn radiance(p: &Params, uv: Vec2, hit: Vec4, back: Vec4) -> Vec3 {
    #[cfg(not(target_arch = "spirv"))]
    let catalog = if back.w == 0.0 && sky_transmission(p, hit) > 0.0 {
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
    if p.disk.w > 2.5 {
        // The integrated source already includes foreground extinction.
        color = hit.truncate();
    } else {
        if p.disk.w > 0.5 && hit.x > 0.0 {
            color = emission(p, hit, pixel);
        }
        if back.w > 0.0 && p.disk.w > 1.5 {
            color += emission(p, back, pixel);
        }
    }
    if back.w == 0.0 {
        let transmission = sky_transmission(p, hit);
        if transmission > 0.0 {
            let mut sky = stars;
            if p.fx.x <= 0.5 {
                sky += atmosphere::sky(Vec3::new(back.x, back.y, back.z), pixel);
            }
            color += sky * transmission;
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
    fn volume_transmits_only_the_escaped_background() {
        let mut p = scene();
        p.disk.w = 3.0;
        let stars = Vec3::new(2.0, 1.0, 0.7);
        let hit = Vec4::new(0.0, 0.5, 1.2, 0.75);
        let sky = Vec4::new(-1.0, 0.0, 0.0, 0.0);
        let shade = |h, b| radiance_with_stars(&p, Vec2::ZERO, h, b, stars);
        let field = shade(Vec4::ZERO, sky);
        assert!(field.cmpgt(stars).all());
        assert_eq!(shade(hit, sky), hit.truncate() + field * 0.25);
        for fate in [-1.0, -2.0] {
            let back = Vec4::new(0.0, 0.0, 0.0, fate);
            assert_eq!(shade(hit, back), hit.truncate());
            assert_eq!(shade(Vec4::ZERO, back), Vec3::ZERO);
        }
    }

    #[test]
    fn only_the_outer_cinematic_photosphere_feathers() {
        let mut p = scene();
        let hit = |r| Vec4::new(r, 0.2, 1.0, 50.0);
        for isco in [1.0, 6.0, 9.0] {
            p.disk.x = isco;
            assert_eq!(sky_transmission(&p, hit(18.0)), 0.0);
            let inner = sky_transmission(&p, hit(27.0));
            let outer = sky_transmission(&p, hit(36.0));
            assert!(0.0 < inner && inner < outer && outer < 1.0);
            assert_eq!(sky_transmission(&p, hit(42.0)), 1.0);
            assert_eq!(sky_transmission(&p, hit(p.disk.y)), 1.0);
        }
        p.fx.x = 1.0;
        assert_eq!(sky_transmission(&p, hit(p.disk.y)), 0.0);
        assert_eq!(sky_transmission(&p, Vec4::ZERO), 1.0);
        for mode in [0.0, 2.0] {
            p.disk.w = mode;
            assert_eq!(sky_transmission(&p, hit(12.0)), 1.0);
        }
    }

    #[test]
    fn outer_disk_transmits_the_escaped_catalog_and_atmosphere_once() {
        let mut p = scene();
        // Sirius gives the host atlas lookup a nonzero signal.
        let ra = 6.75248 * core::f32::consts::TAU / 24.0;
        let dec = (-16.7161_f32).to_radians();
        let sky = Vec4::new(dec.cos() * ra.cos(), dec.cos() * ra.sin(), dec.sin(), 0.0);
        let captured = Vec4::new(0.0, 0.0, 0.0, -1.0);
        let field = radiance(&p, Vec2::ZERO, Vec4::ZERO, sky);
        assert!(field.max_element() > 1.0);
        for r in [30.0, 60.0] {
            let hit = Vec4::new(r, 0.4, 1.0, 45.0);
            let disk = radiance(&p, Vec2::ZERO, hit, captured);
            let through = radiance(&p, Vec2::ZERO, hit, sky);
            assert!((through - disk - field * sky_transmission(&p, hit)).length() < 0.00001);
            for fate in [-1.0, -2.0] {
                let back = Vec4::new(0.0, 0.0, 0.0, fate);
                assert_eq!(radiance_with_stars(&p, Vec2::ZERO, hit, back, field), disk);
            }
        }
        p.fx.x = 1.0;
        let hit = Vec4::new(60.0, 0.4, 1.0, 45.0);
        assert_eq!(
            radiance_with_stars(&p, Vec2::ZERO, hit, sky, field),
            radiance(&p, Vec2::ZERO, hit, captured)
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
