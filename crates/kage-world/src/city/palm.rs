use super::*;

pub(super) fn palm(m: &mut Mesh, base: Vec3, seed: &mut u32) -> Bounds {
    let start = m.vertices.len();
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
    let trunk = bounds(m, start);
    for j in 0..9 {
        let (a, b) = (phase + j as f32 * 2.4).sin_cos();
        let reach = v(a, 0., b) * (1.65 + 0.91 * random(seed));
        let lift = 1.7 + 2. * random(seed);
        let spine = |t: f32| center(1.) + reach * t + Vec3::Y * (lift * t - 3. * t * t);
        let green = [0.075, 0.22 + 0.15 * random(seed), 0.065];
        for i in 0..5 {
            let t = i as f32 * 0.2;
            let root = spine(t);
            let end = spine(t + 0.2);
            let across = v(b, 0., -a);
            let rib = across * 0.026;
            m.push_quad(root - rib, root + rib, end + rib, end - rib, green, Foliage);
            for side in [-1., 1.] {
                let width = 0.19 + 1.3 * t * (1. - t);
                let tip = end + (across * side - Vec3::Y * 0.72) * width;
                let inner = root.lerp(end, 0.78);
                m.push_triangle(root, inner, tip, green, Foliage);
                m.push_triangle(tip, inner, root, green, Foliage);
            }
        }
    }
    trunk
}
