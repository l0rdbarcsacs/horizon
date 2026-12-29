//! Radial modulation from Salas et al. (2025), MAD2TC_R0_27m20.
//! The packed data are normalized diagnostics, not a 3-D fluid solution.
use crate::{Params, Vec4};

// The slow radial envelope uses one epoch per frame (fast-light approximation).
// Only six values go to the shader; no file IO or temporal search per ray.
#[cfg(not(target_arch = "spirv"))]
pub(crate) fn envelope(time: f32) -> [Vec4; 6] {
    const STRIDE: usize = 100; // elapsed t_g followed by six float4 samples
    const DATA: &[u8; 13 * STRIDE] = include_bytes!("mad.bin");
    let read = |offset: usize| f32::from_le_bytes(DATA[offset..offset + 4].try_into().unwrap());
    let end = DATA.len() - STRIDE;
    let epoch = time.clamp(0.0, read(end));
    let mut right = STRIDE;
    while right < end && read(right) < epoch {
        right += STRIDE;
    }
    let left = right - STRIDE;
    let mix = (epoch - read(left)) / (read(right) - read(left));
    std::array::from_fn(|i| {
        let channel = |j: usize| {
            let offset = 4 + 16 * i + 4 * j;
            let a = read(left + offset);
            a + (read(right + offset) - a) * mix
        };
        Vec4::new(channel(0), channel(1), channel(2), channel(3))
    })
}

/// Relative density, H/r, electron temperature and magnetic energy. Constant
/// indices let WebGL read the same uniform block without dynamic array access.
#[inline]
pub(crate) fn profile(p: &Params, r: f32) -> Vec4 {
    let data = &p.plasma;
    if r < 8.0 {
        if r < 4.0 {
            data[0].lerp(data[1], ((r - 2.0) * 0.5).max(0.0))
        } else {
            data[1].lerp(data[2], (r - 4.0) * 0.25)
        }
    } else if r < 16.0 {
        data[2].lerp(data[3], (r - 8.0) * 0.125)
    } else if r < 32.0 {
        data[3].lerp(data[4], (r - 16.0) * 0.0625)
    } else {
        data[4].lerp(data[5], ((r - 32.0) * 0.03125).min(1.0))
    }
}

#[cfg(all(test, not(target_arch = "spirv")))]
mod tests {
    use super::*;
    use horizon_physics::Camera;

    #[test]
    fn late_time_envelope_interpolates_and_holds_outside_the_record() {
        let mut p = crate::params(&Camera::default(), 800, 600, 0., 1., 3, false, 1);
        let first = profile(&p, 8.);
        p.set_time(-1.0);
        assert_eq!(first, profile(&p, 8.));
        p.set_time(120.0);
        let last = profile(&p, 8.);
        assert!((last.x - 1.07).abs() < 0.03 && (last.w - 1.17).abs() < 0.04);
        assert!((last - first).length() > 0.01);
        assert!((profile(&p, 12.) - (last + profile(&p, 16.)) * 0.5).length() < 1e-6);
        p.set_time(300.0);
        assert_eq!(profile(&p, 8.), last);
        assert_eq!(profile(&p, 90.), profile(&p, 64.));
    }
}
