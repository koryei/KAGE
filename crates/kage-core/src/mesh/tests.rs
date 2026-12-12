use super::{Material, Mesh};
use glam::Vec3;
use std::collections::HashMap;

const COLOR: [f32; 3] = [0.4, 0.5, 0.6];

fn check_winding(mesh: &Mesh, center: Vec3) {
    assert!(!mesh.is_empty());
    assert_eq!(mesh.len() % 3, 0);
    for tri in mesh.vertices.as_chunks::<3>().0 {
        let point = |i: usize| Vec3::from_array(tri[i].position);
        let face = (point(1) - point(0)).cross(point(2) - point(0));
        assert!(face.dot(point(0) - center) > 0.0);
        for vertex in tri {
            assert!(face.dot(Vec3::from_array(vertex.normal)) > 0.0);
        }
    }
}

#[test]
fn box_has_outward_normals() {
    let mut mesh = Mesh::default();
    let center = Vec3::new(2.0, 4.0, 6.0);
    mesh.add_box(center, Vec3::new(1.0, 2.0, 3.0), COLOR, Material::Matte);
    assert_eq!(mesh.len(), 36);
    check_winding(&mesh, center);
    for vertex in mesh.vertices {
        assert!(
            Vec3::from_array(vertex.normal).dot(Vec3::from_array(vertex.position) - center) > 0.0
        );
    }
}

#[test]
fn round_shapes_have_outward_normals() {
    let center = Vec3::new(1.0, 2.0, 3.0);
    let mut mesh = Mesh::default();
    mesh.add_cylinder(
        center,
        Vec3::new(2.0, 1.0, -3.0),
        1.0,
        2.0,
        13,
        COLOR,
        Material::Metal,
    );
    check_winding(&mesh, center);
    let mut mesh = Mesh::default();
    mesh.add_sphere(center, 2.0, 13, COLOR, Material::Glass);
    check_winding(&mesh, center);
}

#[test]
fn loft_is_closed_and_outward_in_either_ring_order() {
    let mut square = vec![
        Vec3::new(-1.0, -1.0, -1.0),
        Vec3::new(1.0, -1.0, -1.0),
        Vec3::new(1.0, -1.0, 1.0),
        Vec3::new(-1.0, -1.0, 1.0),
    ];
    for smooth in [false, true] {
        let upper = square.iter().map(|p| *p + Vec3::Y * 2.0).collect();
        let mut mesh = Mesh::default();
        mesh.add_loft(&[square.clone(), upper], COLOR, Material::Facade, smooth);
        assert_eq!(mesh.len(), 36);
        check_winding(&mesh, Vec3::ZERO);
        let mut edges = HashMap::new();
        for tri in mesh.vertices.as_chunks::<3>().0 {
            for i in 0..3 {
                let a = tri[i].position.map(f32::to_bits);
                let b = tri[(i + 1) % 3].position.map(f32::to_bits);
                let (key, direction) = if a < b { ((a, b), 1) } else { ((b, a), -1) };
                let (count, balance) = edges.entry(key).or_insert((0, 0));
                *count += 1;
                *balance += direction;
            }
        }
        assert!(edges.values().all(|&edge| edge == (2, 0)));
        square.reverse();
    }
}
