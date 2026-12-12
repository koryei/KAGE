use super::*;
fn shape(z: f32) -> (f32, f32, f32) {
    let bell = |x: f32| (-x * x).exp();
    let f = bell((z.abs() - 1.32) / 0.57);
    let nose = (-z - 1.22).max(0.);
    let tail = (z - 1.66).max(0.);
    let w = 0.919 + 0.09 * f - 0.116 * nose.powi(3) - 0.19 * tail * tail;
    let h = 0.734 + 0.04 * z - 0.212 * nose * nose + 0.016 * bell(z / 0.85);
    (w, h, h + 0.137 * f + 0.018 - 0.04 * z * f)
}
fn channel(z: f32) -> f32 {
    ((z + 0.16) / 0.87).clamp(0., 1.).powi(2) * ((0.85 - z) / 0.14).clamp(0., 1.)
}
fn side(z: f32, b: f32) -> Vec<Vec3> {
    let (w, h, t) = shape(z);
    let d = channel(z);
    let y = |u: f32| b + (t - b) * u;
    let a = if b > 0.18 { 0.015 } else { 0.065 };
    [
        (w - a, b),
        (w - a * 0.46, y(0.08)),
        (w - 0.013, y(0.18)),
        (w - 0.016 - 0.072 * d, y(0.32)),
        (w - 0.009 - 0.108 * d, y(0.65)),
        (w + 0.004, y(0.78)),
        (w, y(0.86)),
        (w - 0.017, y(0.94)),
        (w - 0.052, y(0.985)),
        (w - 0.105, t),
        (w - 0.165, t - 0.008),
        (w - 0.225, h + (t - h) * 0.54),
        (0.56, h + 0.012),
        (0.42, h + 0.006),
        (0.22, h + 0.002),
    ]
    .map(|(x, y)| v(x, y, z))
    .to_vec()
}
pub(super) fn build(m: &mut Mesh) {
    let mut stations = Vec::new();
    for (lo, hi, n) in [(-2.16, -1.701, 14), (-0.939, 0.939, 48), (1.701, 2.16, 14)] {
        for i in 0..=n {
            stations.push((lo + (hi - lo) * i as f32 / n as f32, 0.153));
        }
    }
    for sign in [-1., 1.] {
        let center = sign * 1.32;
        for i in 0..=36 {
            let (sin, cos) = (TAU * i as f32 / 72.).sin_cos();
            stations.push((center + 0.38 * cos, 0.34 + 0.38 * sin));
        }
        for s in [-1., 1.] {
            let mut lip = Vec::new();
            for i in 0..=36 {
                let (sin, cos) = (TAU * i as f32 / 72.).sin_cos();
                let z = center + 0.38 * cos;
                let p = v(s * (shape(z).0 - 0.015), 0.34 + 0.38 * sin, z);
                lip.push(p);
            }
            lip.insert(
                0,
                v(s * (shape(center + 0.381).0 - 0.065), 0.153, center + 0.381),
            );
            lip.push(v(
                s * (shape(center - 0.381).0 - 0.065),
                0.153,
                center - 0.381,
            ));
            for pair in lip.windows(2) {
                let [a, b] = [pair[0], pair[1]];
                let inner = |p: Vec3| v(s * 0.611, p.y.min(0.652) - 0.003, p.z);
                for [u, w] in [[a, b], [b, a]] {
                    m.push_quad(u, w, inner(w), inner(u), VOID, Rubber);
                    m.push_triangle(inner(u), inner(w), v(s * 0.61, 0.19, center), VOID, Matte);
                }
            }
            line(m, &lip, 0.009, RED, CarPaint);
            // Fixed to the upright visually rather than spun with the alloy.
            oval(
                m,
                v(s * 0.914, 0.365, center - sign * 0.157),
                v(0.023, 0.079, 0.034),
                [0.94, 0.29, 0.014],
                Metal,
            );
        }
    }
    stations.sort_by(|a, b| a.0.total_cmp(&b.0));
    let rings: Vec<_> = stations
        .iter()
        .map(|&(z, b)| {
            let mut r = vec![v(0.596, 0.137, z), v(0.608, b.min(0.655), z)];
            r.extend(side(z, b));
            let opposite: Vec<_> = r.iter().rev().map(|p| v(-p.x, p.y, z)).collect();
            r.push(v(0., shape(z).1, z));
            r.extend(opposite);
            r
        })
        .collect();
    m.add_loft(&rings, RED, CarPaint, true);
    for s in [-1., 1.] {
        let at = |z: f32, i: usize| {
            let p = side(z, 0.153)[i];
            v(s * (p.x + 0.002), p.y, z)
        };
        let mut skirt = Vec::new();
        for z in [-0.932, -0.86, -0.45, 0.25, 0.75, 0.929] {
            let x = shape(z).0;
            let lift = 0.044 * z * z;
            skirt.push(
                [
                    (x - 0.12, 0.156),
                    (x + 0.01, 0.112 + lift),
                    (x + 0.014, 0.14 + lift),
                    (x - 0.024, 0.198 + lift),
                    (x - 0.099, 0.21),
                ]
                .map(|(x, y)| v(s * x, y, z))
                .to_vec(),
            );
        }
        m.add_loft(&skirt, DARK, Metal, false);
        for i in 0..6 {
            let z = 0.653 + i as f32 * 0.032;
            let a = at(z, 3);
            let b = at(z, 4);
            let c = at(z + 0.032, 4);
            let d = at(z + 0.032, 3);
            m.push_quad(a, b, c, d, VOID, Matte);
            m.push_quad(d, c, b, a, VOID, Matte);
        }
        line(
            m,
            &[
                at(0.14, 5),
                at(0.48, 5),
                at(0.72, 5),
                at(0.84, 4),
                at(0.84, 3),
                at(0.77, 2),
            ],
            0.012,
            RED,
            CarPaint,
        );
        let mut gap: Vec<_> = (2..=9)
            .rev()
            .map(|i| at(-0.79 + 0.014 * i as f32, i))
            .collect();
        for i in 0..=20 {
            gap.push(at(-0.74 + 0.051 * i as f32, 2));
        }
        for i in 3..=9 {
            gap.push(at(0.22 + 0.036 * i as f32, i));
        }
        line(m, &gap, 0.0036, VOID, Matte);
        oval(m, at(0.309, 6), v(0.008, 0.011, 0.069), DARK, Metal);
        for (start, end) in [(-2.03, -0.93), (1.17, 2.04)] {
            let pts: Vec<_> = (0..=24)
                .map(|i| {
                    let z = start + (end - start) * i as f32 / 24.;
                    v(s * 0.56, shape(z).1 + 0.013, z)
                })
                .collect();
            line(m, &pts, 0.0035, VOID, Matte);
            for z in [start, end] {
                let h = shape(z).1;
                line(
                    m,
                    &[
                        v(0., h + 0.001, z),
                        v(s * 0.42, h + 0.007, z),
                        v(s * 0.56, h + 0.013, z),
                    ],
                    0.0035,
                    VOID,
                    Matte,
                );
            }
        }
    }
    for i in 0..6 {
        let z = 1.43 + 0.092 * i as f32;
        m.add_box(
            v(0., shape(z).1 + 0.01, z),
            v(0.94, 0.014, 0.046),
            DARK,
            Metal,
        );
    }
}
