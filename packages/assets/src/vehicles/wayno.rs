//! WayNo electric hatchback. Road origin between the axles.
use crate::aircraft::helicopter::sections::*;
use crate::prelude::*;

pub const LIDAR_OFFSET: Vec3 = v(0., 1.77, 0.2);
const TEAL: Finish = ([0.015, 0.59, 0.55], CarPaint);

pub fn body_mesh() -> Mesh {
    let mut m = Mesh::default();
    hull(
        &mut m,
        0.53,
        &[
            [-2.2, 0.6, 0.51, 0.14],
            [-2.17, 0.602, 0.73, 0.26],
            [-2.07, 0.61, 0.86, 0.33],
            [-1.87, 0.62, 0.927, 0.38],
            [-1.53, 0.63, 0.96, 0.41],
            [-1.13, 0.635, 0.949, 0.43],
            [-0.77, 0.64, 0.934, 0.44],
            [0., 0.64, 0.93, 0.44],
            [0.8, 0.642, 0.945, 0.45],
            [1.34, 0.65, 0.96, 0.46],
            [1.77, 0.66, 0.946, 0.47],
            [2., 0.67, 0.9, 0.45],
            [2.14, 0.67, 0.78, 0.37],
            [2.2, 0.67, 0.59, 0.26],
        ],
        PEARL,
    );
    hull(
        &mut m,
        0.61,
        &[
            [-1.47, 0.965, 0.71, 0.06],
            [-1.28, 1., 0.82, 0.13],
            [-1., 1.06, 0.855, 0.232],
            [-0.64, 1.15, 0.869, 0.341],
            [-0.37, 1.2, 0.86, 0.39],
            [0., 1.21, 0.854, 0.416],
            [0.66, 1.21, 0.86, 0.42],
            [1.21, 1.2, 0.868, 0.405],
            [1.53, 1.17, 0.85, 0.365],
            [1.83, 1.11, 0.81, 0.275],
            [2.06, 1., 0.73, 0.11],
        ],
        TINT,
    );
    oval(&mut m, v(0., 1.571, 0.54), v(0.755, 0.097, 1.115), PEARL);
    for s in [-1., 1.] {
        let side = |x: f32, y, z| v(s * x, y, z);
        for z in [-1.38, 1.39] {
            wheel(&mut m, side(0.902, 0.344, z), 0.344);
            oval(&mut m, side(0.913, 0.889, z), v(0.127, 0.113, 0.177), PEARL);
            oval(&mut m, side(0.966, 0.9, z), v(0.096, 0.069, 0.147), TINT);
            oval(&mut m, side(1.054, 0.9, z), v(0.014, 0.03, 0.037), TEAL);
        }
        let rail = [
            side(0.8, 1.04, -1.32),
            side(0.73, 1.42, -0.66),
            side(0.66, 1.56, -0.26),
            side(0.66, 1.57, 0.58),
            side(0.7, 1.51, 1.34),
            side(0.8, 1.08, 1.97),
        ];
        for pair in rail.windows(2) {
            rod(&mut m, pair[0], pair[1], 0.054, PEARL);
        }
        rod(
            &mut m,
            side(0.874, 1., 0.24),
            side(0.763, 1.52, 0.24),
            0.051,
            BLACK,
        );
        for z in [-0.11, 0.82] {
            rod(
                &mut m,
                side(0.9, 0.928, z),
                side(0.9, 0.928, z + 0.158),
                0.024,
                STEEL,
            );
        }
        let band = [
            side(0.56, 0.746, -2.19),
            side(0.855, 0.746, -2.07),
            side(0.956, 0.746, -1.53),
            side(0.935, 0.746, -0.77),
            side(0.932, 0.746, 0.),
            side(0.958, 0.746, 1.34),
            side(0.943, 0.746, 1.77),
            side(0.899, 0.746, 2.),
            side(0.59, 0.746, 2.2),
        ];
        for pair in band.windows(2) {
            rod(&mut m, pair[0], pair[1], 0.036, TEAL);
        }
        oval(
            &mut m,
            side(0.615, 0.827, -2.103),
            v(0.206, 0.085, 0.083),
            TINT,
        );
        oval(
            &mut m,
            side(0.61, 0.84, -2.144),
            v(0.162, 0.042, 0.058),
            ([0.86, 0.97, 1.], Glow),
        );
        oval(
            &mut m,
            side(0.64, 0.898, 2.126),
            v(0.188, 0.066, 0.066),
            ([1., 0.037, 0.022], Glow),
        );
    }
    for z in [-2.19, 2.2] {
        rod(&mut m, v(-0.59, 0.746, z), v(0.59, 0.746, z), 0.036, TEAL);
    }
    oval(&mut m, v(0., 0.46, -2.17), v(0.537, 0.074, 0.057), BLACK);
    rod(&mut m, v(0., 1.61, 0.2), LIDAR_OFFSET, 0.18, BLACK);
    m
}

/// Scanner rotates around local Y.
pub fn lidar_mesh() -> Mesh {
    let mut m = Mesh::default();
    let ring = |y, r| (v(0., y, 0.), r, r);
    let axes = (Vec3::X, Vec3::Z);
    skin(
        &mut m,
        axes,
        1.,
        &[ring(-0.137, 0.185), ring(-0.107, 0.26), ring(-0.07, 0.27)],
        TEAL,
    );
    skin(
        &mut m,
        axes,
        1.,
        &[ring(-0.07, 0.27), ring(0.041, 0.265)],
        TINT,
    );
    skin(
        &mut m,
        axes,
        1.,
        &[
            ring(0.041, 0.265),
            ring(0.08, 0.247),
            ring(0.119, 0.19),
            ring(0.143, 0.11),
            ring(0.15, 0.038),
        ],
        PEARL,
    );
    oval(
        &mut m,
        v(0., -0.014, -0.265),
        v(0.043, 0.029, 0.012),
        ([0.02, 1., 0.82], Glow),
    );
    m
}
