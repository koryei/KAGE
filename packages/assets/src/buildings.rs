use crate::prelude::*;

pub struct Lot {
    pub origin: Vec3,
    pub inward: Vec3,
    pub tangent: Vec3,
    pub w: f32,
    pub depth: f32,
    pub h: f32,
    pub wall: [f32; 3],
    pub style: usize,
    pub close: bool,
}

pub fn lot(m: &mut Mesh, solids: &mut Vec<Bounds>, lot: Lot) {
    let Lot {
        origin,
        inward,
        tangent,
        w,
        depth,
        h,
        wall,
        style,
        close,
    } = lot;
    let at = |x: f32, y: f32, z: f32| origin + inward * x + Vec3::Y * y + tangent * z;
    let size = |x: f32, y: f32, z: f32| inward.abs() * x + Vec3::Y * y + tangent.abs() * z;
    let block = |m: &mut Mesh, p: Vec3, s: Vec3, c, mat| m.add_box(p, s, c, mat);
    let mid = depth * 0.5;
    let roof = (h * 0.72 / 3.2).round() * 3.2;
    let glass = [0.048, 0.115, 0.15];
    let fabric = [[0.64, 0.11, 0.055], [0.025, 0.26, 0.25], [0.12, 0.16, 0.32]][style];
    let start = m.vertices.len();
    block(
        m,
        at(mid + 0.45, 1.9, 0.),
        size(depth - 0.9, 3.8, w),
        DARK,
        Matte,
    );
    solids.push(bounds(m, start));
    // Display plinths stop short of the entry; the door is on the back plane.
    for d in [-1., 1.] {
        let span = w * 0.5 - 1.;
        let z = d * (1. + span * 0.5);
        let start = m.vertices.len();
        block(m, at(0.45, 0.31, z), size(0.9, 0.46, span), STONE, Matte);
        solids.push(bounds(m, start));
        let start = m.vertices.len();
        block(
            m,
            at(0.18, 1.68, d * (w * 0.5 - 0.25)),
            size(0.62, 3.36, 0.5),
            wall,
            Matte,
        );
        solids.push(bounds(m, start));
        block(m, at(0.86, 1.64, z), size(0.1, 2.24, span), glass, Glass);
        let start = m.vertices.len();
        block(
            m,
            at(0.36, 1.59, d * 1.06),
            size(0.9, 2.82, 0.16),
            SILVER,
            Metal,
        );
        solids.push(bounds(m, start));
        if close {
            for y in [0.95, 1.67] {
                block(
                    m,
                    at(0.51, y, z),
                    size(0.54, 0.07, span - 0.6),
                    STONE,
                    Matte,
                );
                for j in 0..4 {
                    let height = 0.22 + 0.09 * ((j + style) % 4) as f32;
                    block(
                        m,
                        at(
                            0.5,
                            y + 0.04 + height * 0.5,
                            z + d * (j as f32 - 1.5) * 0.94,
                        ),
                        size(0.32, height, 0.42),
                        [fabric, WHITE, [0.68, 0.39, 0.14]][(j + style) % 3],
                        Matte,
                    );
                }
            }
            for j in 1..4 {
                block(
                    m,
                    at(0.06, 1.68, d * (1. + span * j as f32 * 0.25)),
                    size(0.12, 2.3, 0.075),
                    DARK,
                    Metal,
                );
            }
            block(m, at(0.06, 2.32, z), size(0.1, 0.075, span), DARK, Metal);
            block(
                m,
                at(0.45, 2.63, z),
                size(0.19, 0.055, span - 1.),
                [0.48, 0.26, 0.09],
                Glow,
            );
        }
    }
    block(m, at(0.82, 1.37, 0.), size(0.11, 2.48, 1.94), glass, Glass);
    block(
        m,
        at(0.69, 1.22, 0.69),
        size(0.16, 0.64, 0.06),
        WHITE,
        Metal,
    );
    block(m, at(-0.23, 2.91, 0.), size(2.32, 0.16, w), fabric, Matte);
    block(m, at(-1.34, 2.76, 0.), size(0.11, 0.27, w), fabric, Matte);
    block(m, at(0.21, 3.39, 0.), size(1.5, 0.62, 4.2), DARK, Metal);
    block(
        m,
        at(-0.56, 3.39, 0.),
        size(0.06, 0.37, 3.96),
        [0.41, 0.22, 0.085],
        Glow,
    );
    block(
        m,
        at(mid, 3.82, 0.),
        size(depth + 0.86, 0.26, w + 0.4),
        WHITE,
        Matte,
    );
    let curtain = style == 1;
    block(
        m,
        at(mid, (roof + 3.8) * 0.5, 0.),
        size(depth, roof - 3.8, w),
        if curtain { glass } else { wall },
        if curtain { Glass } else { Facade },
    );
    block(
        m,
        at(mid, roof, 0.),
        size(depth + 0.88, 0.32, w + 0.8),
        WHITE,
        Matte,
    );
    block(
        m,
        at(mid, (roof + h) * 0.5, 0.),
        size(depth - 3., h - roof, w - 3.),
        wall,
        Facade,
    );
    block(
        m,
        at(mid, h, 0.),
        size(depth - 2., 0.34, w - 2.),
        STONE,
        Matte,
    );
    block(m, at(mid, h + 0.93, 0.), size(5., 1.8, 4.), STONE, Metal);
    if !close {
        return;
    }
    for d in [-1., 1.] {
        block(
            m,
            at(mid + 3.4 * d, h + 0.72, 2. * d),
            size(1.35, 1.4, 1.8),
            DARK,
            Metal,
        );
        block(
            m,
            at(mid + 3.4 * d, h + 1.48, 2. * d),
            size(1.56, 0.15, 2.),
            SILVER,
            Metal,
        );
    }
    // Align reveals to the world-space 2.2 by 3.2 metre shader bays.
    let phase = origin.dot(tangent).rem_euclid(2.2);
    for j in -5..=5 {
        let z = j as f32 * 2.2 - phase;
        if z.abs() > w * 0.5 - 0.25 {
            continue;
        }
        let (thick, width, extra) = match style {
            0 => (0.65, 0.47, if z.abs() < 3. { 1.6 } else { 0.4 }),
            1 => (0.22, 0.09, 0.),
            _ => (0.37, 0.56, 0.),
        };
        let height = roof - 3.8 + extra;
        block(
            m,
            at(-thick * 0.4, 3.8 + height * 0.5, z),
            size(thick, height, width),
            if curtain { SILVER } else { WHITE },
            if curtain { Metal } else { Matte },
        );
    }
    for floor in 1..(roof / 3.2).round() as usize {
        let y = floor as f32 * 3.2;
        if floor > 1 {
            block(
                m,
                at(0., y, 0.),
                size(0.76, if curtain { 0.36 } else { 0.16 }, w),
                if curtain { DARK } else { STONE },
                Matte,
            );
        }
        if style == 2 && floor <= 3 {
            let z = if floor % 2 == 0 { -3. } else { 3. };
            block(
                m,
                at(-0.66, y + 0.54, z),
                size(1.44, 0.17, 5.),
                WHITE,
                Matte,
            );
            for rise in [0.96, 1.55] {
                block(
                    m,
                    at(-1.32, y + rise, z),
                    size(0.075, 0.07, 5.),
                    DARK,
                    Metal,
                );
            }
            for j in -3..=3 {
                block(
                    m,
                    at(-1.32, y + 1.08, z + j as f32 * 0.81),
                    size(0.06, 0.95, 0.06),
                    DARK,
                    Metal,
                );
            }
        }
    }
}
