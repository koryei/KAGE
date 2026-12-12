use crate::prelude::*;

pub fn palm(m: &mut Mesh, base: Vec3, seed: &mut u32, index: usize) -> Bounds {
    let start = m.vertices.len();
    let height = 5.4 + 3.2 * random(seed);
    let phase = TAU * random(seed);
    let lean = v(phase.cos(), 0., phase.sin()) * 0.46;
    let center = |t: f32| base + Vec3::Y * (height * t) + lean * t * t;
    let (levels, arms, steps) = match index {
        0..=1 => (16, 15, 9),
        2..=5 => (6, 11, 5),
        _ => (3, 8, 4),
    };
    let ring = |i: i32| {
        let t = i as f32 / levels as f32;
        (0..6)
            .map(|j| {
                let (a, b) = (TAU * j as f32 / 6.).sin_cos();
                center(t) + v(a, 0., b) * (0.135 + 0.13 * (1. - t).powi(3) + 0.018 * (i % 2) as f32)
            })
            .collect::<Vec<_>>()
    };
    let rings: Vec<_> = (0..=levels).map(ring).collect();
    m.add_loft(&rings, [0.34, 0.22, 0.13], Matte, false);
    for vertex in &mut m.vertices[start..] {
        let t = (vertex.position[1] - base.y) / height;
        if (t * levels as f32).round() as i32 % 2 == 0 {
            vertex.color = [0.18, 0.11, 0.07];
        }
    }
    let trunk = bounds(m, start);
    // Golden-angle phyllotaxis: young spears rise through the older drooping fans.
    for j in 0..arms {
        let age = j as f32 / arms as f32;
        let (a, b) = (phase + j as f32 * 2.4).sin_cos();
        let across = v(b, 0., -a);
        let reach = v(a, 0., b) * (1.15 + 1.65 * (age * 3.2).sin() + 0.4 * random(seed));
        let spine =
            |t: f32| center(1.) + reach * t + Vec3::Y * t * (4.1 - 3.6 * age - (2.1 + age) * t);
        let color = if age > 0.84 {
            [0.38, 0.23, 0.085]
        } else {
            [
                0.09 - 0.055 * age,
                0.34 - 0.19 * age + random(seed) * 0.1,
                0.04,
            ]
        };
        for k in 0..steps {
            let t = k as f32 / steps as f32;
            let root = spine(t);
            let end = spine((k + 1) as f32 / steps as f32);
            let rib = across * 0.032;
            if index < 6 {
                m.push_quad(root - rib, root + rib, end + rib, end - rib, color, Foliage);
            }
            for side in [-1., 1.] {
                let width = 0.13 + 1.85 * t * (1. - t);
                let tip = end + (across * side - Vec3::Y * (0.55 + age) + reach * 0.14) * width;
                let inner = if index < 6 { root.lerp(end, 0.96) } else { end };
                m.push_triangle(root, inner, tip, color, Foliage);
                m.push_triangle(tip, inner, root, color, Foliage);
            }
        }
    }
    trunk
}
