//! Cinematic, co-rotating plasma on the Kerr ray. This is an emission and
//! absorption model, not a fluid simulation. RGB stays linear and premultiplied.
use crate::light::{band, cinematic_flux, cubic, photosphere, thermal, unit};
use crate::{Params, Vec2, Vec4};
#[cfg(target_arch = "spirv")]
use spirv_std::num_traits::Float;

const EXTENT: f32 = 4.0; // in local scale heights

// The caller has rejected disjoint intervals, including parallel misses.
#[inline]
fn clip(start: f32, delta: f32, lo: f32, hi: f32) -> Vec2 {
    if delta == 0.0 {
        return Vec2::new(0.0, 1.0);
    }
    let a = (lo - start) / delta;
    let b = (hi - start) / delta;
    Vec2::new(a.min(b).max(0.0), a.max(b).min(1.0))
}

// Mean density and first moment in the interval's own [0,1] coordinate.
// The vertical profile is d/dz [z/sqrt(w²+z²)], less its value at the
// surface. Rationalizing the divided difference gives the grazing limit
// directly, even when both ends have exactly the same height. A narrow
// layer between two samples thus contributes its entire column, not zero.
#[cfg_attr(target_arch = "spirv", inline(never))]
fn column(z0: f32, z1: f32, w: f32) -> Vec2 {
    let a = (w * w + z0 * z0).sqrt();
    let b = (w * w + z1 * z1).sqrt();
    let slope = (z0 + z1) / (a + b);
    let mean = 0.5 * (1.0 - slope * slope) * (a + b) / (a * b);
    let edge = w * w + EXTENT * EXTENT;
    let floor = w * w / (edge * edge.sqrt());
    Vec2::new(mean - floor, mean * a / (a + b) - 0.5 * floor)
}

// Coordinates are log radius, azimuth in turns and height in scale heights.
// A broad eddy bends the streamlines of the narrower wakes. The emissive
// folds lie along their flanks, rather than simply coloring density white.
// band() is periodic in azimuth and suppresses unresolved lattice scales.
#[cfg_attr(target_arch = "spirv", inline(never))]
fn streams(x: f32, phi: f32, z: f32, age: f32, footprint: f32) -> Vec2 {
    let phase = phi - age / core::f32::consts::TAU + 0.105 * x;
    let width = footprint * (1.0 + 0.14 * age.abs());
    let plume = band(x + 0.023 * z, phase, 5.3, 12.0, width);
    let drift = phase + 0.014 * plume + 0.008 * z;
    let wake = band(x + 0.072 * plume, drift, 13.8, 26.0, width);
    let shear = x + 0.090 * plume + 0.036 * wake + z * (0.012 + 0.021 * plume);
    let twist = drift + 0.008 * wake;
    let braid = band(shear, twist, 33.5, 45.0, width);
    // Reserve the finer bands for the resolved current sheet. In the diffuse
    // layers the depth integral averages them out before they reach the lens.
    Vec2::new(
        1.28 * plume + 0.93 * wake + 0.67 * braid,
        0.71 * wake + 1.24 * braid,
    )
}

// Local Keplerian advection in retarded time. Crossfade consecutive parcels
// before winding can stretch a filament arbitrarily thin. Compensate for
// the variance lost during the dissolve, not for the brightness of a frame.
fn turbulence(p: &Params, q: Vec4, z: f32, time: Vec2, omega: f32, width: f32) -> Vec2 {
    let edge = p.disk.x;
    let lifetime = 8.5 * (edge * edge.sqrt() + p.hole.x);
    let clock = (p.view.w - time.y) / lifetime;
    let epoch = clock.floor();
    let t = clock - epoch;
    let mix = cubic((2.0 * t - 0.5).clamp(0.0, 1.0));
    let travel = omega * lifetime;
    let phi = unit((p.hole.w + q.z.atan2(q.y) - time.x) / core::f32::consts::TAU);
    let x = -(q.x * edge).ln();
    let mut field = Vec2::ZERO;
    if mix < 1.0 {
        let a = x + 3.1 * unit(epoch * 0.618_034);
        field = streams(a, phi, z, travel * t, width) * (1.0 - mix);
    }
    if mix > 0.0 {
        let b = x + 3.1 * unit((epoch + 1.0) * 0.618_034);
        field += streams(b, phi, z, travel * (t - 1.0), width) * mix;
    }
    field / (1.0 - 2.0 * mix * (1.0 - mix)).sqrt()
}

