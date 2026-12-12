use super::*;

const STONE: [f32; 3] = [0.62, 0.56, 0.48];
const WHITE: [f32; 3] = [0.94, 0.89, 0.76];

fn random(seed: &mut u32) -> f32 {
    *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
    (*seed >> 8) as f32 / 16777216.
}

pub fn city_mesh() -> Mesh {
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
                    palm(&mut m, at(10., 0.16, z), &mut seed);
                    if i % 2 == 0 {
                        m.add_box(at(9., 2.96, z + 6.), axis(0.14, 5.6, 0.14), DARK, Metal);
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
                    m.add_cylinder(at(8.7, 0.59, z), Vec3::Y, 0.105, 0.86, 10, DARK, Metal);
                }
                for z in [29., 65.] {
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
                    m.add_box(at(mid, h * 0.35, z), axis(depth, h * 0.7, w), wall, Facade);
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
                    m.add_box(
                        at(x - 0.1, 1.78, z),
                        axis(0.24, 3., w - 1.),
                        [0.09, 0.21, 0.25],
                        Glass,
                    );
                    m.add_box(at(x - 0.55, 3.53, z), axis(1.6, 0.26, w), WHITE, Matte);
                    for j in -2..=2 {
                        m.add_box(
                            at(x - 0.21, 1.8, z + j as f32 * (w - 1.) * 0.25),
                            axis(0.23, 3.3, 0.26),
                            STONE,
                            Matte,
                        );
                    }
                }
            }
        }
    }
    m
}

fn palm(m: &mut Mesh, base: Vec3, seed: &mut u32) {
    let height = 5. + 3. * random(seed);
    let phase = TAU * random(seed);
    let lean = v(phase.cos(), 0., phase.sin()) * 0.73;
    let center = |t: f32| base + Vec3::Y * (height * t) + lean * (t * t);
    let rings: Vec<Vec<Vec3>> = (0..5)
        .map(|i| {
            let t = i as f32 * 0.25;
            (0..7)
                .map(|j| {
                    let (a, b) = (TAU * j as f32 / 7.).sin_cos();
                    center(t) + v(a, 0., b) * (0.23 - 0.12 * t)
                })
                .collect()
        })
        .collect();
    m.add_loft(&rings, [0.32, 0.17, 0.085], Matte, true);
    for j in 0..11 {
        let (a, b) = (phase + j as f32 * 2.4).sin_cos();
        let reach = v(a, 0., b) * (1.65 + 0.91 * random(seed));
        let lift = 1.7 + 2. * random(seed);
        let edge = |t: f32| {
            let p = center(1.) + reach * t + Vec3::Y * (lift * t - 3. * t * t);
            let w = v(b, 0., -a) * (0.028 + 1.26 * t * (1. - t));
            (p - w, p + w)
        };
        let green = [0.075, 0.22 + 0.15 * random(seed), 0.065];
        for i in 0..4 {
            let (l, r) = edge(i as f32 * 0.25);
            let (u, w) = edge((i + 1) as f32 * 0.25);
            m.push_quad(l, r, w, u, green, Foliage);
            m.push_quad(u, w, r, l, green, Foliage);
        }
    }
}
