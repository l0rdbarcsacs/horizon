//! Cinematic interstellar light, evaluated only for rays that escape.
use super::{cubic, hash, noise, sat, unit};
use crate::Vec3;
#[cfg(target_arch = "spirv")]
use spirv_std::num_traits::Float;

// Longitude is in turns. Each layer closes on a whole lattice cell, even
// after shearing and advecting it with the coarser clouds.
fn cloud(b: f32, longitude: f32, across: f32, cells: f32, pixel: f32) -> f32 {
    let weight = cubic(sat(1.32 - 1.5 * pixel * across));
    if weight <= 0.0 {
        return 0.0;
    }
    weight * (noise(b * across + cells * 0.37, unit(longitude) * cells, cells) - 0.5)
}

fn dust(d: Vec3, latitude: f32, pixel: f32) -> Vec3 {
    let edge = cubic(sat((0.38 - latitude.abs()) * 9.0));
    if edge <= 0.0 {
        return Vec3::ZERO;
    }

    // The poles of this frame lie outside the luminous band.
    let east = 0.969 * d.y - 0.247 * d.z;
    let meridian = 0.9991 * d.x - 0.0104 * d.y - 0.0407 * d.z;
    let l = east.atan2(meridian) / core::f32::consts::TAU;
    let drift = cloud(latitude, l + 0.12 * latitude, 11.0, 37.0, pixel);
    let b = latitude + 0.084 * drift;
    let billow = cloud(b, l - 0.16 * b, 29.0, 93.0, pixel);
    let curl = b + 0.032 * billow;
    let l = l + 0.007 * billow;
    let wisps = cloud(curl, l + 0.10 * b, 76.0, 179.0, pixel);
    let strand = curl + 0.012 * wisps;
    let lace = cloud(strand, l - 0.18 * curl, 172.0, 431.0, pixel);
    let silk = cloud(strand + 0.004 * lace, l, 381.0, 997.0, pixel);
    let fine = cloud(strand, l + 0.11 * strand, 793.0, 2843.0, pixel);

    // Broad starlight behind two broken, overlapping extinction lanes.
    // Keep a cooler low-contrast envelope visible beyond the silver core.
    let veil = (-28.0 * b * b + 1.65 * drift + billow).exp2();
    let core = (-99.0 * curl * curl + 1.9 * billow + 1.4 * drift).exp2();
    let granularity = 1.65 * wisps + 1.35 * lace + 0.98 * silk + 0.71 * fine;
    let rift = strand + 0.005 * lace + 0.002 * silk;
    let fork = rift - 0.046 + 0.092 * drift + 0.039 * billow;
    let depth = (2.8 + granularity) * (-2450.0 * rift * rift).exp2()
        + (1.3 - 1.8 * billow) * (-6150.0 * fork * fork).exp2();
    let transmitted = (granularity - depth).exp2();
    let light = 0.029 * core * transmitted;
    let mist = 0.009 * veil * (0.48 + 0.52 * transmitted);
    (Vec3::new(0.84, 0.91, 1.0) * light + Vec3::new(0.49, 0.65, 1.0) * mist) * edge
}

// Faint background points, independent of the measured HYG sources. In
// orthographic projection the cell density contributes |z|; weighting by
// another |z| gives x² + y² + z² across the three overlapping charts.
fn field(x: f32, y: f32, z: f32, scale: f32, density: f32, pixel: f32) -> Vec3 {
    let limb = cubic(sat((z.abs() - 0.23) * 5.0));
    if limb <= 0.0 {
        return Vec3::ZERO;
    }
    let u = x * scale + if z > 0.0 { 141.0 } else { -141.0 };
    let v = y * scale + scale * 19.0;
    let i = u.floor();
    let j = v.floor();
    let presence = cubic(sat((density - hash(i, j)) * 16.0));
    if presence <= 0.0 {
        return Vec3::ZERO;
    }

    let magnitude = hash(i + 31.0, j - 97.0);
    let m2 = magnitude * magnitude;
    let bright = m2 * m2 * m2;
    let width = 0.00039 + 0.00054 * bright;
    let radius = 0.0015 + 0.00145 * bright;
    let margin = radius * scale;
    let jitter = 1.0 - 2.0 * margin;
    let dx = (u - i - margin - jitter * hash(i + 73.0, j)) / scale;
    let dy = (v - j - margin - jitter * hash(i, j + 59.0)) / scale;
    let dz = (x * dx + y * dy) / z;
    let r2 = dx * dx + dy * dy + dz * dz;
    if r2 >= radius * radius {
        return Vec3::ZERO;
    }

    // Convolve the core with the pixel cone, preserving integrated flux.
    // Compact support keeps its wings continuous across cell boundaries.
    let sigma2 = width * width;
    let variance = sigma2 + 0.27 * pixel * pixel;
    let taper = cubic(sat(2.5 * (1.0 - r2 / (radius * radius))));
    let peak = (0.052 + 0.48 * bright) * sigma2 / variance;
    let intensity = peak * (-0.72135 * r2 / variance).exp2();
    let tint = hash(i - 53.0, j + 29.0) - 0.63;
    let color = Vec3::new(
        1.0 + 0.48 * tint,
        1.0 - 0.32 * tint * tint,
        1.0 - 0.85 * tint,
    );
    color * (intensity * taper * presence * limb * z.abs())
}

pub(super) fn sky(d: Vec3, pixel: f32) -> Vec3 {
    let latitude = 0.042 * d.x + 0.247 * d.y + 0.968 * d.z;
    let density = 0.245 + 0.39 * (-68.0 * latitude * latitude).exp2();
    let mut light = Vec3::new(0.0031, 0.0047, 0.0078) + dust(d, latitude, pixel);
    light += field(d.y, d.z, d.x, 89.0, density, pixel);
    light += field(d.z, d.x, d.y, 103.0, density, pixel);
    light += field(d.x, d.y, d.z, 76.0, density, pixel);
    light
}
