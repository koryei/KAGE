use super::{Material, Mesh};
use glam::Vec3;
use std::f32::consts::{PI, TAU};

impl Mesh {
    #[allow(clippy::too_many_arguments)]
    pub fn add_cylinder(
        &mut self,
        center: Vec3,
        axis: Vec3,
        radius: f32,
        length: f32,
        segments: u32,
        color: [f32; 3],
        material: Material,
    ) {
        let axis = axis.normalize_or_zero();
        if axis == Vec3::ZERO || radius <= 0.0 || length <= 0.0 || segments < 3 {
            return;
        }
        let seed = if axis.x.abs() < 0.9 { Vec3::X } else { Vec3::Y };
        let u = seed.cross(axis).normalize();
        let v = axis.cross(u);
        let bottom = center - axis * (length * 0.5);
        let top = center + axis * (length * 0.5);
        for i in 0..segments {
            let n = radial(i, segments, u, v);
            let m = radial((i + 1) % segments, segments, u, v);
            let (a, b) = (bottom + n * radius, bottom + m * radius);
            let (d, c) = (top + n * radius, top + m * radius);
            self.triangle([a, b, c], [n, m, m], color, material);
            self.triangle([a, c, d], [n, m, n], color, material);
            self.triangle([bottom, b, a], [-axis; 3], color, material);
            self.triangle([top, d, c], [axis; 3], color, material);
        }
    }

    pub fn add_sphere(
        &mut self,
        center: Vec3,
        radius: f32,
        segments: u32,
        color: [f32; 3],
        material: Material,
    ) {
        if radius <= 0.0 || segments < 3 {
            return;
        }
        let bands = (segments / 2).max(2);
        let normal = |row, col| {
            if row == 0 {
                -Vec3::Y
            } else if row == bands {
                Vec3::Y
            } else {
                let (y, width) = (PI * (row as f32 / bands as f32 - 0.5)).sin_cos();
                Vec3::Y * y + radial(col, segments, Vec3::X, -Vec3::Z) * width
            }
        };
        for row in 0..bands {
            for col in 0..segments {
                let next = (col + 1) % segments;
                let [a, b, c, d] = [
                    normal(row, col),
                    normal(row, next),
                    normal(row + 1, next),
                    normal(row + 1, col),
                ];
                let mut emit = |normals: [Vec3; 3]| {
                    self.triangle(
                        normals.map(|n| center + n * radius),
                        normals,
                        color,
                        material,
                    );
                };
                // Each pole is a single point, not a ring of quads.
                if row != 0 {
                    emit([a, b, c]);
                }
                if row + 1 != bands {
                    emit([a, c, d]);
                }
            }
        }
    }
}

fn radial(index: u32, segments: u32, u: Vec3, v: Vec3) -> Vec3 {
    let (sin, cos) = (TAU * index as f32 / segments as f32).sin_cos();
    u * cos + v * sin
}
