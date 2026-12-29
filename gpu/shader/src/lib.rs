#![cfg_attr(target_arch = "spirv", no_std)]

#[cfg(not(feature = "compute"))]
use horizon_optics::transfer::transfer;
#[cfg(not(feature = "compute"))]
use horizon_optics::{
    catalog,
    light::{radiance_with_stars, sky_transmission, tonemap},
    Vec3,
};
use horizon_optics::{transfer::integrate, Params, Vec2, Vec4};
#[cfg(feature = "compute")]
use spirv_std::glam::UVec3;
#[cfg(not(feature = "compute"))]
use spirv_std::image::Image2d;
use spirv_std::{glam::IVec2, spirv};

#[cfg(not(feature = "compute"))]
mod post;

#[cfg(not(feature = "compute"))]
#[spirv(vertex)]
pub fn vertex(#[spirv(vertex_index)] index: u32, #[spirv(position)] position: &mut Vec4) {
    let x = if index == 1 { 3.0 } else { -1.0 };
    let y = if index == 2 { 3.0 } else { -1.0 };
    *position = Vec4::new(x, y, 0.0, 1.0);
}

#[inline]
fn sight(p: &Params, pixel: Vec4) -> Vec2 {
    // Both stages supply pixel centers, with y increasing downwards.
    let x = pixel.x + p.fx.z;
    let y = pixel.y + p.fx.w;
    Vec2::new(2.0 * x - p.view.x, p.view.y - 2.0 * y) / p.view.y
}

#[cfg(feature = "compute")]
type TransferImage = spirv_std::Image!(2D, format = rgba32f, sampled = false);

#[cfg(feature = "compute")]
#[spirv(compute(threads(8, 8, 1)))]
pub fn transfer_compute(
    #[spirv(global_invocation_id)] id: UVec3,
    #[spirv(uniform, descriptor_set = 0, binding = 0)] p: &Params,
    #[spirv(descriptor_set = 0, binding = 1)] hits: &TransferImage,
    #[spirv(descriptor_set = 0, binding = 2)] backs: &TransferImage,
) {
    compute::<false>(id, p, hits, backs);
}

#[cfg(feature = "compute")]
#[spirv(compute(threads(8, 8, 1)))]
pub fn transfer_software(
    #[spirv(global_invocation_id)] id: UVec3,
    #[spirv(uniform, descriptor_set = 0, binding = 0)] p: &Params,
    #[spirv(descriptor_set = 0, binding = 1)] hits: &TransferImage,
    #[spirv(descriptor_set = 0, binding = 2)] backs: &TransferImage,
) {
    compute::<true>(id, p, hits, backs);
}

#[cfg(feature = "compute")]
fn compute<const COMPACT: bool>(
    id: UVec3,
    p: &Params,
    hits: &TransferImage,
    backs: &TransferImage,
) {
    let x = id.x as f32;
    let y = id.y as f32;
    if x >= p.view.x || y >= p.view.y {
        return;
    }
    let pixel = Vec4::new(x + 0.5, y + 0.5, 0.0, 1.0);
    let (hit, back) = integrate::<COMPACT>(p, sight(p, pixel));
    let at = IVec2::new(id.x as i32, id.y as i32);
    // SAFETY: The two disjoint RGBA32F outputs have extent p.view.xy. Each
    // invocation of the 2D dispatch owns one in-bounds texel in each image.
    unsafe {
        hits.write(at, hit);
        backs.write(at, back);
    }
}

#[cfg(not(feature = "compute"))]
#[spirv(fragment)]
pub fn map(
    #[spirv(frag_coord)] pixel: Vec4,
    #[spirv(uniform, descriptor_set = 0, binding = 0)] p: &Params,
    hit: &mut Vec4,
    back: &mut Vec4,
) {
    (*hit, *back) = transfer(p, sight(p, pixel));
}

