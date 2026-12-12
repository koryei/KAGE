use super::*;
fn radial(i: usize) -> Vec3 {
    let (a, b) = (TAU * (i % 48) as f32 / 48.).sin_cos();
    v(0., b, a)
}
// Trace from crown to bead, then back along the inside of the rim.
fn turn(m: &mut Mesh, s: f32, profile: &[(f32, f32)], c: Color, k: Material) {
    for pair in profile.windows(2) {
        let [(x, r), (y, t)] = [pair[0], pair[1]];
        for i in 0..48 {
            let point = |i, x: f32, r: f32| Vec3::X * (s * x) + radial(i) * r;
            let mut q = [
                point(i, x, r),
                point(i + 1, x, r),
                point(i + 1, y, t),
                point(i, y, t),
            ];
            if s < 0. {
                q.reverse();
            }
            m.push_quad(q[0], q[1], q[2], q[3], c, k);
        }
    }
}
pub fn wheel_mesh() -> Mesh {
    let mut m = Mesh::default();
    let r = WHEEL_RADIUS;
    m.add_cylinder(
        Vec3::ZERO,
        Vec3::X,
        0.202,
        0.112,
        48,
        [0.255, 0.252, 0.234],
        Metal,
    );
    m.add_cylinder(Vec3::ZERO, Vec3::X, 0.083, 0.144, 32, DARK, Metal);
    for s in [-1., 1.] {
        let axis = Vec3::X * s;
        turn(
            &mut m,
            s,
            &[
                (0., r),
                (0.036, r),
                (0.04, r - 0.006),
                (0.044, r),
                (0.093, r),
                (0.098, r - 0.006),
                (0.102, r),
                (0.119, 0.337),
                (0.133, 0.327),
                (0.142, 0.311),
                (0.145, 0.29),
                (0.142, 0.267),
                (0.135, 0.247),
            ],
            DARK,
            Rubber,
        );
        turn(
            &mut m,
            s,
            &[
                (0.134, 0.253),
                (0.148, 0.25),
                (0.149, 0.237),
                (0.138, 0.231),
            ],
            SILVER,
            Metal,
        );
        turn(&mut m, s, &[(0.138, 0.231), (0., 0.231)], DARK, Metal);
        for i in 0..48 {
            let n = radial(i);
            let t = Vec3::X.cross(n);
            let p = n * r + axis * 0.049;
            let d = axis * 0.042 + t * 0.017;
            m.push_quad(p, p + t * 0.005, p + t * 0.005 + d, p + d, VOID, Rubber);
            if s < 0. {
                m.push_quad(p, p + d, p + t * 0.005 + d, p + t * 0.005, VOID, Rubber);
            }
            let center = axis * 0.057 + n * (if i % 2 == 0 { 0.178 } else { 0.15 });
            let a = n * 0.006;
            let b = t * (s * 0.006);
            m.push_quad(center + a, center + b, center - a, center - b, VOID, Matte);
        }
        m.add_cylinder(axis * 0.094, axis, 0.058, 0.049, 24, TITANIUM, Metal);
        m.add_cylinder(axis * 0.12, axis, 0.029, 0.008, 16, SILVER, Metal);
        for i in 0..6 {
            let n = radial(i * 8);
            let t = axis.cross(n);
            m.add_cylinder(axis * 0.12 + n * 0.044, axis, 0.008, 0.009, 6, VOID, Metal);
            for j in [-1., 1.] {
                let rings = [
                    (0.042, 0.098, 0.009, 0.012),
                    (0.112, 0.117, 0.018, 0.011),
                    (0.23, 0.145, 0.053, 0.008),
                ]
                .map(|(r, x, spread, w)| {
                    let p = n * r + axis * x + t * (spread * j + 0.06 * r);
                    let u = t * w;
                    let h = axis * 0.009;
                    vec![p + u + h, p - u + h, p - u - h, p + u - h]
                });
                m.add_loft(
                    &rings,
                    if j < 0. { SILVER } else { [0.33, 0.35, 0.39] },
                    Metal,
                    false,
                );
            }
        }
    }
    m
}
