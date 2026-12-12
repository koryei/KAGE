//! Parked business jet. Ground origin below mid-fuselage.
use super::helicopter::sections::*;
use crate::prelude::*;

const BLUE: Finish = ([0.035, 0.2, 0.52], CarPaint);

pub fn mesh() -> Mesh {
    let mut m = Mesh::default();
    hull(
        &mut m,
        1.,
        &[
            [-7.8, 1.69, 0.035, 0.04],
            [-7.67, 1.7, 0.19, 0.15],
            [-7.35, 1.73, 0.41, 0.32],
            [-6.9, 1.77, 0.59, 0.46],
            [-6.37, 1.82, 0.74, 0.6],
            [-5.95, 1.9, 0.84, 0.74],
            [-5.46, 1.99, 0.94, 0.93],
            [-5., 2., 0.99, 1.02],
            [-4.4, 2., 1., 1.05],
            [-3., 2., 1., 1.05],
            [0., 2., 1., 1.05],
            [2.6, 2., 1., 1.05],
            [3.6, 2.04, 0.96, 0.99],
            [4.5, 2.13, 0.84, 0.86],
            [5.4, 2.26, 0.66, 0.68],
            [6.3, 2.39, 0.45, 0.48],
            [7.2, 2.51, 0.23, 0.27],
            [7.8, 2.58, 0.055, 0.07],
        ],
        PEARL,
    );
    for face in m.vertices.as_chunks_mut::<3>().0.iter_mut() {
        let p = face
            .iter()
            .map(|q| Vec3::from_array(q.position))
            .sum::<Vec3>()
            / 3.;
        if p.z > -6.37 && p.z < -5. && p.y > 2.26 && p.y < 2.84 && p.x.abs() > 0.05 {
            for q in face {
                q.material = Glass.id();
                q.color = TINT.0;
            }
        }
    }
    skin(
        &mut m,
        (Vec3::X, Vec3::Z),
        1.,
        &[
            (v(0., 2.42, 5.9), 0.24, 1.55),
            (v(0., 3., 6.12), 0.2, 1.28),
            (v(0., 3.6, 6.55), 0.15, 0.96),
            (v(0., 4.52, 7.02), 0.09, 0.66),
            (v(0., 4.86, 7.17), 0.07, 0.53),
        ],
        BLUE,
    );
    for s in [-1., 1.] {
        for i in 0..10 {
            let z = -4.12 + i as f32 * 0.69;
            oval(&mut m, v(0.959 * s, 2.28, z), v(0.069, 0.222, 0.155), STEEL);
            oval(&mut m, v(0.976 * s, 2.28, z), v(0.061, 0.196, 0.132), TINT);
        }
        let stripe = [
            v(0.75 * s, 1.81, -6.3),
            v(0.978 * s, 1.79, -5.),
            v(0.987 * s, 1.79, -4.4),
            v(0.987 * s, 1.79, 2.6),
            v(0.96 * s, 1.97, 3.6),
            v(0.84 * s, 2.22, 4.5),
            v(0.63 * s, 2.5, 5.4),
        ];
        for pair in stripe.windows(2) {
            rod(&mut m, pair[0], pair[1], 0.055, BLUE);
        }
        let foil = |x: f32, y, z, h, w| (v(x * s, y, z), h, w);
        let axes = (Vec3::Y, Vec3::Z);
        skin(
            &mut m,
            axes,
            1.,
            &[
                foil(0.42, 1.36, 0.25, 0.22, 1.93),
                foil(1.3, 1.39, 0.64, 0.19, 1.7),
                foil(2.8, 1.49, 1.24, 0.15, 1.35),
                foil(5., 1.68, 2.19, 0.105, 0.91),
                foil(7., 1.88, 3.09, 0.071, 0.57),
                foil(7.75, 1.99, 3.45, 0.052, 0.39),
            ],
            PEARL,
        );
        skin(
            &mut m,
            (Vec3::X, Vec3::Z),
            1.,
            &[
                foil(7.71, 1.96, 3.45, 0.08, 0.39),
                foil(7.82, 2.15, 3.54, 0.06, 0.34),
                foil(8., 2.89, 3.97, 0.028, 0.14),
            ],
            BLUE,
        );
        skin(
            &mut m,
            axes,
            1.,
            &[
                foil(0., 4.76, 6.85, 0.11, 0.93),
                foil(1., 4.79, 7., 0.09, 0.71),
                foil(2.9, 4.88, 7.45, 0.04, 0.34),
            ],
            PEARL,
        );
        engine(&mut m, s);
        gear(&mut m, 1.65 * s, 0.97, 1.4, 0.33);
    }
    gear(&mut m, 0., -5.16, 1.21, 0.245);
    m
}

fn engine(m: &mut Mesh, s: f32) {
    oval(m, v(1.17 * s, 2.38, 4.), v(0.71, 0.115, 0.85), STEEL);
    let ring = |z, r| (v(1.71 * s, 2.59, z), r, r);
    skin(
        m,
        (Vec3::X, Vec3::Y),
        1.,
        &[
            ring(2.84, 0.46),
            ring(2.91, 0.53),
            ring(3.15, 0.56),
            ring(3.87, 0.55),
            ring(4.48, 0.48),
            ring(4.95, 0.365),
        ],
        PEARL,
    );
    for (z, r) in [(2.84, 0.46), (4.95, 0.36)] {
        let p = v(1.71 * s, 2.59, z);
        m.add_cylinder(p, Vec3::Z, r, 0.13, 32, SILVER, Metal);
        m.add_cylinder(p, Vec3::Z, r * 0.87, 0.14, 32, DARK, Metal);
        m.add_cylinder(p, Vec3::Z, r * 0.21, 0.22, 16, SILVER, Metal);
    }
}

fn gear(m: &mut Mesh, x: f32, z: f32, top: f32, r: f32) {
    let axle = v(x, r, z);
    rod(m, axle, v(x, top, z), 0.078, STEEL);
    rod(m, axle + Vec3::Y * 0.24, v(x, top, z + 0.48), 0.045, STEEL);
    for s in [-1., 1.] {
        wheel(m, axle + Vec3::X * (s * r * 0.5), r);
    }
}
