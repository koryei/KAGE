use super::*;
const TINT: Color = [0.024, 0.052, 0.077];
// Crown the screens across the centre, leaving open side windows below the seals.
fn screen(z: f32, y: f32, w: f32) -> Vec<Vec3> {
    let mut r = Vec::new();
    for i in -12..=12 {
        let u = i as f32 / 12.;
        r.push(v(w * u, y - 0.048 * u * u, z));
    }
    let lower: Vec<_> = r.iter().rev().map(|p| *p - Vec3::Y * 0.018).collect();
    r.extend(lower);
    r
}
pub(super) fn build(m: &mut Mesh) {
    let front = [
        (-1.045, 0.707, 0.763),
        (-0.927, 0.789, 0.751),
        (-0.72, 0.912, 0.703),
        (-0.46, 1.055, 0.633),
        (-0.283, 1.137, 0.594),
        (-0.21, 1.164, 0.58),
    ];
    let rear = [
        (0.413, 1.159, 0.574),
        (0.56, 1.118, 0.578),
        (0.82, 1.019, 0.558),
        (1.13, 0.904, 0.529),
        (1.42, 0.792, 0.49),
    ];
    let roof = [
        (-0.26, 1.149, 0.6),
        (-0.198, 1.176, 0.615),
        (-0.08, 1.193, 0.627),
        (0.13, 1.2, 0.632),
        (0.31, 1.191, 0.622),
        (0.445, 1.168, 0.606),
        (0.506, 1.14, 0.594),
    ];
    for (rows, k, c) in [
        (&front[..], Glass, TINT),
        (&rear[..], Glass, TINT),
        (&roof[..], CarPaint, RED),
    ] {
        let rings: Vec<_> = rows.iter().map(|&(z, y, w)| screen(z, y, w)).collect();
        m.add_loft(&rings, c, k, true);
    }
    m.add_box(v(0., 0.762, -0.525), v(1.39, 0.087, 0.243), DARK, Rubber);
    for s in [-1., 1.] {
        for rows in [&front[..], &roof[..], &rear[..]] {
            let pts: Vec<_> = rows
                .iter()
                .map(|&(z, y, w)| v(s * w, y - 0.052, z))
                .collect();
            line(m, &pts, 0.026, RED, CarPaint);
            let seal: Vec<_> = pts.iter().map(|p| *p - Vec3::Y * 0.023).collect();
            line(m, &seal, 0.012, VOID, Rubber);
        }
        line(
            m,
            &[
                v(s * 0.766, 0.731, -0.91),
                v(s * 0.787, 0.763, -0.23),
                v(s * 0.8, 0.789, 0.52),
                v(s * 0.77, 0.84, 0.95),
            ],
            0.017,
            DARK,
            Metal,
        );
        let buttress = [
            (0.345, 0.61, 1.144, 0.772, 0.767),
            (0.47, 0.598, 1.118, 0.799, 0.782),
            (0.79, 0.567, 0.986, 0.827, 0.793),
            (1.145, 0.535, 0.866, 0.795, 0.78),
            (1.425, 0.499, 0.766, 0.721, 0.753),
        ]
        .map(|(z, x, y, w, b)| {
            vec![
                v(s * x, y, z),
                v(s * (x + 0.065), y - 0.021, z),
                v(s * w, b, z),
                v(s * (w - 0.04), b - 0.063, z),
                v(s * (x - 0.023), b - 0.055, z),
            ]
        });
        m.add_loft(&buttress, RED, CarPaint, true);
        rod(
            m,
            v(s * 0.615, 1.102, 0.348),
            v(s * 0.789, 0.772, 0.382),
            0.032,
            DARK,
            Metal,
        );
        let seat = v(s * 0.351, 0.865, 0.224);
        oval(m, seat, v(0.222, 0.245, 0.087), DARK, Rubber);
        oval(
            m,
            seat + Vec3::Y * 0.155,
            v(0.122, 0.103, 0.078),
            [0.115, 0.045, 0.03],
            Rubber,
        );
        for j in [-1., 1.] {
            oval(
                m,
                seat + v(j * 0.162, -0.022, -0.054),
                v(0.055, 0.16, 0.071),
                [0.22, 0.022, 0.016],
                Rubber,
            );
        }
        rod(
            m,
            v(s * 0.775, 0.76, -0.609),
            v(s * 0.983, 0.879, -0.535),
            0.022,
            DARK,
            Metal,
        );
        oval(
            m,
            v(s * 1.024, 0.888, -0.549),
            v(0.119, 0.056, 0.077),
            RED,
            CarPaint,
        );
        oval(
            m,
            v(s * 1.024, 0.884, -0.502),
            v(0.104, 0.045, 0.036),
            DARK,
            Metal,
        );
        oval(
            m,
            v(s * 1.024, 0.885, -0.495),
            v(0.093, 0.037, 0.034),
            SILVER,
            Glass,
        );
    }
    let hub = v(-0.35, 0.842, -0.315);
    let rim: Vec<_> = (0..=24)
        .map(|i| {
            let (a, b) = (TAU * i as f32 / 24.).sin_cos();
            hub + v(0.143 * a, 0.132 * b, -0.04 * b)
        })
        .collect();
    line(m, &rim, 0.014, VOID, Rubber);
    for i in [6, 12, 18] {
        rod(m, hub, rim[i], 0.013, TITANIUM, Metal);
    }
    oval(m, hub, v(0.058, 0.043, 0.033), DARK, Rubber);
}
