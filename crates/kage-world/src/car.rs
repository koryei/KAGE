use super::*;

const RED: [f32; 3] = [0.68, 0.012, 0.018];
pub const WHEEL_RADIUS: f32 = 0.34;
pub const WHEEL_OFFSETS: [Vec3; 4] = [
    v(-0.83, 0.34, -1.32),
    v(0.83, 0.34, -1.32),
    v(-0.83, 0.34, 1.32),
    v(0.83, 0.34, 1.32),
];

// Rounded rectangle with shoulders narrowing towards the roof.
fn section(z: f32, width: f32, bottom: f32, top: f32, taper: f32) -> Vec<Vec3> {
    (0..32)
        .map(|i| {
            let (s, c) = (TAU * i as f32 / 32.).sin_cos();
            let t = 0.5 + 0.5 * s.signum() * s.abs().sqrt();
            let x = width * c.signum() * c.abs().sqrt() * (1. - taper * t * t);
            v(x, bottom + t * (top - bottom), z)
        })
        .collect()
}

pub fn car_body_mesh() -> Mesh {
    let mut m = Mesh::default();
    let mut hull = Vec::new();
    // Lift the sill over each tyre, leaving clearance for the tread.
    for (z, w, h) in [
        (-2.21, 0.69, 0.37),
        (-2.13, 0.84, 0.46),
        (-1.95, 0.92, 0.56),
        (-1.72, 0.96, 0.69),
        (-1.70, 0.96, 0.71),
        (-1.64, 0.96, 0.75),
        (-1.54, 0.97, 0.78),
        (-1.42, 0.97, 0.80),
        (-1.32, 0.97, 0.81),
        (-1.19, 0.96, 0.80),
        (-1.06, 0.95, 0.77),
        (-0.98, 0.94, 0.75),
        (-0.94, 0.94, 0.74),
        (-0.92, 0.94, 0.74),
        (-0.6, 0.91, 0.72),
        (0., 0.9, 0.71),
        (0.52, 0.94, 0.75),
        (0.92, 0.99, 0.81),
        (0.94, 0.99, 0.82),
        (1., 0.99, 0.83),
        (1.13, 1., 0.84),
        (1.32, 1., 0.85),
        (1.51, 1., 0.84),
        (1.64, 0.99, 0.82),
        (1.70, 0.99, 0.81),
        (1.72, 0.99, 0.81),
        (2.05, 0.96, 0.78),
        (2.18, 0.91, 0.76),
    ] {
        let d = f32::abs(z) - 1.32;
        let base = if d.abs() < 0.39 {
            0.34 + (0.39 * 0.39 - d * d).sqrt()
        } else {
            0.15
        };
        hull.push(section(z, w, base, h, 0.09));
    }
    m.add_loft(&hull, RED, CarPaint, true);
    let glass: Vec<_> = [
        (-1.02, 0.71, 0.76),
        (-0.78, 0.76, 0.86),
        (-0.3, 0.76, 1.09),
        (-0.12, 0.75, 1.15),
        (0.25, 0.74, 1.16),
        (0.48, 0.72, 1.13),
        (0.96, 0.65, 0.98),
        (1.48, 0.49, 0.84),
    ]
    .into_iter()
    .map(|(z, w, h)| section(z, w, 0.66, h, 0.28))
    .collect();
    m.add_loft(&glass, [0.035, 0.073, 0.105], Glass, true);
    m.add_box(v(0., 0.14, -2.), v(1.8, 0.07, 0.49), DARK, Rubber);
    m.add_box(v(0., 0.26, -2.21), v(1.12, 0.13, 0.03), DARK, Matte);
    m.add_box(v(0., 0.18, 2.), v(1.78, 0.15, 0.43), DARK, Metal);
    m.add_box(v(0., 0.56, 2.18), v(1.69, 0.27, 0.04), DARK, Matte);
    m.add_box(v(0., 1.01, 1.98), v(1.97, 0.055, 0.24), RED, CarPaint);
    for s in [-1., 1.] {
        m.add_box(v(s * 0.62, 0.87, 1.98), v(0.046, 0.26, 0.13), DARK, Metal);
        m.add_box(v(s * 0.84, 0.79, -0.55), v(0.29, 0.056, 0.07), DARK, Metal);
        m.add_box(
            v(s * 0.99, 0.815, -0.56),
            v(0.18, 0.11, 0.15),
            RED,
            CarPaint,
        );
        m.add_box(
            v(s * 0.65, 0.42, -2.128),
            v(0.32, 0.078, 0.125),
            [1., 0.91, 0.72],
            Glow,
        );
        m.add_box(v(s * 0.91, 0.16, 0.), v(0.11, 0.09, 1.82), DARK, Rubber);
        let scoop = [
            (0.14, 0.906, 0.36, 0.49),
            (0.75, 0.967, 0.265, 0.62),
            (0.83, 0.974, 0.27, 0.61),
        ]
        .map(|(z, x, b, t)| {
            section(z, 0.033, b, t, 0.)
                .into_iter()
                .map(|p| p + Vec3::X * (s * x))
                .collect::<Vec<_>>()
        });
        m.add_loft(&scoop, DARK, Matte, true);
        for x in [0.47, 0.69] {
            m.add_cylinder(
                v(s * x, 0.56, 2.21),
                Vec3::Z,
                0.088,
                0.04,
                24,
                [1., 0.015, 0.004],
                Glow,
            );
        }
        m.add_cylinder(
            v(s * 0.59, 0.23, 2.21),
            Vec3::Z,
            0.082,
            0.15,
            24,
            SILVER,
            Metal,
        );
        m.add_cylinder(
            v(s * 0.59, 0.23, 2.28),
            Vec3::Z,
            0.065,
            0.02,
            24,
            DARK,
            Matte,
        );
    }
    m
}

pub fn wheel_mesh() -> Mesh {
    let mut m = Mesh::default();
    m.add_cylinder(Vec3::ZERO, Vec3::X, WHEEL_RADIUS, 0.30, 48, DARK, Rubber);
    m.add_cylinder(Vec3::ZERO, Vec3::X, 0.253, 0.302, 48, SILVER, Metal);
    m.add_cylinder(
        Vec3::ZERO,
        Vec3::X,
        0.231,
        0.304,
        48,
        [0.069, 0.07, 0.08],
        Metal,
    );
    for s in [-1., 1.] {
        let center = Vec3::X * (0.154 * s);
        m.add_cylinder(center, Vec3::X, 0.057, 0.024, 20, SILVER, Metal);
        for i in 0..5 {
            let (a, b) = (TAU * i as f32 / 5.).sin_cos();
            let r = v(0., a, b);
            let t = Vec3::X.cross(r);
            let rings = [0.035, 0.235].map(|d| {
                let p = center + r * d + t * (d * 0.11);
                let w = t * (0.032 - d * 0.065);
                let h = Vec3::X * 0.007;
                vec![p + w + h, p - w + h, p - w - h, p + w - h]
            });
            m.add_loft(&rings, SILVER, Metal, false);
        }
    }
    m
}