#[cfg(not(feature = "compute"))]
#[spirv(fragment)]
pub fn map_software(
    #[spirv(frag_coord)] pixel: Vec4,
    #[spirv(uniform, descriptor_set = 0, binding = 0)] p: &Params,
    hit: &mut Vec4,
    back: &mut Vec4,
) {
    (*hit, *back) = integrate::<true>(p, sight(p, pixel));
}

#[cfg(not(feature = "compute"))]
#[inline]
fn texel(pixel: Vec4) -> IVec2 {
    // Jitter moves the ray, never the address of its stored transfer data.
    IVec2::new(pixel.x as i32, pixel.y as i32)
}

#[cfg(not(feature = "compute"))]
#[inline]
fn starlight(atlas: &Image2d, direction: Vec3) -> Vec3 {
    let (lo, hi, t) = catalog::footprint(direction);
    catalog::bilinear(
        atlas.fetch(lo),
        atlas.fetch(IVec2::new(hi.x, lo.y)),
        atlas.fetch(IVec2::new(lo.x, hi.y)),
        atlas.fetch(hi),
        t,
    )
}

#[cfg(not(feature = "compute"))]
#[inline]
fn sample(p: &Params, uv: Vec2, hit: Vec4, back: Vec4, catalog: &Image2d) -> Vec3 {
    let stars = if back.w == 0.0 && sky_transmission(p, hit) > 0.0 {
        starlight(catalog, back.truncate())
    } else {
        Vec3::ZERO
    };
    // Bound each ray before it enters the half-float history, including the
    // first one. Neither exposure nor lens effects belong in the running mean.
    radiance_with_stars(p, uv, hit, back, stars)
        .max(Vec3::ZERO)
        .min(Vec3::splat(65504.0))
}

#[cfg(not(feature = "compute"))]
#[inline]
fn discontinuity(hit: Vec4, back: Vec4, other_hit: Vec4, other_back: Vec4) -> bool {
    // Only escaped records encode unit directions. A dot below 0.96 means
    // adjacent rays reach patches of sky more than 16 degrees apart.
    let escaped = back.w == 0.0;
    let other_escaped = other_back.w == 0.0;
    ((hit.x > 0.0) != (other_hit.x > 0.0))
        | (escaped != other_escaped)
        | (escaped & other_escaped & (back.truncate().dot(other_back.truncate()) < 0.96))
}

#[cfg(not(feature = "compute"))]
#[inline]
fn critical(p: &Params, at: IVec2, hit: Vec4, back: Vec4, hits: &Image2d, backs: &Image2d) -> bool {
    let end = IVec2::new(p.view.x as i32 - 1, p.view.y as i32 - 1);
    let lo = (at - IVec2::ONE).max(IVec2::ZERO);
    let hi = (at + IVec2::ONE).min(end);
    let west = IVec2::new(lo.x, at.y);
    let east = IVec2::new(hi.x, at.y);
    let north = IVec2::new(at.x, lo.y);
    let south = IVec2::new(at.x, hi.y);
    discontinuity(hit, back, hits.fetch(west), backs.fetch(west))
        | discontinuity(hit, back, hits.fetch(east), backs.fetch(east))
        | discontinuity(hit, back, hits.fetch(north), backs.fetch(north))
        | discontinuity(hit, back, hits.fetch(south), backs.fetch(south))
}

