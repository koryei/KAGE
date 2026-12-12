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

// Leave a central strip between the two rows for the cross-street shops.
fn fronts(mut visit: impl FnMut(Vec3, Vec3, Vec3, usize)) {
    let mut index = 0;
    for x in [-180., -90., 0., 90.] {
        for (z, length) in [(-90., 90.), (0., 90.), (90., 90.), (180., 72.)] {
            for side in [-1., 1.] {
                let count = if length == 72. { 2 } else { 3 };
                for j in 0..count {
                    let offset = length * 0.5 + 20. * (j as f32 - (count - 1) as f32 * 0.5);
                    let origin = v(x + 45. - side * 30., 0., z + offset);
                    visit(origin, Vec3::X * side, Vec3::Z, index);
                    index += 1;
                }
                let edge = z + length * 0.5 - side * (length * 0.5 - 15.);
                visit(v(x + 45., 0., edge), Vec3::Z * side, Vec3::X, index);
                index += 1;
            }
        }
    }
}

fn build() -> (Mesh, Vec<Bounds>) {
    let mut m = Mesh::default();
    let mut solids = Vec::new();
    let mut seed = 93;
    fronts(|origin, inward, tangent, i| {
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
                inward,
                tangent,
                w: 18.,
                depth: 17. + random(&mut seed) * 2.,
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
        if inward.x == 0. || i % 2 == 1 {
            return;
        }
        let base = origin - inward * 5.6 - tangent * 6.;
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
    fronts(|origin, inward, tangent, i| {
        let yaw = inward.x.atan2(inward.z);
        let mut put = |kind, x, z, half_extents: Vec3| {
            out.push(Breakable {
                kind,
                position: origin + inward * x + tangent * z,
                yaw,
                half_extents: inward.abs() * half_extents.x
                    + Vec3::Y * half_extents.y
                    + tangent * half_extents.z,
                broken: false,
            })
        };
        for j in -4..=4 {
            // Deeper than the pane looks, so it is hit before the door frames that
            // stand just in front of it.
            put(GlassPane, 0., j as f32 * 2., v(0.22, 1.35, 0.98));
        }
        put(StreetLamp, -6., 0., v(0.14, 2.9, 0.14));
        let (kind, size) = match i % 4 {
            0 => (TrafficLight, v(0.22, 2.4, 0.22)),
            1 => (Bench, v(0.36, 0.5, 1.)),
            2 => (Hydrant, v(0.22, 0.44, 0.22)),
            _ => (Bin, v(0.35, 0.55, 0.35)),
        };
        put(kind, -5.6, 6., size);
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
    assert!(city_mesh().vertices.len() < 900_000);
}
