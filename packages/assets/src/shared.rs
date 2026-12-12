//! Colours and small helpers that several models use.

use glam::Vec3;
use kage_core::mesh::Mesh;

pub const DARK: [f32; 3] = [0.022, 0.026, 0.035];
pub const SILVER: [f32; 3] = [0.55, 0.56, 0.58];
pub const STONE: [f32; 3] = [0.62, 0.56, 0.48];
pub const WHITE: [f32; 3] = [0.94, 0.89, 0.76];

/// The smallest box around a solid part: (lowest corner, highest corner).
pub type Bounds = (Vec3, Vec3);

// Measure only the solid parts, excluding crowns and overhead fixtures.
pub fn bounds(mesh: &Mesh, start: usize) -> Bounds {
    let vertices = &mesh.vertices[start..];
    let first = Vec3::from_array(vertices[0].position);
    vertices.iter().fold((first, first), |(lo, hi), vertex| {
        let p = Vec3::from_array(vertex.position);
        (lo.min(p), hi.max(p))
    })
}

/// A tiny repeatable random number from 0 to 1, so the city is the same every run.
pub fn random(seed: &mut u32) -> f32 {
    *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
    (*seed >> 8) as f32 / 16777216.
}
