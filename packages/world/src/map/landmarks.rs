use super::{land::contact, HELIPAD, JET_PARKING};
use glam::{vec3 as v, Vec3};
use kage_assets::{bounds, Bounds, DARK, SILVER, STONE, WHITE};
use kage_core::mesh::{Material::*, Mesh};

const RED: [f32; 3] = [0.78, 0.085, 0.028];

pub(super) fn build(m: &mut Mesh, solids: &mut Vec<Bounds>) {
    bridge(m, solids);
    airfield(m, solids);
    houses(m, solids);
    for side in [-1., 1.] {
        let start = m.len();
        m.add_box(v(205., 0.3, 405. * side), v(0.6, 0.6, 790.), STONE, Paving);
        solids.push(bounds(m, start));
        m.add_box(v(214.9, -0.8, 404. * side), v(0.2, 1.6, 792.), STONE, Matte);
        m.add_box(v(665., -0.8, 79.9 * side), v(110., 1.6, 0.2), STONE, Matte);
    }
    for x in [610.1, 719.9] {
        m.add_box(v(x, -0.8, 0.), v(0.2, 1.6, 160.), STONE, Matte);
    }
    let start = m.len();
    for i in 0..5 {
        let color = if i % 2 == 0 { WHITE } else { RED };
        m.add_cylinder(
            v(695., 1.5 + 3. * i as f32, -46.),
            Vec3::Y,
            3.5 - i as f32 * 0.3,
            3.,
            16,
            color,
            Matte,
        );
    }
    m.add_cylinder(
        v(695., 16., -46.),
        Vec3::Y,
        2.,
        2.,
        16,
        [1., 0.83, 0.32],
        Glow,
    );
    m.add_cylinder(v(695., 17.4, -46.), Vec3::Y, 3., 0.8, 16, RED, Metal);
    solids.push(bounds(m, start));
}

fn bridge(m: &mut Mesh, solids: &mut Vec<Bounds>) {
    for x in [340., 480.] {
        for z in [-10., 10.] {
            let start = m.len();
            m.add_box(v(x, 31., z), v(5., 68., 3.6), RED, Metal);
            solids.push(bounds(m, start));
        }
        for y in [8., 34., 48., 62.] {
            m.add_box(v(x, y, 0.), v(4., 3., 20.), RED, Metal);
        }
    }
    for side in [-1., 1.] {
        let cable = |x: f32| {
            let d = (x - 410.).abs();
            let y = if d <= 70. {
                19. + 45. * (d / 70.).powi(2)
            } else {
                3. + 61. * ((200. - d) / 130.).powi(2)
            };
            v(x, y, side * 9.)
        };
        for i in 0..80 {
            let x = 210. + 5. * i as f32;
            let a = cable(x);
            let b = cable(x + 5.);
            m.add_cylinder((a + b) * 0.5, b - a, 0.34, a.distance(b), 8, RED, Metal);
            let base = contact(x, 0.).height;
            let end = contact(x + 5., 0.).height;
            let rise = a.y - base;
            m.add_box(a - Vec3::Y * rise * 0.5, v(0.13, rise, 0.13), RED, Metal);
            let z = 8.15 * side;
            let p = v(x, base, z);
            let q = v(x + 5., end, z);
            let up = Vec3::Y * 1.25;
            m.push_quad(p, q, q + up, p + up, RED, Metal);
            m.push_quad(q, p, p + up, q + up, RED, Metal);
            m.add_cylinder(
                (p + q) * 0.5 + up,
                q - p,
                0.14,
                p.distance(q),
                6,
                RED,
                Metal,
            );
            solids.push((
                v(x, base.min(end) - 0.3, z - 0.15),
                v(x + 5., base.max(end) + 1.4, z + 0.15),
            ));
            let edge = Vec3::Z * side * 8.;
            let u = v(x, base, 0.);
            let w = v(x + 5., end, 0.);
            m.push_quad(
                u + edge,
                w + edge,
                w + edge - Vec3::Y,
                u + edge - Vec3::Y,
                RED,
                Metal,
            );
            if side > 0. {
                let stripe = Vec3::Z * 0.1;
                let lift = Vec3::Y * 0.015;
                m.push_quad(
                    u - stripe + lift,
                    u + stripe + lift,
                    w + stripe + lift,
                    w - stripe + lift,
                    [1., 0.65, 0.1],
                    Matte,
                );
            }
        }
    }
}

