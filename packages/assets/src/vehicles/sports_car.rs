use crate::prelude::*;

const RED: [f32; 3] = [0.68, 0.012, 0.018];
pub const WHEEL_RADIUS: f32 = 0.34;
pub const WHEEL_OFFSETS: [Vec3; 4] = [
    v(-0.83, 0.34, -1.32),
    v(0.83, 0.34, -1.32),
    v(-0.83, 0.34, 1.32),
    v(0.83, 0.34, 1.32),
];

use kage_core::mesh::Material;
mod cabin;
mod ends;
mod shell;
mod wheels;
pub use wheels::wheel_mesh;
type Color = [f32; 3];
const VOID: Color = [0.006, 0.007, 0.011];
const TITANIUM: Color = [0.16, 0.17, 0.19];
fn rod(m: &mut Mesh, a: Vec3, b: Vec3, r: f32, c: Color, k: Material) {
    let axis = (b - a).normalize();
    let u = axis.any_orthonormal_vector() * r;
    let w = axis.cross(u);
    let offset = |i: usize| {
        let (sin, cos) = (TAU * (i % 6) as f32 / 6.).sin_cos();
        u * cos + w * sin
    };
    for i in 0..6 {
        let p = offset(i);
        let q = offset(i + 1);
        m.push_quad(a + p, a + q, b + q, b + p, c, k);
    }
}
fn line(m: &mut Mesh, p: &[Vec3], r: f32, c: Color, k: Material) {
    for w in p.windows(2) {
        rod(m, w[0], w[1], r, c, k);
    }
}
fn oval(m: &mut Mesh, p: Vec3, size: Vec3, c: Color, k: Material) {
    let start = m.len();
    m.add_sphere(Vec3::ZERO, 1., 16, c, k);
    for vert in &mut m.vertices[start..] {
        let n = Vec3::from_array(vert.normal);
        vert.position = (p + n * size).to_array();
        vert.normal = (n / size).normalize().to_array();
    }
}
pub fn car_body_mesh() -> Mesh {
    let mut m = Mesh::default();
    shell::build(&mut m);
    cabin::build(&mut m);
    ends::build(&mut m);
    m
}
