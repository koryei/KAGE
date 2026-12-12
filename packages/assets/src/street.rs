use crate::prelude::*;

pub fn dress(
    m: &mut Mesh,
    solids: &mut Vec<Bounds>,
    at: impl Fn(f32, f32, f32) -> Vec3,
    size: impl Fn(f32, f32, f32) -> Vec3,
    cross: bool,
) {
    let red = [0.72, 0.055, 0.025];
    let iron = [0.09, 0.105, 0.11];
    let start = m.vertices.len();
    m.add_box(at(9.35, 2.96, 11.9), size(0.19, 5.6, 0.19), iron, Metal);
    solids.push(bounds(m, start));
    m.add_box(at(6.68, 5.67, 11.9), size(5.54, 0.14, 0.14), iron, Metal);
    m.add_box(at(4.15, 5.05, 11.9), size(0.51, 1.41, 0.37), DARK, Metal);
    for j in 0..3 {
        let y = 5.49 - j as f32 * 0.44;
        let on = if cross { j == 0 } else { j == 2 };
        m.add_cylinder(
            at(4.15, y, 11.69),
            (at(0., 0., 1.) - at(0., 0., 0.)).normalize(),
            0.165,
            0.09,
            8,
            if on {
                if cross {
                    red
                } else {
                    [0.018, 0.55, 0.27]
                }
            } else {
                iron
            },
            if on { Glow } else { Glass },
        );
        m.add_box(
            at(4.15, y + 0.18, 11.59),
            size(0.4, 0.045, 0.28),
            DARK,
            Metal,
        );
    }
    for z in [20., 56.] {
        m.add_box(at(8.12, 0.119, z), size(0.251, 0.135, 5.6), red, Matte);
        m.add_box(at(7.23, 0.026, z), size(0.5, 0.009, 0.96), DARK, Metal);
        for i in -3..=3 {
            m.add_box(
                at(7.23, 0.033, z + i as f32 * 0.124),
                size(0.48, 0.006, 0.049),
                iron,
                Metal,
            );
        }
        m.add_box(
            at(5.36, 0.022, z + 3.),
            size(1.35, 0.004, 3.42),
            [0.058, 0.062, 0.072],
            Asphalt,
        );
    }
    let cover = at(2.54, 0.026, 32.);
    m.add_cylinder(cover, Vec3::Y, 0.49, 0.01, 16, DARK, Metal);
    m.add_cylinder(
        cover + Vec3::Y * 0.008,
        Vec3::Y,
        0.41,
        0.009,
        16,
        iron,
        Metal,
    );
    for i in -2..=2 {
        m.add_box(
            at(2.54 + i as f32 * 0.11, 0.04, 32.),
            size(0.036, 0.005, 0.55),
            DARK,
            Metal,
        );
    }
    for z in [26., 80.] {
        let start = m.vertices.len();
        for (y, r, h) in [(0.58, 0.145, 0.84), (0.94, 0.19, 0.09), (1.05, 0.125, 0.15)] {
            m.add_cylinder(at(9., y, z), Vec3::Y, r, h, 8, red, Metal);
        }
        m.add_cylinder(
            at(9., 0.71, z),
            (at(1., 0., 0.) - at(0., 0., 0.)).normalize(),
            0.091,
            0.52,
            8,
            red,
            Metal,
        );
        solids.push(bounds(m, start));
        let start = m.vertices.len();
        m.add_box(
            at(9., 0.69, z + 5.),
            size(0.68, 0.92, 0.81),
            [0.045, 0.17, 0.14],
            Matte,
        );
        m.add_box(at(9., 1.17, z + 5.), size(0.75, 0.11, 0.89), iron, Matte);
        for d in [-0.29, 0.29] {
            m.add_cylinder(
                at(9.21, 0.29, z + 5. + d),
                (at(0., 0., 1.) - at(0., 0., 0.)).normalize(),
                0.13,
                0.1,
                8,
                DARK,
                Matte,
            );
        }
        solids.push(bounds(m, start));
    }
    for z in [17., 35., 53., 71., 89.] {
        m.add_box(
            at(10., 0.16, z),
            size(1.64, 0.02, 2.18),
            [0.13, 0.077, 0.042],
            Matte,
        );
        for j in 0..22 {
            let angle = j as f32 * 2.4;
            let (a, b) = angle.sin_cos();
            let dir = v(a, 0., b);
            let root = at(10., 0.17, z) + dir * 0.28;
            let edge = v(b, 0., -a) * 0.12;
            let tip =
                root + dir * (0.23 + 0.22 * a.abs()) + Vec3::Y * (0.46 + 0.24 * (angle * 3.).cos());
            let c = [0.12, 0.23 + 0.12 * b, 0.041];
            m.push_triangle(root - edge, root + edge, tip, c, Foliage);
            m.push_triangle(root + edge, root - edge, tip, c, Foliage);
        }
    }
}
