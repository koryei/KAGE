use glam::{vec3 as v, Vec3};
use kage_assets::STONE;
use kage_core::mesh::{Material::Matte, Mesh};

pub(super) fn build(m: &mut Mesh) {
    for outward in [-Vec3::Z, -Vec3::X, Vec3::Z] {
        ridge(m, outward, 850., 155., [0.37, 0.5, 0.58]);
        ridge(m, outward, 620., 72., [0.25, 0.41, 0.32]);
    }
    for i in 0..32 {
        let x = -510. + 15. * i as f32;
        let h = 18. + (i * 37 % 59) as f32;
        let z = -565. - (i * 17 % 35) as f32;
        let shade = [0.43, 0.52, 0.59];
        m.add_box(v(x, h * 0.5, z), v(14., h, 18.), shade, Matte);
        m.add_box(v(x, h, z), v(9., 9., 12.), shade, Matte);
    }
    for (x, z) in [
        (-530., -230.),
        (-515., 160.),
        (-310., -345.),
        (-258., 210.),
        (-145., -530.),
        (100., -545.),
        (30., 360.),
        (130., 315.),
    ] {
        for i in 0..18 {
            let p = v(x + (i * 23 % 49) as f32, 0., z + (i * 13 % 31) as f32);
            tree(m, p, 7. + (i * 7 % 9) as f32, i % 3 == 0);
        }
    }
    for side in [-1., 1.] {
        for i in 0..85 {
            let p = v(214. + (i % 3) as f32, -0.8, side * (30. + 7. * i as f32));
            let axis = v(0.4, 1., (i as f32).sin());
            m.add_cylinder(p, axis, 1.5 + (i % 4) as f32 * 0.5, 3., 5, STONE, Matte);
        }
    }
}

fn ridge(m: &mut Mesh, outward: Vec3, distance: f32, height: f32, color: [f32; 3]) {
    let along = outward.cross(Vec3::Y);
    let section = |i: i32| {
        let t = i as f32;
        let phase = t + distance * 0.1;
        let base = outward * distance + along * (t * 45.);
        let rise = height * (0.7 + 0.23 * (phase * 0.45).sin() + 0.15 * (phase * 3.7).cos());
        let crest = base + outward * (95. + 38. * phase.sin()) + Vec3::Y * rise;
        [base - Vec3::Y, crest, base + outward * 230. - Vec3::Y]
    };
    for i in -25..25 {
        let a = section(i);
        let b = section(i + 1);
        for j in 0..2 {
            m.push_quad(a[j], b[j], b[j + 1], a[j + 1], color, Matte);
        }
    }
}

fn tree(m: &mut Mesh, p: Vec3, height: f32, narrow: bool) {
    let bark = [0.29, 0.2, 0.13];
    m.add_cylinder(p + Vec3::Y * 2., Vec3::Y, 0.32, 4., 5, bark, Matte);
    let green = if narrow {
        [0.09, 0.25, 0.17]
    } else {
        [0.14, 0.32, 0.2]
    };
    for layer in 0..3 {
        let y = layer as f32;
        let base = p + Vec3::Y * height * (0.15 + y * 0.2);
        let radius = if narrow { 1.3 } else { 3.5 - y * 0.7 };
        let rim = |i: i32| {
            let angle = i as f32 * std::f32::consts::TAU / 7.;
            v(angle.cos(), 0., angle.sin()) * radius
        };
        let top = base + Vec3::Y * height * 0.45;
        for i in 0..7 {
            let a = rim(i);
            let b = rim(i + 1);
            m.push_quad(
                base + a,
                top + a * 0.1,
                top + b * 0.1,
                base + b,
                green,
                Matte,
            );
        }
    }
}

#[test]
fn additions_fit_budget_and_leave_roads_clear() {
    use super::{land, victorians};
    use kage_core::sim::Surface;

    let mut m = Mesh::default();
    let mut solids = Vec::new();
    victorians::build(&mut m, &mut solids);
    assert_eq!(solids.len(), 84);
    for (lo, hi) in solids {
        for x in [-180., -90., 0., 90., 180.] {
            assert!(hi.x <= x - 14. || lo.x >= x + 14.);
        }
        for z in [-376., -278., -194., -90.] {
            assert!(hi.z <= z - 14. || lo.z >= z + 14.);
        }
    }
    build(&mut m);
    assert!(m.vertices.len() < 400_000);
    let mut bad = std::collections::BTreeSet::new();
    for vertex in &m.vertices {
        let [x, _, z] = vertex.position;
        if matches!(
            land::contact(x, z).surface,
            Surface::Asphalt | Surface::Paving
        ) {
            bad.insert(((x / 5.).round() as i32 * 5, (z / 5.).round() as i32 * 5));
        }
    }
    assert!(
        bad.is_empty(),
        "{} spots: {:?}",
        bad.len(),
        bad.iter().take(60).collect::<Vec<_>>()
    );
}
