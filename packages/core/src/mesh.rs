//! Shared triangle meshes. Positions are in metres, with +Y up.

use glam::Vec3;

mod loft;
mod round;
#[cfg(test)]
mod tests;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Material {
    Matte,
    Asphalt,
    Paving,
    Facade,
    Glass,
    CarPaint,
    Rubber,
    Metal,
    Glow,
    Foliage,
    Water,
}

impl Material {
    pub fn id(self) -> f32 {
        self as u8 as f32
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Vertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub color: [f32; 3],
    pub material: f32,
}

/// An unindexed triangle list, wound counter-clockwise from outside.
#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub vertices: Vec<Vertex>,
}

impl Mesh {
    pub fn push_triangle(
        &mut self,
        a: Vec3,
        b: Vec3,
        c: Vec3,
        color: [f32; 3],
        material: Material,
    ) {
        let normal = (b - a).cross(c - a).normalize_or_zero();
        self.triangle([a, b, c], [normal; 3], color, material);
    }

    pub fn push_quad(
        &mut self,
        a: Vec3,
        b: Vec3,
        c: Vec3,
        d: Vec3,
        color: [f32; 3],
        material: Material,
    ) {
        self.push_triangle(a, b, c, color, material);
        self.push_triangle(a, c, d, color, material);
    }

    pub fn add_box(&mut self, center: Vec3, size: Vec3, color: [f32; 3], material: Material) {
        let h = size.abs() * 0.5;
        let corners = [
            Vec3::new(-h.x, -h.y, -h.z),
            Vec3::new(h.x, -h.y, -h.z),
            Vec3::new(h.x, -h.y, h.z),
            Vec3::new(-h.x, -h.y, h.z),
            Vec3::new(-h.x, h.y, -h.z),
            Vec3::new(h.x, h.y, -h.z),
            Vec3::new(h.x, h.y, h.z),
            Vec3::new(-h.x, h.y, h.z),
        ]
        .map(|p| center + p);
        for [a, b, c, d] in [
            [0, 1, 2, 3],
            [4, 7, 6, 5],
            [0, 4, 5, 1],
            [1, 5, 6, 2],
            [2, 6, 7, 3],
            [3, 7, 4, 0],
        ] {
            self.push_quad(
                corners[a], corners[b], corners[c], corners[d], color, material,
            );
        }
    }

    pub fn append(&mut self, other: &Mesh) {
        self.vertices.extend_from_slice(&other.vertices);
    }

    pub fn len(&self) -> usize {
        self.vertices.len()
    }

    pub fn is_empty(&self) -> bool {
        self.vertices.is_empty()
    }

    fn triangle(
        &mut self,
        points: [Vec3; 3],
        normals: [Vec3; 3],
        color: [f32; 3],
        material: Material,
    ) {
        for (position, normal) in points.into_iter().zip(normals) {
            self.vertices.push(Vertex {
                position: position.to_array(),
                normal: normal.to_array(),
                color,
                material: material.id(),
            });
        }
    }
}