/// Software rasterizers JIT the whole integrator on the CPU. Restrict the
/// material inside that loop to one analytic column and a band-limited spiral,
/// retaining the same Kerr trajectory, spectral shift and opacity convention.
#[allow(clippy::too_many_arguments)]
pub(crate) fn compact(
    p: &Params,
    q0: Vec4,
    q1: Vec4,
    elapsed: Vec2,
    step: Vec2,
    h: f32,
    energy: f32,
    lz: f32,
    acc: Vec4,
) -> Vec4 {
    let extent = 4.8 * p.lens.w;
    if q0.w.min(q1.w) >= extent || q0.w.max(q1.w) <= -extent || acc.w >= 0.99999 {
        return acc;
    }
    let z0 = q0.w / p.lens.w;
    let z1 = q1.w / p.lens.w;
    let a0 = z0.clamp(-EXTENT, EXTENT);
    let a1 = z1.clamp(-EXTENT, EXTENT);
    let gas = column(a0, a1, 0.55);
    let dz = z1 - z0;
    let span = (a1 - a0).abs();
    let fraction = if dz.abs() < 1e-6 {
        1.0
    } else {
        span / dz.abs()
    };
    let crossing = (z0 > 0.0 && z1 <= 0.0) || (z0 < 0.0 && z1 >= 0.0);
    let t = if crossing {
        -z0 / dz
    } else if dz.abs() < 1e-6 {
        0.5
    } else {
        ((a0 - z0) / dz) + fraction * gas.y / gas.x.max(1e-6)
    };
    let q = q0 + (q1 - q0) * t;
    let u = q.x;
    if u <= 1.0 / p.disk.y || u >= 1.0 / p.disk.x || gas.x <= 0.0 {
        return acc;
    }
    let r = 1.0 / u;
    let a = p.hole.x;
    let plasma = crate::plasma::profile(p, r);
    let omega = 1.0 / (r * r.sqrt() + a);
    let nu = (energy + (a * energy - lz) * u * u.sqrt())
        / (1.0 - 3.0 * u + 2.0 * a * u * u.sqrt()).max(1e-6).sqrt();
    let clock = elapsed + step * t;
    let phi = p.hole.w + q.z.atan2(q.y) - clock.x - omega * (p.view.w - clock.y);
    let radius = r.ln();
    let spiral = 3.0 * phi + 9.5 * radius;
    let plume = (spiral + 0.5 * (phi * 11.0 - r).sin()).sin();
    let wake = (4.0 * spiral + 1.8 * r.sin() + plume).sin();
    let x = r / (6.5 + 1.4 * p.disk.x);
    let x3 = x * x * x;
    let atmosphere = gas.x * h * fraction * r * nu.max(0.0) / (p.lens.w * plasma.y);
    let (heat, column, power) = if crossing {
        // Resolve only the current sheet at high spatial frequencies. The
        // winding mode numbers are integral so the azimuth seam stays closed.
        let shear = radius + 0.048 * plume + 0.016 * wake;
        let ridge = (92.0 * shear + 19.0 * phi + 1.2 * wake).sin();
        let filament = (173.0 * shear + 32.0 * phi + 2.5 * ridge).sin();
        let detail = 0.28 * plume + 0.28 * wake + 0.42 * ridge + 0.28 * filament;
        let strength = (1.95 * detail).exp2();
        (detail, 1.5 + 0.16 * atmosphere, 0.32 + 1.9 * strength)
    } else {
        (0.35 * plume + 0.17 * wake, 0.18 * atmosphere, 0.55)
    };
    let depth = p.lens.z * plasma.x * column * (1.0 + 0.55 * heat) / (1.0 + x3 * x3);
    let opacity = 1.0 - (-core::f32::consts::LOG2_E * depth).exp2();
    let temperature =
        plasma.z * cinematic_flux(p.disk.x * u).sqrt().sqrt() * (1.0 + 0.115 * heat) / nu.max(1e-6);
    let light = thermal(temperature.min(1.85)) * (power * plasma.w);
    acc + light.extend(1.0) * ((1.0 - acc.w) * opacity)
}

