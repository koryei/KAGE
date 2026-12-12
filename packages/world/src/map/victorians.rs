use super::land::contact;
use glam::vec3 as v;
use kage_assets::{bounds, Bounds, DARK, STONE, WHITE};
use kage_core::mesh::{Material::*, Mesh};

pub(super) fn build(m: &mut Mesh, solids: &mut Vec<Bounds>) {
    let colors = [
        [0.93, 0.54, 0.49],
        [0.54, 0.81, 0.74],
        [0.94, 0.79, 0.44],
        [0.55, 0.72, 0.91],
        [0.8, 0.61, 0.84],
    ];
    let mut index = 0;
    for axis in [-90., 0., 90.] {
        for side in [-1., 1.] {
            // Leave room for the pavement at both ends of each block.
            for (first, count) in [(125., 5), (214., 4), (301., 5)] {
                for i in 0..count {
                    let z = -first - 12. * i as f32;
                    let x = axis + side * 18.;
                    let y = contact(x, z).height;
                    let at = |d, h, t| v(x + side * d, y + h, z + t);
                    let start = m.len();
                    let paint = colors[index % colors.len()];
                    let roof = 9.8 + 0.45 * (index % 3) as f32;
                    index += 1;
                    m.add_box(at(7., 0., 0.), v(14., 5., 11.), STONE, Matte);
                    let center = at(7., (roof + 2.5) * 0.5, 0.);
                    m.add_box(center, v(14., roof - 2.5, 11.), paint, Matte);
                    m.add_box(at(7., roof, 0.), v(15., 0.35, 11.6), WHITE, Matte);
                    m.add_box(at(7., roof + 0.25, 0.), v(14.6, 0.2, 11.4), DARK, Matte);
                    for t in -5..=5 {
                        let p = at(-0.18, roof - 0.4, t as f32);
                        m.add_box(p, v(0.4, 0.5, 0.22), WHITE, Matte);
                    }
                    // A panelled garage and stairs on the downhill side.
                    m.add_box(at(-0.1, 1., -2.), v(0.2, 2.9, 4.8), DARK, Matte);
                    for j in 0..5 {
                        let p = at(-0.21, 0.1 + j as f32 * 0.51, -2.);
                        m.add_box(p, v(0.1, 0.46, 4.5), WHITE, Matte);
                    }
                    for j in 0..11 {
                        let h = 3.5 - j as f32 * 0.27;
                        let p = at(-0.17 - j as f32 * 0.34, h * 0.5 - 1., 3.);
                        m.add_box(p, v(0.34, h, 2.3), STONE, Matte);
                    }
                    m.add_box(at(-0.1, 3.9, 3.), v(0.2, 2.8, 2.), WHITE, Matte);
                    m.add_box(at(-0.22, 3.8, 3.), v(0.1, 2.6, 1.6), DARK, Matte);
                    m.add_box(at(-0.28, 4.4, 3.), v(0.05, 1., 1.), paint, Glass);
                    for h in [4.3, 7.7] {
                        m.add_box(at(-0.7, h, -2.), v(1.5, 3.4, 5.), paint, Matte);
                        let ledge = at(-0.8, h - 1.6, -2.);
                        m.add_box(ledge, v(1.7, 0.22, 5.3), WHITE, Matte);
                        for t in [-3.6, -2., -0.4, 2., 3.6] {
                            if t > 0. && h < 5. {
                                continue;
                            }
                            let d = if t < 0. { -1.5 } else { -0.05 };
                            let frame = at(d, h, t);
                            m.add_box(frame, v(0.18, 2.4, 1.35), WHITE, Matte);
                            for offset in [-0.54, 0.54] {
                                let pane = at(d - 0.1, h + offset, t);
                                m.add_box(pane, v(0.06, 0.97, 1.1), [0.1, 0.23, 0.3], Glass);
                            }
                        }
                    }
                    m.add_box(at(-0.8, 9.4, -2.), v(1.8, 0.25, 5.4), WHITE, Matte);
                    solids.push(bounds(m, start));
                }
            }
        }
    }
}
