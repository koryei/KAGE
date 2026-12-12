use crate::prelude::*;
use kage_core::mesh::Material;

pub type Finish = ([f32; 3], Material);
pub const PEARL: Finish = ([0.94, 0.96, 0.98], CarPaint);
pub const TINT: Finish = ([0.035, 0.095, 0.14], Glass);
pub const STEEL: Finish = (SILVER, Metal);
pub const BLACK: Finish = (DARK, Rubber);

// Each station gives the centre and two radii in the section plane.
pub fn skin(
    m: &mut Mesh,
    axes: (Vec3, Vec3),
    power: f32,
    stations: &[(Vec3, f32, f32)],
    finish: Finish,
) {
    let curve = |x: f32| x.signum() * x.abs().powf(power);
    let rings: Vec<_> = stations
        .iter()
        .map(|&(p, w, h)| {
            (0..24)
                .map(|i| {
                    let (s, c) = (TAU * i as f32 / 24.).sin_cos();
                    p + axes.0 * (w * curve(c)) + axes.1 * (h * curve(s))
                })
                .collect()
        })
        .collect();
    m.add_loft(&rings, finish.0, finish.1, true);
}

pub fn hull(m: &mut Mesh, power: f32, stations: &[[f32; 4]], finish: Finish) {
    let rows: Vec<_> = stations
        .iter()
        .map(|&[z, y, w, h]| (v(0., y, z), w, h))
        .collect();
    skin(m, (Vec3::X, Vec3::Y), power, &rows, finish);
}

pub fn rod(m: &mut Mesh, a: Vec3, b: Vec3, radius: f32, finish: Finish) {
    m.add_cylinder(
        (a + b) * 0.5,
        b - a,
        radius,
        a.distance(b),
        12,
        finish.0,
        finish.1,
    );
}

pub fn oval(m: &mut Mesh, p: Vec3, r: Vec3, finish: Finish) {
    let rows: Vec<_> = (-5..=5)
        .map(|i| {
            let (s, c) = (i as f32 * 0.29).sin_cos();
            (p + Vec3::Y * (s * r.y), c * r.x, c * r.z)
        })
        .collect();
    skin(m, (Vec3::X, Vec3::Z), 1., &rows, finish);
}

pub fn wheel(m: &mut Mesh, p: Vec3, r: f32) {
    for (radius, width, (color, mat)) in [
        (r, 0.66, BLACK),
        (r * 0.64, 0.7, STEEL),
        (r * 0.27, 0.73, BLACK),
    ] {
        m.add_cylinder(p, Vec3::X, radius, width * r, 24, color, mat);
    }
}

#[test]
fn craft_dimensions_and_normals() {
    use crate::{aircraft::jet, vehicles::wayno};
    for (mesh, min, max) in [
        (super::body_mesh(), v(2., 3., 10.), v(4., 4., 12.)),
        (super::rotor_mesh(), v(9.9, 0.05, 9.9), v(10.2, 0.4, 10.2)),
        (super::tail_rotor_mesh(), v(0.05, 1.5, 1.5), v(0.4, 2., 2.)),
        (jet::mesh(), v(15.8, 4., 15.4), v(16.3, 6., 16.)),
        (wayno::body_mesh(), v(1.8, 1.5, 4.2), v(2.3, 1.9, 4.6)),
        (wayno::lidar_mesh(), v(0.4, 0.2, 0.4), v(0.7, 0.4, 0.7)),
    ] {
        assert!(
            mesh.vertices.len() < 150_000,
            "{} vertices",
            mesh.vertices.len()
        );
        let (lo, hi) = bounds(&mesh, 0);
        let size = hi - lo;
        assert!(size.cmpge(min).all() && size.cmple(max).all(), "{size:?}");
        for vertex in mesh.vertices {
            assert!(Vec3::from_array(vertex.position).is_finite());
            assert!((Vec3::from_array(vertex.normal).length() - 1.).abs() < 0.001);
        }
    }
}