fn houses(m: &mut Mesh, solids: &mut Vec<Bounds>) {
    let colors = [
        [0.93, 0.54, 0.49],
        [0.54, 0.81, 0.74],
        [0.94, 0.79, 0.44],
        [0.55, 0.72, 0.91],
        [0.8, 0.61, 0.84],
    ];
    for axis in [-90., 0., 90.] {
        for side in [-1., 1.] {
            for block in 0..3 {
                for i in 0..5 {
                    let z = -128. - 84. * block as f32 - 12. * i as f32;
                    let x = axis + side * 22.;
                    let y = contact(x, z).height;
                    let at = |d, h, t| v(x + side * d, y + h, z + t);
                    let color = colors[(i + block * 2) % 5];
                    let start = m.len();
                    m.add_box(at(0., 0., 0.), v(15., 2., 11.), STONE, Matte);
                    m.add_box(at(0., 4.5, 0.), v(15., 7., 11.), color, Facade);
                    m.add_box(at(0., 8., 0.), v(16., 0.45, 11.6), WHITE, Matte);
                    for h in [2.7, 5.9] {
                        for t in [-3., 3.] {
                            m.add_box(at(-7.55, h, t), v(0.3, 2.3, 3.), WHITE, Matte);
                            m.add_box(at(-7.7, h, t), v(0.1, 2., 2.7), [0.08, 0.18, 0.26], Glass);
                        }
                    }
                    m.add_box(at(-7.55, 2., 0.), v(0.2, 3., 1.6), DARK, Matte);
                    solids.push(bounds(m, start));
                }
            }
        }
    }
}

fn airfield(m: &mut Mesh, solids: &mut Vec<Bounds>) {
    for i in -19..=19 {
        let z = i as f32 * 16.;
        m.add_box(v(-420., 0.01, z), v(0.5, 0.01, 8.), WHITE, Matte);
        for x in [-439., -401.] {
            m.add_box(v(x, 0.01, z), v(0.3, 0.01, 16.), WHITE, Matte);
            m.add_box(v(x, 0.09, z), v(0.4, 0.16, 0.4), [0.5, 0.85, 1.], Glow);
        }
    }
    for z in [-80., 80.] {
        let start = m.len();
        m.add_box(v(-365., 7., z), v(48., 14., 40.), SILVER, Metal);
        m.add_box(v(-365., 14., z), v(50., 1., 42.), [0.14, 0.29, 0.42], Metal);
        m.add_box(
            v(-365., 5., z - z.signum() * 20.),
            v(40., 10., 0.4),
            DARK,
            Metal,
        );
        solids.push(bounds(m, start));
    }
    for (radius, y, color) in [(12., 0.005, WHITE), (11., 0.013, DARK)] {
        m.add_cylinder(
            HELIPAD + Vec3::Y * y,
            Vec3::Y,
            radius,
            0.008,
            64,
            color,
            Matte,
        );
    }
    for x in [-3., 3.] {
        m.add_box(HELIPAD + v(x, 0.022, 0.), v(1.5, 0.008, 11.), WHITE, Matte);
    }
    m.add_box(HELIPAD + v(0., 0.022, 0.), v(6., 0.008, 1.5), WHITE, Matte);
    let mut jet = kage_assets::aircraft::jet::mesh();
    for vertex in &mut jet.vertices {
        vertex.position = (Vec3::from_array(vertex.position) + JET_PARKING).to_array();
    }
    solids.push(bounds(&jet, 0));
    m.append(&jet);
}
