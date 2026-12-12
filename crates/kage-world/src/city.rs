use super::*;

const STONE: [f32; 3] = [0.62, 0.56, 0.48];
const WHITE: [f32; 3] = [0.94, 0.89, 0.76];

fn random(seed: &mut u32) -> f32 {
    *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
    (*seed >> 8) as f32 / 16777216.
}

mod palm;
use palm::palm;

pub fn city_mesh() -> Mesh {
    build().0
}

type Bounds = (Vec3, Vec3);

pub fn city_colliders() -> Vec<(Vec3, Vec3)> {
    build().1
}

// Measure only the solid parts, excluding crowns and overhead fixtures.
fn bounds(mesh: &Mesh, start: usize) -> Bounds {
    let vertices = &mesh.vertices[start..];
    let first = Vec3::from_array(vertices[0].position);
    vertices.iter().fold((first, first), |(lo, hi), vertex| {
        let p = Vec3::from_array(vertex.position);
        (lo.min(p), hi.max(p))
    })
}

fn build() -> (Mesh, Vec<Bounds>) {
    let mut solids = Vec::new();
    let mut m = Mesh::default();
    let mut seed = 93;
    m.add_box(
        v(0., -0.1, 0.),
        v(700., 0.2, 700.),
        [0.65, 0.59, 0.37],
        Matte,
    );
    m.add_box(
        v(0., 0.01, 0.),
        v(16., 0.02, 700.),
        [0.084, 0.087, 0.099],
        Asphalt,
    );
    for side in [-1., 1.] {
        m.add_box(
            v(side * 179., 0.01, 0.),
            v(342., 0.02, 16.),
            [0.084, 0.087, 0.099],
            Asphalt,
        );
    }
    for (x, z, w, l) in [(4., -5., 2., 3.), (-5., 2., 3., 1.2), (5., 14., 1., 4.)] {
        m.add_box(
            v(x, 0.021, z),
            v(w, 0.006, l),
            [0.033, 0.039, 0.052],
            Asphalt,
        );
    }
    for swap in [false, true] {
        let axis = |x, y, z| if swap { v(z, y, x) } else { v(x, y, z) };
        for along in [-1., 1.] {
            let stripe = |m: &mut Mesh, x, z, w, l, color| {
                m.add_box(axis(x, 0.035, along * z), axis(w, 0.01, l), color, Matte);
            };
            for i in 0..42 {
                stripe(
                    &mut m,
                    0.,
                    16. + 8. * i as f32,
                    0.17,
                    4.,
                    [0.99, 0.68, 0.22],
                );
            }
            for i in -7..=7 {
                stripe(&mut m, i as f32, 10., 0.58, 3., WHITE);
            }
            for side in [-1., 1.] {
                let at = |x, y, z| axis(side * x, y, along * z);
                stripe(&mut m, side * 7.55, 181., 0.16, 338., WHITE);
                let start = if swap { 13. } else { 8. };
                m.add_box(
                    at(10.5, 0.08, (350. + start) * 0.5),
                    axis(5., 0.16, 350. - start),
                    STONE,
                    Paving,
                );
                m.add_box(
                    at(8.12, 0.09, 179.12),
                    axis(0.24, 0.18, 341.76),
                    WHITE,
                    Paving,
                );
                for i in 0..19 {
                    let z = 17. + 18. * i as f32;
                    solids.push(palm(&mut m, at(10., 0.16, z), &mut seed));
                    if i % 2 == 0 {
                        let start = m.vertices.len();
                        m.add_box(at(9., 2.96, z + 6.), axis(0.14, 5.6, 0.14), DARK, Metal);
                        solids.push(bounds(&m, start));
                        m.add_box(at(8.65, 5.8, z + 6.), axis(0.98, 0.14, 0.33), DARK, Metal);
                        m.add_box(
                            at(8.42, 5.71, z + 6.),
                            axis(0.51, 0.06, 0.27),
                            [1., 0.79, 0.44],
                            Glow,
                        );
                    }
                }
                for z in [9., 11., 13.] {
                    let start = m.vertices.len();
                    m.add_cylinder(at(8.7, 0.59, z), Vec3::Y, 0.105, 0.86, 10, DARK, Metal);
                    solids.push(bounds(&m, start));
                }
                for z in [29., 65.] {
                    let start = m.vertices.len();
                    m.add_box(
                        at(11., 0.62, z),
                        axis(0.65, 0.1, 2.),
                        [0.42, 0.19, 0.08],
                        Matte,
                    );
                    m.add_box(
                        at(11.3, 0.87, z),
                        axis(0.1, 0.48, 2.),
                        [0.42, 0.19, 0.08],
                        Matte,
                    );
                    for d in [-0.76, 0.76] {
                        m.add_box(at(11., 0.38, z + d), axis(0.45, 0.44, 0.1), DARK, Metal);
                    }
                    solids.push(bounds(&m, start));
                }
                for i in 0..13 {
                    // Stagger the two rows to keep the corner lots separate.
                    let z = 26. + 24. * i as f32 + if swap { 24. } else { 0. };
                    let w = 15. + 8. * random(&mut seed);
                    let depth = 12. + 10. * random(&mut seed);
                    let h = 8. + 58. * random(&mut seed).powi(2);
                    let x = 14. + 3. * random(&mut seed);
                    let wall = [
                        [0.84, 0.57, 0.43],
                        [0.72, 0.69, 0.61],
                        [0.86, 0.74, 0.53],
                        [0.5, 0.62, 0.61],
                        [0.68, 0.45, 0.39],
                    ][(random(&mut seed) * 5.) as usize];
                    let mid = x + depth * 0.5;
                    let start = m.vertices.len();
                    m.add_box(
                        at(mid + 0.35, 1.9, z),
                        axis(depth - 0.7, 3.8, w),
                        DARK,
                        Matte,
                    );
                    let upper = h * 0.7 - 3.8;
                    m.add_box(
                        at(mid, 3.8 + upper * 0.5, z),
                        axis(depth, upper, w),
                        wall,
                        Facade,
                    );
                    m.add_box(
                        at(mid, h * 0.7, z),
                        axis(depth + 0.5, 0.33, w + 0.5),
                        WHITE,
                        Matte,
                    );
                    m.add_box(
                        at(mid, h * 0.85, z),
                        axis(depth - 3., h * 0.3, w - 3.),
                        wall,
                        Facade,
                    );
                    m.add_box(at(mid, h, z), axis(depth - 2., 0.34, w - 2.), STONE, Matte);
                    m.add_box(at(mid, h + 0.93, z), axis(5., 1.8, 4.), STONE, Metal);
                    solids.push(bounds(&m, start));
                    for d in [-3., 3.] {
                        m.add_box(
                            at(mid + d, h + 0.8, z + d),
                            axis(1.1, 1.4, 1.6),
                            DARK,
                            Metal,
                        );
                        m.add_box(
                            at(mid + d, h + 1.6, z + d),
                            axis(1.4, 0.2, 1.9),
                            SILVER,
                            Metal,
                        );
                    }
                    m.add_box(
                        at(mid, 3.85, z),
                        axis(depth + 0.6, 0.24, w + 0.3),
                        WHITE,
                        Matte,
                    );
                    for y in (9..(h * 0.7) as usize).step_by(7) {
                        m.add_box(at(x, y as f32, z), axis(0.6, 0.18, w), STONE, Matte);
                    }
                    let fabric = [
                        [0.68, 0.12, 0.08],
                        [0.04, 0.38, 0.36],
                        [0.92, 0.52, 0.12],
                        [0.15, 0.23, 0.48],
                    ][i % 4];
                    m.add_box(
                        at(x + 0.62, 1.5, z),
                        axis(0.18, 2.6, w - 0.6),
                        [0.06, 0.16, 0.2],
                        Glass,
                    );
                    for j in -3..=3 {
                        let offset = j as f32 * (w - 0.6) / 6.;
                        if j != 0 {
                            m.add_box(
                                at(x + 0.5, 1.5, z + offset),
                                axis(0.2, 2.7, 0.14),
                                SILVER,
                                Metal,
                            );
                        }
                    }
                    for y in [0.24, 2.8] {
                        m.add_box(at(x + 0.5, y, z), axis(0.2, 0.14, w), SILVER, Metal);
                    }
                    m.add_box(at(x + 0.38, 1.36, z), axis(0.2, 2.4, 1.6), SILVER, Metal);
                    m.add_box(
                        at(x + 0.26, 1.4, z),
                        axis(0.08, 2.1, 1.38),
                        [0.1, 0.24, 0.29],
                        Glass,
                    );
                    m.add_box(
                        at(x + 0.17, 1.2, z + 0.53),
                        axis(0.12, 0.55, 0.06),
                        DARK,
                        Metal,
                    );
                    m.add_box(at(x - 0.25, 2.94, z), axis(1.9, 0.16, w), fabric, Matte);
                    m.add_box(at(x - 1.15, 2.8, z), axis(0.12, 0.28, w), fabric, Matte);
                    m.add_box(at(x, 3.38, z), axis(1.5, 0.62, 5.), DARK, Metal);
                    m.add_box(at(x - 0.76, 3.38, z), axis(0.06, 0.48, 4.8), WHITE, Matte);
                }
            }
        }
    }
    (m, solids)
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
