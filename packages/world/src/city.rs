//! Downtown blocks and sidewalk furniture.
use glam::{vec3 as v, Vec3};
use kage_assets::{buildings, random, Bounds, WHITE};
use kage_core::{
    mesh::{Material, Mesh},
    sim::{Breakable, PropKind},
};

pub(crate) fn city_mesh() -> Mesh {
    build().0
}
pub(crate) fn city_colliders() -> Vec<Bounds> {
    build().1
}

// Each block has two opposing shopping streets.
fn fronts(mut visit: impl FnMut(Vec3, f32, usize)) {
    let mut index = 0;
    for x in [-180., -90., 0., 90.] {
        for z in [-90., 0., 90., 180.] {
            for side in [-1., 1.] {
                for offset in [25., 45.] {
                    visit(v(x + 45. - side * 30., 0., z + offset), side, index);
                    index += 1;
                }
            }
        }
    }
}

fn build() -> (Mesh, Vec<Bounds>) {
    let mut m = Mesh::default();
    let mut solids = Vec::new();
    let mut seed = 93;
    fronts(|origin, side, i| {
        let mut lot = Mesh::default();
        let wall = [
            [0.84, 0.57, 0.43],
            [0.72, 0.69, 0.61],
            [0.86, 0.74, 0.53],
            [0.5, 0.62, 0.61],
            [0.68, 0.45, 0.39],
        ][i % 5];
        buildings::lot(
            &mut lot,
            &mut solids,
            buildings::Lot {
                origin,
                inward: Vec3::X * side,
                tangent: Vec3::Z,
                w: 18.,
                depth: 17. + random(&mut seed) * 8.,
                h: 16. + 58. * random(&mut seed).powi(2),
                wall,
                style: i % 3,
                close: origin.x.abs() < 80.,
            },
        );
        // Curtain walls start above the shop windows.
        lot.vertices
            .retain(|p| p.material != Material::Glass.id() || p.position[1] > 3.);
        m.append(&lot);
        let base = origin + v(-5.6 * side, 0., -6.);
        solids.push(kage_assets::vegetation::palm::palm(
            &mut m, base, &mut seed, i,
        ));
    });
    for axis in [-180., -90., 0., 90., 180.] {
        for i in -10..32 {
            let z = 8. * i as f32;
            if (z.rem_euclid(90.) - 45.).abs() < 33. && z < 240. {
                m.add_box(
                    v(axis, 0.01, z),
                    v(0.17, 0.01, 4.),
                    [0.99, 0.68, 0.22],
                    Material::Matte,
                );
            }
        }
        if axis < -90. {
            continue;
        }
        for i in -7..=7 {
            m.add_box(
                v(i as f32, 0.01, axis + 10.),
                v(0.55, 0.01, 3.),
                WHITE,
                Material::Matte,
            );
        }
    }
    (m, solids)
}

pub(super) fn props() -> Vec<Breakable> {
    use PropKind::*;
    let mut out = Vec::new();
    fronts(|origin, side, i| {
        let mut put = |kind, x, z, half_extents| {
            out.push(Breakable {
                kind,
                position: origin + v(side * x, 0., z),
                yaw: side * std::f32::consts::FRAC_PI_2,
                half_extents,
                broken: false,
            })
        };
        for j in -4..=4 {
            put(GlassPane, 0., j as f32 * 2., v(0.06, 1.35, 0.98));
        }
        put(StreetLamp, -6., 0., v(0.14, 2.9, 0.14));
        let (kind, size) = match i % 4 {
            0 => (TrafficLight, v(0.22, 2.4, 0.22)),
            1 => (Bench, v(0.36, 0.5, 1.)),
            2 => (Hydrant, v(0.22, 0.44, 0.22)),
            _ => (Bin, v(0.35, 0.55, 0.35)),
        };
        put(kind, -5.6, if i % 4 == 0 { -15. } else { 6. }, size);
    });
    out
}

#[test]
fn city_limits() {
    let boxes = city_colliders();
    assert!(!boxes.is_empty());
    for (lo, hi) in boxes {
        assert!(lo.cmplt(hi).all());
        assert!(hi.x <= -7. || lo.x >= 7.);
        assert!(hi.z <= -7. || lo.z >= 7.);
    }
    assert!(city_mesh().vertices.len() < 350_000);
}
