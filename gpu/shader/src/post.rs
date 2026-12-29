//! Reconstruction of the linear scene. All textures are unfilterable, including
//! on adapters without optional float filtering support.
use horizon_optics::{light::tonemap, Params, Vec2, Vec3, Vec4};
#[cfg(target_arch = "spirv")]
use spirv_std::num_traits::Float;
use spirv_std::{
    glam::{IVec2, UVec2},
    image::Image2d,
};

// Positions are measured from the *edge* of the source texture. Scaling the
// original fragment center by powers of two preserves registration even when
// an odd final row/column was replicated during reduction.
#[inline]
pub(super) fn bilinear(image: &Image2d, position: Vec2) -> Vec4 {
    let size: UVec2 = image.query_size_lod(0);
    let point = (position - Vec2::splat(0.5)).max(Vec2::ZERO);
    let lo = point.as_ivec2();
    let hi = (lo + IVec2::ONE).min(size.as_ivec2() - IVec2::ONE);
    let t = point - lo.as_vec2();
    let top = image
        .fetch(lo)
        .lerp(image.fetch(IVec2::new(hi.x, lo.y)), t.x);
    let bottom = image
        .fetch(IVec2::new(lo.x, hi.y))
        .lerp(image.fetch(hi), t.x);
    top.lerp(bottom, t.y)
}

#[inline]
fn luminance(rgb: Vec3) -> f32 {
    rgb.dot(Vec3::new(0.2126, 0.7152, 0.0722))
}

// Extract just the emissive tail at each radius. A quadratic knee avoids a
// threshold contour, and a shoulder limits scatter from unresolved hot texels.
#[inline]
fn glare(image: &Image2d, position: Vec2) -> Vec3 {
    let rgb = bilinear(image, position).truncate();
    let excess = (luminance(rgb) - 0.4).max(0.0);
    rgb * (excess * excess / ((excess + 0.4) * (excess + 0.55) * (1.0 + 0.28 * excess)))
}

pub(super) fn scatter(
    at: Vec2,
    half: &Image2d,
    quarter: &Image2d,
    eighth: &Image2d,
    sixteenth: &Image2d,
) -> Vec3 {
    let light = glare(half, at * 0.5) * 0.012
        + glare(quarter, at * 0.25) * 0.010
        + glare(eighth, at * 0.125) * 0.008
        + glare(sixteenth, at * 0.0625) * 0.006;
    light * Vec3::new(1.0, 0.94, 0.84)
}

// A bounded perceptual contrast estimate for edge detection only. The actual
// coverage blend below uses the shared display transform on both colors.
#[inline]
fn value(rgb: Vec3, exposure: f32) -> f32 {
    let y = luminance(rgb) * exposure;
    (y / (y + 0.4)).sqrt()
}

pub(super) fn antialias(
    p: &Params,
    image: &Image2d,
    at: IVec2,
    center: Vec4,
    glow: Vec3,
    display: Vec3,
) -> Vec3 {
    let end = IVec2::new(p.view.x as i32 - 1, p.view.y as i32 - 1);
    let lo = (at - IVec2::ONE).max(IVec2::ZERO);
    let hi = (at + IVec2::ONE).min(end);
    let west = image.fetch(IVec2::new(lo.x, at.y)).truncate();
    let east = image.fetch(IVec2::new(hi.x, at.y)).truncate();
    let north = image.fetch(IVec2::new(at.x, lo.y)).truncate();
    let south = image.fetch(IVec2::new(at.x, hi.y)).truncate();
    let exposure = p.disk.z;
    let m = value(center.truncate(), exposure);
    let w = value(west, exposure);
    let e = value(east, exposure);
    let n = value(north, exposure);
    let s = value(south, exposure);
    let min = m.min(w.min(e)).min(n.min(s));
    let max = m.max(w.max(e)).max(n.max(s));
    let range = max - min;
    let dx = e - w;
    let dy = s - n;
    // Low contrast or opposing slopes (isolated star, ridge, thin ring).
    if dx.abs().max(dy.abs()) < (0.045 + 0.085 * max).max(0.5 * range) {
        return display;
    }

    // Sobel normal. A clean diagonal step has (3,3) units of contrast,
    // a shallower stair (3,1), a straight step (4,0). A lone bright neighbor
    // reaches only two units, so it cannot smear into the background.
    let nw = value(image.fetch(lo).truncate(), exposure);
    let ne = value(image.fetch(IVec2::new(hi.x, lo.y)).truncate(), exposure);
    let sw = value(image.fetch(IVec2::new(lo.x, hi.y)).truncate(), exposure);
    let se = value(image.fetch(hi).truncate(), exposure);
    let gx = 2.0 * dx + (ne - nw) + (se - sw);
    let gy = 2.0 * dy + (sw - nw) + (se - ne);
    let major = gx.abs().max(gy.abs());
    let minor = gx.abs().min(gy.abs());
    if major <= 2.0 * range || minor == 0.0 {
        return display;
    }

    // Cross the edge along its dominant axis. Preserve resolved gradients
    // and progressively hand coverage over to actual jittered ray samples.
    let bias = (2.0 * m - min - max) / range;
    let opposite = if gx.abs() > gy.abs() {
        if gx * bias > 0.0 {
            west
        } else {
            east
        }
    } else if gy * bias > 0.0 {
        north
    } else {
        south
    };
    let support = (major / range - 2.0).min(1.0);
    let coverage = 0.22 * (minor / major) * support * bias.abs() / center.w.sqrt();
    display.lerp(tonemap(p, opposite + glow), coverage)
}
