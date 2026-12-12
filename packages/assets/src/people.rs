//! Origin between the feet, facing -Z.
use crate::prelude::*;

pub const VARIANTS: usize = 4;
pub const POSES: usize = 4;
type Color = [f32; 3];

fn oval(m: &mut Mesh, center: Vec3, radii: Vec3, color: Color) {
    let start = m.len();
    m.add_sphere(Vec3::ZERO, 1., 8, color, Matte);
    for vertex in &mut m.vertices[start..] {
        let n = Vec3::from_array(vertex.normal);
        vertex.position = (center + n * radii).to_array();
        vertex.normal = (n / radii).normalize().to_array();
    }
}

fn limb(m: &mut Mesh, a: Vec3, b: Vec3, radius: f32, color: Color) {
    let axis = b - a;
    m.add_cylinder((a + b) * 0.5, axis, radius, axis.length(), 8, color, Matte);
    m.add_sphere(b, radius, 6, color, Matte);
}

pub fn mesh(variant: usize, pose: usize) -> Mesh {
    let mut m = Mesh::default();
    let jeans = [0.045, 0.09, 0.17];
    let chinos = [0.46, 0.33, 0.19];
    let blue = [0.39, 0.61, 0.83];
    let (skin, hair, shirt, vest, pants) = match variant % VARIANTS {
        0 => ([0.82, 0.48, 0.31], [0.12, 0.05, 0.02], blue, DARK, chinos),
        1 => ([0.24, 0.09, 0.045], DARK, WHITE, [0.15, 0.19, 0.22], jeans),
        2 => ([0.57, 0.28, 0.13], DARK, blue, [0.035, 0.12, 0.11], jeans),
        _ => ([0.91, 0.61, 0.42], [0.48, 0.29, 0.1], WHITE, jeans, chinos),
    };
    let passing = pose % 2 == 1;
    let phase = if pose % POSES < 2 { 1. } else { -1. };
    let up = if passing { 0.035 } else { 0. };
    let at = |y| v(0., y + up, 0.);

    oval(&mut m, at(0.92), v(0.175, 0.135, 0.13), pants);
    m.add_cylinder(at(1.18), Vec3::Y, 0.13, 0.49, 10, shirt, Matte);
    oval(&mut m, at(1.19), v(0.205, 0.309, 0.145), vest);
    m.add_cylinder(at(1.43), Vec3::Y, 0.109, 0.075, 10, vest, Matte);
    // Zip follows the curve of the fleece.
    let zip = |t: f32| at(1.19) + v(0., 0.309 * t.sin(), -0.146 * t.cos());
    for i in -4..4 {
        let t = i as f32 * 0.25;
        let edge = Vec3::X * 0.006;
        let (a, b) = (zip(t), zip(t + 0.25));
        m.push_quad(a - edge, b - edge, b + edge, a + edge, SILVER, Metal);
    }
    m.add_cylinder(at(1.49), Vec3::Y, 0.061, 0.14, 8, skin, Matte);
    let head = at(1.61) - Vec3::Z * 0.025;
    oval(&mut m, head, v(0.101, 0.128, 0.112), skin);
    oval(
        &mut m,
        head + v(0., 0.079, 0.017),
        v(0.11, 0.075, 0.116),
        hair,
    );
    if variant % 2 == 1 {
        oval(
            &mut m,
            head + v(0., 0.03, 0.098),
            v(0.093, 0.119, 0.067),
            hair,
        );
    }
    m.add_sphere(head - Vec3::Z * 0.11, 0.017, 6, skin, Matte);
    for side in [-1., 1.] {
        m.add_sphere(head + v(side * 0.038, 0.012, -0.101), 0.009, 6, DARK, Matte);
        let step = side * phase;
        let x = side * 0.092;
        let (lift, stride, bend) = if !passing {
            (0., step * 0.245, step * 0.12 - 0.04)
        } else if step > 0. {
            (0.135, 0.09, -0.175)
        } else {
            (0., 0., -0.02)
        };
        let knee = v(x, 0.49 + up + lift * 0.4, bend);
        let ankle = v(x, 0.105 + lift, stride);
        limb(&mut m, at(0.91) + Vec3::X * x, knee, 0.083, pants);
        limb(&mut m, knee, ankle, 0.064, pants);
        let foot = ankle + v(0., -0.04, -0.053);
        oval(&mut m, foot, v(0.071, 0.065, 0.145), WHITE);
        m.add_box(foot - Vec3::Y * 0.05, v(0.126, 0.03, 0.25), WHITE, Rubber);

        let swing = if passing { 0. } else { -step * 0.12 };
        let shoulder = at(1.365) + Vec3::X * side * 0.18;
        let elbow = v(side * 0.245, 1.09 + up, swing);
        let hand = if side > 0. {
            v(0.205, 1.21 + up, -0.245 + swing * 0.3)
        } else {
            v(-0.245, 0.84 + up, swing * 1.65 - 0.07)
        };
        m.add_sphere(shoulder, 0.072, 6, shirt, Matte);
        limb(&mut m, shoulder, elbow, 0.063, shirt);
        limb(&mut m, elbow, hand, 0.049, shirt);
        m.add_sphere(hand, 0.056, 6, skin, Matte);
        if side > 0. {
            let grip = hand + v(-0.034, 0.04, -0.03);
            if variant % 2 == 1 {
                m.add_cylinder(grip, Vec3::Y, 0.043, 0.13, 8, WHITE, Matte);
                m.add_cylinder(grip + Vec3::Y * 0.07, Vec3::Y, 0.047, 0.014, 8, DARK, Matte);
            } else {
                m.add_box(grip, v(0.078, 0.155, 0.014), DARK, Metal);
                m.add_box(grip + Vec3::Z * 0.008, v(0.07, 0.14, 0.003), blue, Glass);
            }
        }
    }
    m
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn walk_cycle() {
        for look in 0..VARIANTS {
            let mut frames = Vec::new();
            for pose in 0..POSES {
                let m = mesh(look, pose);
                assert!(m.len() < 4000);
                let (lo, hi) = bounds(&m, 0);
                assert!(lo.y.abs() < 0.001 && (1.7..1.85).contains(&hi.y));
                for vertex in &m.vertices {
                    assert!(Vec3::from_array(vertex.position).is_finite());
                    assert!(Vec3::from_array(vertex.normal).is_normalized());
                }
                let positions: Vec<_> = m.vertices.iter().map(|p| p.position).collect();
                assert!(!frames.contains(&positions));
                frames.push(positions);
            }
        }
    }
}