#[cfg(not(feature = "compute"))]
#[spirv(fragment)]
pub fn shade(
    #[spirv(frag_coord)] pixel: Vec4,
    #[spirv(uniform, descriptor_set = 0, binding = 0)] p: &Params,
    #[spirv(descriptor_set = 0, binding = 1)] hits: &Image2d,
    #[spirv(descriptor_set = 0, binding = 2)] backs: &Image2d,
    #[spirv(descriptor_set = 0, binding = 3)] catalog: &Image2d,
    history: &mut Vec4,
) {
    let at = texel(pixel);
    let hit = hits.fetch(at);
    let back = backs.fetch(at);
    // Keep the cached ray independent of the retracing loop: neither the
    // center nor its radiance should be loop-carried through the integrator.
    let center = sample(p, sight(p, pixel), hit, back, catalog);
    let color = if p.fx.x <= 0.5 && p.fx.y >= 0.5 && critical(p, at, hit, back, hits, backs) {
        // The center and four quarter-turns cover five strata on each axis.
        let mut offset = Vec2::new(0.4, 0.2);
        let mut extra = Vec3::ZERO;
        let mut i = 0_u32;
        while i < 4 {
            let uv = sight(p, pixel + Vec4::new(offset.x, offset.y, 0.0, 0.0));
            let (sub_hit, sub_back) = transfer(p, uv);
            extra += sample(p, uv, sub_hit, sub_back, catalog);
            offset = Vec2::new(-offset.y, offset.x);
            i += 1;
        }
        (center + extra) * 0.2
    } else {
        center
    };
    *history = color.extend(1.0);
}

#[cfg(not(feature = "compute"))]
#[spirv(fragment)]
pub fn accumulate(
    #[spirv(frag_coord)] pixel: Vec4,
    #[spirv(uniform, descriptor_set = 0, binding = 0)] p: &Params,
    #[spirv(descriptor_set = 0, binding = 1)] hits: &Image2d,
    #[spirv(descriptor_set = 0, binding = 2)] backs: &Image2d,
    #[spirv(descriptor_set = 0, binding = 3)] catalog: &Image2d,
    #[spirv(descriptor_set = 0, binding = 4)] previous: &Image2d,
    history: &mut Vec4,
) {
    let at = texel(pixel);
    let current = sample(p, sight(p, pixel), hits.fetch(at), backs.fetch(at), catalog);
    // Software devices start with the center sample, without compiling the
    // second copy of the Kerr integrator in the live edge-refinement pass.
    *history = if p.fx.z == 0.0 && p.fx.w == 0.0 {
        current.extend(1.0)
    } else {
        let old = previous.fetch(at);
        let count = old.w + 1.0;
        let mean = old.truncate() + (current - old.truncate()) / count;
        mean.extend(count)
    };
}

#[cfg(not(feature = "compute"))]
#[spirv(fragment)]
pub fn reduce(
    #[spirv(frag_coord)] pixel: Vec4,
    #[spirv(descriptor_set = 0, binding = 1)] source: &Image2d,
    reduced: &mut Vec4,
) {
    // Sample exactly halfway between four input centers for a 2x2 box.
    *reduced = post::bilinear(source, Vec2::new(pixel.x, pixel.y) * 2.0);
}

#[cfg(not(feature = "compute"))]
#[allow(clippy::too_many_arguments)]
#[spirv(fragment)]
pub fn resolve(
    #[spirv(frag_coord)] pixel: Vec4,
    #[spirv(uniform, descriptor_set = 0, binding = 0)] p: &Params,
    #[spirv(descriptor_set = 0, binding = 1)] scene: &Image2d,
    #[spirv(descriptor_set = 0, binding = 2)] half: &Image2d,
    #[spirv(descriptor_set = 0, binding = 3)] quarter: &Image2d,
    #[spirv(descriptor_set = 0, binding = 4)] eighth: &Image2d,
    #[spirv(descriptor_set = 0, binding = 5)] sixteenth: &Image2d,
    display: &mut Vec4,
) {
    let at = texel(pixel);
    let center = scene.fetch(at);
    let cinematic = p.fx.x <= 0.5;
    let glow = if cinematic && p.fx.y >= 0.5 {
        post::scatter(
            Vec2::new(pixel.x, pixel.y),
            half,
            quarter,
            eighth,
            sixteenth,
        )
    } else {
        Vec3::ZERO
    };
    let color = tonemap(p, center.truncate() + glow);
    let resolved = if cinematic {
        post::antialias(p, scene, at, center, glow, color)
    } else {
        color
    };
    *display = resolved.extend(1.0);
}
