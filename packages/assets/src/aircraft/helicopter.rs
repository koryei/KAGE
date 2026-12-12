//! Light turbine helicopter, centred over the skids.
use crate::prelude::*;
pub(crate) mod sections;
use sections::*;

pub const ROTOR_OFFSET: Vec3 = v(0., 3.2, 0.);
pub const TAIL_ROTOR_OFFSET: Vec3 = v(0.34, 2.1, 7.8);
const SUN: Finish = ([0.98, 0.32, 0.035], CarPaint);

pub fn body_mesh() -> Mesh {
    let mut m = Mesh::default();
    hull(
        &mut m,
        0.85,
        &[
            [-2.6, 1.32, 0.14, 0.14],
            [-2.52, 1.35, 0.43, 0.36],
            [-2.3, 1.4, 0.68, 0.59],
            [-1.9, 1.45, 0.85, 0.8],
            [-1.4, 1.46, 0.94, 0.94],
            [-0.9, 1.46, 0.98, 1.],
            [-0.2, 1.46, 1., 1.02],
            [0.7, 1.46, 0.99, 1.],
            [1.3, 1.48, 0.91, 0.94],
            [1.8, 1.53, 0.75, 0.78],
            [2.3, 1.63, 0.53, 0.56],
            [2.8, 1.72, 0.33, 0.32],
            [4., 1.81, 0.25, 0.25],
            [6., 1.95, 0.17, 0.18],
            [7.8, 2.1, 0.11, 0.13],
            [8., 2.12, 0.07, 0.08],
        ],
        SUN,
    );
    // Follow the cabin skin so the windscreen wraps around the nose.
    for face in m.vertices.as_chunks_mut::<3>().0.iter_mut() {
        let p = face
            .iter()
            .map(|q| Vec3::from_array(q.position))
            .sum::<Vec3>()
            / 3.;
        let x = p.x.abs();
        if p.z < 1.3
            && p.y < 2.32
            && p.y > 1.15
            && ((p.z < -1.4 && x > 0.055) || (x > 0.66 && (p.z + 0.2).abs() > 0.09))
        {
            for q in face {
                q.color = TINT.0;
                q.material = Glass.id();
            }
        }
    }
    oval(&mut m, v(0., 2.39, 0.48), v(0.67, 0.4, 1.47), SUN);
    rod(&mut m, v(0., 2.56, 0.), ROTOR_OFFSET, 0.1, STEEL);
    rod(&mut m, v(0., 2.1, 7.8), TAIL_ROTOR_OFFSET, 0.08, STEEL);
    skin(
        &mut m,
        (Vec3::X, Vec3::Z),
        1.,
        &[
            (v(0., 1.25, 8.), 0.04, 0.19),
            (v(0., 2., 7.68), 0.12, 0.65),
            (v(0., 2.7, 7.91), 0.08, 0.45),
            (v(0., 3.32, 8.16), 0.04, 0.23),
        ],
        SUN,
    );
    for s in [-1., 1.] {
        oval(&mut m, v(0.71 * s, 1.95, 6.44), v(0.87, 0.066, 0.36), SUN);
        rod(
            &mut m,
            v(0.38 * s, 2.5, 1.1),
            v(0.38 * s, 2.5, 1.95),
            0.15,
            STEEL,
        );
        rod(
            &mut m,
            v(0.38 * s, 2.5, 1.94),
            v(0.38 * s, 2.5, 1.97),
            0.123,
            BLACK,
        );
        let x = s * 1.12;
        rod(&mut m, v(x, 0.065, -1.72), v(x, 0.065, 1.8), 0.065, BLACK);
        rod(&mut m, v(x, 0.065, -1.72), v(x, 0.28, -2.18), 0.065, BLACK);
        for z in [-1., 1.] {
            rod(&mut m, v(x, 0.07, z), v(0.54 * s, 0.86, z), 0.06, STEEL);
        }
        for z in [-1.4, -0.2, 1.3] {
            let w = if z == -0.2 { 1. } else { 0.93 };
            let pts = [
                v(0.66 * s, 0.76, z),
                v(w * s, 1.37, z),
                v(w * s, 1.7, z),
                v(0.59 * s, 2.27, z),
            ];
            for pair in pts.windows(2) {
                rod(&mut m, pair[0], pair[1], 0.042, SUN);
            }
        }
        for z in [-0.48, 0.62] {
            rod(&mut m, v(s, 1.14, z), v(s, 1.14, z + 0.21), 0.026, STEEL);
        }
    }
    oval(
        &mut m,
        v(0., 3.34, 8.16),
        v(0.06, 0.05, 0.09),
        ([1., 0.04, 0.01], Glow),
    );
    m
}

fn blades(axis: Vec3, radial: Vec3, radius: f32, chord: f32) -> Mesh {
    let mut m = Mesh::default();
    rod(
        &mut m,
        -axis * chord * 0.6,
        axis * chord * 0.6,
        chord,
        STEEL,
    );
    for dir in [radial, -radial, Vec3::Z, -Vec3::Z] {
        let across = axis.cross(dir);
        let section = |t: f32, w: f32, sweep: f32| {
            (
                dir * (radius * t) + across * (sweep * chord),
                chord * w,
                chord * 0.11,
            )
        };
        skin(
            &mut m,
            (across, axis),
            0.8,
            &[
                section(0.04, 0.24, 0.),
                section(0.17, 0.49, 0.),
                section(0.42, 0.55, 0.),
                section(0.86, 0.46, 0.15),
                section(0.96, 0.4, 0.44),
            ],
            (DARK, Metal),
        );
        skin(
            &mut m,
            (across, axis),
            0.8,
            &[section(0.96, 0.4, 0.44), section(1., 0.29, 0.66)],
            SUN,
        );
    }
    m
}

pub fn rotor_mesh() -> Mesh {
    blades(Vec3::Y, Vec3::X, 5., 0.26)
}
pub fn tail_rotor_mesh() -> Mesh {
    blades(Vec3::X, Vec3::Y, 0.84, 0.115)
}
