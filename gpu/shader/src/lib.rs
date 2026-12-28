#![cfg_attr(target_arch = "spirv", no_std)]

#[cfg(not(feature = "compute"))]
use horizon_optics::{
    catalog,
    light::{radiance_with_stars, tonemap},
    Vec3,
};
use horizon_optics::{transfer::transfer, Params, Vec2, Vec4};
#[cfg(feature = "compute")]
use spirv_std::glam::UVec3;
#[cfg(not(feature = "compute"))]
use spirv_std::image::Image2d;
use spirv_std::{glam::IVec2, spirv};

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
    let x = id.x as f32;
    let y = id.y as f32;
    if x >= p.view.x || y >= p.view.y {
        return;
    }
    let pixel = Vec4::new(x + 0.5, y + 0.5, 0.0, 1.0);
    let (hit, back) = transfer(p, sight(p, pixel));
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
fn sample(p: &Params, pixel: Vec4, hits: &Image2d, backs: &Image2d, catalog: &Image2d) -> Vec3 {
    let at = texel(pixel);
    let hit = hits.fetch(at);
    let back = backs.fetch(at);
    let stars = if back.w == 0.0 && (hit.x == 0.0 || p.disk.w != 1.0) {
        starlight(catalog, back.truncate())
    } else {
        Vec3::ZERO
    };
    radiance_with_stars(p, sight(p, pixel), hit, back, stars)
}

#[cfg(not(feature = "compute"))]
#[spirv(fragment)]
pub fn shade(
    #[spirv(frag_coord)] pixel: Vec4,
    #[spirv(uniform, descriptor_set = 0, binding = 0)] p: &Params,
    #[spirv(descriptor_set = 0, binding = 1)] hits: &Image2d,
    #[spirv(descriptor_set = 0, binding = 2)] backs: &Image2d,
    #[spirv(descriptor_set = 0, binding = 3)] catalog: &Image2d,
    display: &mut Vec4,
) {
    *display = tonemap(p, sample(p, pixel, hits, backs, catalog)).extend(1.0);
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
    display: &mut Vec4,
) {
    // The host clears history to transparent black on a new sequence. Average
    // in linear light; only the canvas target receives display encoding.
    let old = previous.fetch(texel(pixel));
    let count = old.w + 1.0;
    let current = sample(p, pixel, hits, backs, catalog);
    let mean = old.truncate() + (current - old.truncate()) / count;
    *history = mean.min(Vec3::splat(65504.0)).extend(count);
    *display = tonemap(p, mean).extend(1.0);
}