/// Integrate one backward RKN interval in Mino time. q = (1/r, X, Y, Z);
/// the two clocks are accumulated frame dragging and positive lookback time.
/// The return value is (foreground radiance, 1 - remaining transmission).
#[allow(clippy::too_many_arguments)]
#[inline]
pub fn march(
    p: &Params,
    q0: Vec4,
    q1: Vec4,
    elapsed: Vec2,
    step: Vec2,
    h: f32,
    energy: f32,
    lz: f32,
    accumulated: Vec4,
) -> Vec4 {
    // Conservative support before the local pressure scale height is known.
    let top = EXTENT * 1.2 * p.lens.w;
    let scale = 6.5 + 1.4 * p.disk.x;
    let outer = p.disk.y.min(3.6 * scale);
    let lo = 1.0 / outer;
    let hi = 1.0 / p.disk.x;
    if p.lens.z <= 0.0
        || accumulated.w >= 0.999_99
        || q0.w.min(q1.w) >= top
        || q0.w.max(q1.w) <= -top
        || q0.x.min(q1.x) >= hi
        || q0.x.max(q1.x) <= lo
    {
        return accumulated;
    }
    let dq = q1 - q0;
    let radial = clip(q0.x, dq.x, lo, hi);
    let slab = clip(q0.w, dq.w, -top, top);
    let start = radial.x.max(slab.x);
    let end = radial.y.min(slab.y);
    if end <= start {
        return accumulated;
    }

    // Recover the leading radial bend from the angular chord. Its squared
    // length is h²(J² + (a E Z)²) to fourth order. This keeps the sample
    // on the curved ray at a radial turning point, not on a constant-r ring.
    let a = p.hole.x;
    let ae = a * energy * h;
    let ell = lz * h;
    let mid = (q0 + q1) * 0.5;
    let j2 = dq.y * dq.y + dq.z * dq.z + dq.w * dq.w - ae * ae * mid.w * mid.w;
    let carter = j2 - ell * ell;
    let k = carter + (ell - ae) * (ell - ae);
    let bend = 0.5 * mid.x * (ae * ae - j2 + mid.x * (3.0 * k - 2.0 * a * a * carter * mid.x));
    // Integrate the analytic column once over each clipped ray segment.
    // Quality already controls the angular extent of each geodesic step.
    let cell = end - start;
    let pixel = 2.0 * p.view.z / p.view.y;
    let mut result = accumulated;
    let begin = start;
    // Hold the radial simulation profile fixed over this small cell.
    // Clip again at its actual surface before taking vertical moments.
    let center = begin + 0.5 * cell;
    let uc = q0.x + dq.x * center - bend * center * (1.0 - center);
    let plasma = crate::plasma::profile(p, 1.0 / uc.clamp(lo, hi));
    let height = p.lens.w * plasma.y;
    let za = (q0.w + begin * dq.w) / height;
    let change = dq.w * cell / height;
    let zb = za + change;
    if za.min(zb) >= EXTENT || za.max(zb) <= -EXTENT {
        return result;
    }
    let bounds = clip(za, change, -EXTENT, EXTENT);
    let t0 = begin + cell * bounds.x;
    let dt = cell * (bounds.y - bounds.x);
    let z0 = za + change * bounds.x;
    let dz = dq.w * dt / height;
    let core = column(z0, z0 + dz, 0.19) * 0.21;
    let mantle = column(z0, z0 + dz, 0.77) * 0.19;
    let corona = column(z0, z0 + dz, 1.85) * 0.053;
    let gas = core + mantle + corona;
    if gas.x <= 0.000_001 {
        return result;
    }
    let t = t0 + dt * (gas.y / gas.x).clamp(0.0, 1.0);
    let mut q = q0 + dq * t;
    q.x -= bend * t * (1.0 - t);
    if q.x <= lo || q.x >= hi {
        return result;
    }
    let u = q.x;
    let r = 1.0 / u;
    let radius = r / scale;
    let r3 = radius * radius * radius;
    let fade = cubic((5.0 * (1.0 - r / outer)).clamp(0.0, 1.0))
        * cubic((16.0 * (1.0 - p.disk.x * u)).min(1.0))
        / (1.0 + r3 * r3);

    // Same circular Omega at all heights, with the local Kerr metric
    // normalization. nu = -k.u_em in units of the camera frequency;
    // d(length)_em = nu Sigma d(Mino), divided by H = height * r.
    let u32_power = u * u.sqrt();
    let orbit = 1.0 + a * u32_power;
    let omega = u32_power / orbit;
    let z2 = q.w * q.w;
    let au2 = a * a * u * u;
    let sigma = 1.0 + au2 * z2;
    let shift = 1.0 + a * u32_power * z2;
    let norm = orbit * orbit - u * ((1.0 + au2) * (1.0 - z2) + 2.0 * shift * shift / sigma);
    let nu = (energy * orbit - lz * u32_power) / norm.max(1.0e-8).sqrt();
    let depth = p.lens.z * plasma.x * gas.x * fade * nu * sigma * r * (h * dt / height);
    if depth <= 0.000_001 {
        return result;
    }

    // Filter both the pixel cone and the material traversed in this
    // quadrature cell. The latter shrinks for a steep, narrow crossing.
    // No random offset, frame index or screen-space pattern enters it.
    let time = elapsed + step * t;
    let beam = pixel * time.y * u;
    let dr = (dq.x + bend * (2.0 * t - 1.0)) * dt * r;
    let dphi = (ell / (1.0 - z2) + step.x - omega * step.y) * dt;
    let z = q.w / height;
    let span = 0.42 + z.abs();
    let path = dr * dr + 0.028 * dphi * dphi + 0.000_24 * dz * dz;
    let width = (beam * beam + 0.085 * path * span * span / (span * span + dz * dz)).sqrt();
    let field = turbulence(p, q, z, time, omega, width);
    let concentration = (3.65 * field.x).exp2();
    let density = 0.12 + concentration / (1.0 + 0.24 * concentration);
    let tau = 0.32 * depth * density;

    // A hot, narrow current sheet, a cooler absorbing mantle, then a
    // tenuous hot skin. Planck response already includes the frequency
    // shift (g = 1/nu); applying a bolometric g^4 here would double it.
    let sheet = core.x / gas.x;
    let skin = corona.x / gas.x;
    let heat = plasma.w * ((2.4 + 1.05 * plasma.w) * field.y + 0.85 * field.x).exp2();
    let knot = heat / (1.0 + 0.25 * heat);
    let source = 0.82 + 0.18 * sheet + 0.23 * skin + 0.115 * knot;
    let temp = plasma.z * cinematic_flux(p.disk.x * u).sqrt().sqrt() * source / nu;
    let power = (0.32 + 0.38 * sheet) * (0.15 + 1.13 * knot);
    let rgb = thermal(temp.min(1.85)) * power;

    // A narrow, optically thick current sheet inside the diffuse gas is
    // thinner than a quadrature cell. Sample it at its actual crossing
    // instead of smearing out its filaments over the full cell footprint.
    let ze = z0 + dz;
    if (z0 > 0.0 && ze <= 0.0) || (z0 < 0.0 && ze >= 0.0) {
        let f = (z0 / -dz).clamp(0.0, 1.0);
        let cross = t0 + dt * f;
        let weight = (1.0 - result.w) * (1.0 - (-core::f32::consts::LOG2_E * f * tau).exp2());
        result += rgb.extend(1.0) * weight;
        let position = q0 + dq * cross;
        let us = position.x - bend * cross * (1.0 - cross);
        if us > lo && us < hi {
            let at = elapsed + step * cross;
            let orbital = us * us.sqrt();
            let g = (1.0 - 3.0 * us + 2.0 * a * orbital).max(0.0).sqrt()
                / (energy + (a * energy - lz) * orbital);
            let hit = Vec4::new(
                1.0 / us,
                p.hole.w + position.z.atan2(position.y) - at.x,
                g * plasma.z,
                at.y,
            );
            let mu = (dq.w.abs() * us * g / h).clamp(0.08, 1.0);
            let optical = p.lens.z * plasma.x * fade * (0.65 + 0.25 * density) / mu;
            let coverage = 1.0 - (-core::f32::consts::LOG2_E * optical).exp2();
            let light = photosphere(p, hit, pixel) * (1.15 * plasma.w.sqrt());
            result += light.extend(1.0) * ((1.0 - result.w) * coverage);
        }
        let rest = 1.0 - (-core::f32::consts::LOG2_E * (1.0 - f) * tau).exp2();
        result += rgb.extend(1.0) * ((1.0 - result.w) * rest);
    } else {
        let opacity = 1.0 - (-core::f32::consts::LOG2_E * tau).exp2();
        result += rgb.extend(1.0) * ((1.0 - result.w) * opacity);
    }
    result
}

