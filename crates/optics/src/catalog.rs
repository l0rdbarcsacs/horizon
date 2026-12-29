//! HYG v4.1 J2000 atlas. See static/catalog-LICENSE.txt for attribution and terms.
use crate::{Vec2, Vec3, Vec4};
use core::f32::consts::{PI, TAU};
use spirv_std::glam::IVec2;
#[cfg(target_arch = "spirv")]
use spirv_std::num_traits::Float;

pub const WIDTH: u32 = 2048;
pub const HEIGHT: u32 = 1024;

/// Each control byte skips its high nibble of black texels, then supplies its
/// low nibble of literal RGBE texels. Only the caller determines the allocation.
#[cfg(not(target_arch = "spirv"))]
fn unpack(mut data: &[u8], texel_count: usize) -> Option<Vec<u8>> {
    let mut atlas = vec![0; texel_count.checked_mul(4)?];
    let mut dst = atlas.as_mut_slice();
    while let Some((&span, rest)) = data.split_first() {
        if span == 0 {
            return None;
        }
        let skip = usize::from(span >> 4) * 4;
        let len = usize::from(span & 15) * 4;
        let (literal, tail) = rest.split_at_checked(len)?;
        let (block, next) = dst.split_at_mut_checked(skip + len)?;
        block[skip..].copy_from_slice(literal);
        dst = next;
        data = tail;
    }
    dst.is_empty().then_some(atlas)
}

/// Row-major, north first. CPU rendering and GPU uploads share one lazily
/// expanded atlas. Upload unmodified to a linear Rgba8Unorm texture.
#[cfg(not(target_arch = "spirv"))]
pub fn pixels() -> &'static [u8] {
    static ATLAS: std::sync::LazyLock<Vec<u8>> = std::sync::LazyLock::new(|| {
        unpack(include_bytes!("stars.bin"), (WIDTH * HEIGHT) as usize)
            .expect("invalid embedded HYG atlas")
    });
    &ATLAS
}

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
fn load(atlas: &[u8], x: i32, y: i32) -> Vec4 {
    let i = (y as usize * WIDTH as usize + x as usize) * 4;
    let pixel = &atlas[i..i + 4];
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
    let atlas = pixels();
    bilinear(
        load(atlas, lo.x, lo.y),
        load(atlas, hi.x, lo.y),
        load(atlas, lo.x, hi.y),
        load(atlas, hi.x, hi.y),
        t,
    )
}

#[cfg(all(test, not(target_arch = "spirv")))]
mod tests {
    use super::*;

    #[test]
    fn sparse_runs_advance_in_texels_and_require_an_exact_fit() {
        let encoded = [0xf0, 0x12, 192, 255, 97, 24, 255, 145, 48, 32, 0x20];
        let atlas = unpack(&encoded, 20).unwrap();
        assert_eq!(&atlas[..64], &[0; 64]);
        assert_eq!(&atlas[64..72], &encoded[2..10]);
        assert_eq!(&atlas[72..], &[0; 8]);
        assert!(unpack(&encoded, 19).is_none());
        assert!(unpack(&encoded, 21).is_none());
        assert!(unpack(&encoded[..9], 18).is_none());
        assert!(unpack(&[0x10, 0x10], 1).is_none());
        assert!(unpack(&[0, 0x10], 1).is_none());
    }

    #[test]
    fn zero_hour_blends_across_the_seam_and_poles_clamp() {
        let (lo, hi, t) = footprint(Vec3::X);
        assert_eq!((lo.x, hi.x), (WIDTH as i32 - 1, 0));
        assert_eq!(t.x, 0.5);
        for (pole, row) in [(Vec3::Z, 0), (-Vec3::Z, HEIGHT as i32 - 1)] {
            let (a, b, _) = footprint(pole);
            assert_eq!((a.y, b.y), (row, row));
        }
    }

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
