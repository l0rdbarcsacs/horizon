//! HYG v4.1 J2000 atlas. See static/catalog-LICENSE.txt for attribution and terms.
use crate::{Vec2, Vec3, Vec4};
use core::f32::consts::{PI, TAU};
use spirv_std::glam::IVec2;
#[cfg(target_arch = "spirv")]
use spirv_std::num_traits::Float;

pub const WIDTH: u32 = 1280;
pub const HEIGHT: u32 = 640;

/// Row-major, north first. Upload unmodified to a linear Rgba8Unorm texture.
#[cfg(not(target_arch = "spirv"))]
pub static STARS: &[u8; (WIDTH * HEIGHT * 4) as usize] = include_bytes!("stars.bin");

/// Decode one normalized texture load. Interpolating the exponent itself would
/// create dark seams around every isolated source, so filter in linear light.
#[inline]
pub fn decode(texel: Vec4) -> Vec3 {
    texel.truncate() * (texel.w * 255.0 - 32.0).exp2()
}

/// Unit equatorial direction: +X at RA 0h, +Y at 6h, +Z toward the north pole.
#[inline]
pub fn uv(direction: Vec3) -> Vec2 {
    let ra = if direction.x == 0.0 && direction.y == 0.0 {
        0.0
    } else {
        direction.y.atan2(direction.x) / TAU
    };
    Vec2::new(
        if ra < 0.0 { ra + 1.0 } else { ra },
        direction.z.clamp(-1.0, 1.0).acos() / PI,
    )
}

/// Opposite corners of the four texture loads and their interpolation weights.
/// Longitude repeats across 0h; declination stops at the polar rows.
#[inline]
pub fn footprint(direction: Vec3) -> (IVec2, IVec2, Vec2) {
    let p = uv(direction) * Vec2::new(WIDTH as f32, HEIGHT as f32) - Vec2::splat(0.5);
    let base = p.floor();
    let x = base.x as i32;
    let y = base.y as i32;
    let last_x = WIDTH as i32 - 1;
    let last_y = HEIGHT as i32 - 1;
    let lo = IVec2::new(if x < 0 { last_x } else { x }, y.max(0));
    let hi = IVec2::new(if x == last_x { 0 } else { x + 1 }, (y + 1).min(last_y));
    (lo, hi, p - base)
}

/// Inputs in row-major order: upper left, upper right, lower left, lower right.
#[inline]
pub fn bilinear(a: Vec4, b: Vec4, c: Vec4, d: Vec4, t: Vec2) -> Vec3 {
    let top = decode(a).lerp(decode(b), t.x);
    let bottom = decode(c).lerp(decode(d), t.x);
    top.lerp(bottom, t.y)
}

#[cfg(not(target_arch = "spirv"))]
#[inline]
fn load(x: i32, y: i32) -> Vec4 {
    let i = (y as usize * WIDTH as usize + x as usize) * 4;
    let pixel = &STARS[i..i + 4];
    Vec4::new(
        pixel[0] as f32,
        pixel[1] as f32,
        pixel[2] as f32,
        pixel[3] as f32,
    ) * (1.0 / 255.0)
}

/// Host counterpart of the shader's four unfiltered texture loads.
#[cfg(not(target_arch = "spirv"))]
#[inline]
pub fn sample(direction: Vec3) -> Vec3 {
    let (lo, hi, t) = footprint(direction);
    bilinear(
        load(lo.x, lo.y),
        load(hi.x, lo.y),
        load(lo.x, hi.y),
        load(hi.x, hi.y),
        t,
    )
}

#[cfg(all(test, not(target_arch = "spirv")))]
mod tests {
    use super::*;

    #[test]
    fn sirius_is_a_bright_blue_white_source_at_its_j2000_position() {
        let ra = 6.75248 * TAU / 24.0;
        let dec = (-16.7161_f32).to_radians();
        let rgb = sample(Vec3::new(
            dec.cos() * ra.cos(),
            dec.cos() * ra.sin(),
            dec.sin(),
        ));
        assert!((8.0..12.0).contains(&rgb.max_element()), "{rgb:?}");
        assert!(rgb.z > rgb.x && rgb.x > 0.4 * rgb.z);
    }
}