#[cfg(all(test, not(target_arch = "spirv")))]
mod tests {
    use super::*;
    use horizon_physics::Camera;

    fn scene() -> Params {
        crate::params(&Camera::default(), 1440, 900, 37.0, 1.0, 3, false, 2)
    }

    fn segment(p: &Params, z: f32, lz: f32, front: Vec4) -> Vec4 {
        let q = Vec4::new(0.125, (1.0 - z * z).sqrt(), 0.0, z);
        march(
            p,
            q,
            q,
            Vec2::ZERO,
            Vec2::new(0.0, 0.21),
            0.002,
            1.0,
            lz,
            front,
        )
    }

    #[test]
    fn grazing_column_and_unresolved_sheet_have_exact_limits() {
        let w = 0.19;
        let floor = w * w / (w * w + 16.0_f32).powf(1.5);
        let tangent = column(0.0, 0.0, w);
        assert!((tangent.x - (1.0 / w - floor)).abs() < 1.0e-6);
        let whole = column(-4.0, 4.0, w);
        assert!((whole.x - (1.0 / (16.0 + w * w).sqrt() - floor)).abs() < 1.0e-6);
        assert!((whole.y / whole.x - 0.5).abs() < 1.0e-6);
    }

    #[test]
    fn transmission_multiplies_and_foreground_survives() {
        let mut p = scene();
        let z = 0.45 * p.lens.w;
        let front = Vec4::new(0.52, 0.20, 0.07, 0.43);
        p.lens.z = 0.0;
        assert_eq!(segment(&p, z, 0.0, front), front);
        p.lens.z = 1.0;
        assert_eq!(segment(&p, 4.9 * p.lens.w, 0.0, front), front);
        let one = segment(&p, z, 0.0, Vec4::ZERO);
        assert!(one.x > 0.0 && one.w > 0.0 && one.w < 1.0);
        let mixed = segment(&p, z, 0.0, front);
        assert!((mixed - front - one * (1.0 - front.w)).abs().max_element() < 2.0e-6);
        p.lens.z = 2.0;
        let two = segment(&p, z, 0.0, Vec4::ZERO);
        assert!((1.0 - two.w - (1.0 - one.w).powi(2)).abs() < 2.0e-6);
    }

    #[test]
    fn approaching_gas_has_a_hotter_spectrum() {
        let p = scene();
        let near = segment(&p, 0.0, 5.0, Vec4::ZERO);
        let far = segment(&p, 0.0, -5.0, Vec4::ZERO);
        assert!(near.x > far.x && near.z / near.x > far.z / far.x);
    }

    #[test]
    fn accumulated_hdr_stays_bounded_at_extreme_heights_and_spins() {
        for spin in [-0.998, 0.0, 0.998] {
            let cam = Camera {
                spin,
                ..Camera::default()
            };
            let mut p = crate::params(&cam, 1024, 768, -115.0, 1.0, 3, false, 2);
            p.lens.z = 4.0;
            for height in [0.01, 0.18] {
                p.lens.w = height;
                let mut hit = Vec4::ZERO;
                for n in -12..12 {
                    let z = n as f32 * height / 3.0;
                    let q = Vec4::new(0.72 / p.disk.x, (1.0 - z * z).sqrt(), 0.0, z);
                    let tick = Vec2::new(0.01, 0.8);
                    hit = march(&p, q, q, tick * (n + 12) as f32, tick, 0.025, 0.1, 0.0, hit);
                    assert!(hit.is_finite() && hit.min_element() >= 0.0 && hit.w <= 1.0);
                    // A weighted mixture cannot outshine the maximum source.
                    assert!(hit.truncate().max_element() <= 80.0 * hit.w + 1.0e-5);
                }
                assert!(hit.x > 0.0);
            }
        }
    }
}
