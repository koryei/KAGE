//! Breakable street furniture. Base at the origin, facing -Z.
use crate::prelude::*;
use kage_core::sim::PropKind::{self, *};

const IRON: [f32; 3] = [0.09, 0.105, 0.11];
const WOOD: [f32; 3] = [0.43, 0.18, 0.065];
const GREEN: [f32; 3] = [0.045, 0.17, 0.14];
const ORANGE: [f32; 3] = [0.96, 0.13, 0.016];
const PANE: [f32; 3] = [0.22, 0.48, 0.58];

pub fn mesh(kind: PropKind) -> Mesh {
    let mut m = Mesh::default();
    let at = |y| Vec3::Y * y;
    match kind {
        StreetLamp | TrafficLight => {
            let height = if kind == StreetLamp { 6. } else { 3.2 };
            m.add_cylinder(at(height * 0.5), Vec3::Y, 0.078, height, 12, IRON, Metal);
            m.add_cylinder(at(0.2), Vec3::Y, 0.135, 0.4, 12, IRON, Metal);
            m.add_cylinder(at(0.04), Vec3::Y, 0.18, 0.08, 12, DARK, Metal);
            if kind == StreetLamp {
                m.add_cylinder(v(0., 5.94, -0.76), Vec3::Z, 0.055, 1.52, 8, IRON, Metal);
                m.add_box(v(0., 5.92, -1.57), v(0.42, 0.15, 0.78), IRON, Metal);
                m.add_box(v(0., 5.82, -1.57), v(0.35, 0.06, 0.69), WHITE, Glow);
            } else {
                m.add_box(at(3.55), v(0.42, 1.15, 0.32), DARK, Metal);
                for (y, color, material) in [
                    (3.91, [0.95, 0.035, 0.012], Glow),
                    (3.55, [0.22, 0.12, 0.015], Glass),
                    (3.19, GREEN, Glass),
                ] {
                    m.add_cylinder(v(0., y, -0.17), Vec3::Z, 0.132, 0.06, 12, color, material);
                    m.add_box(v(0., y + 0.15, -0.24), v(0.33, 0.03, 0.2), DARK, Metal);
                }
            }
        }
        Hydrant => {
            let red = [0.72, 0.055, 0.025];
            for (y, r, h) in [(0.04, 0.19, 0.08), (0.41, 0.14, 0.76), (0.76, 0.18, 0.07)] {
                m.add_cylinder(at(y), Vec3::Y, r, h, 12, red, Metal);
            }
            m.add_sphere(at(0.78), 0.15, 12, red, Metal);
            m.add_cylinder(at(0.94), Vec3::Y, 0.045, 0.07, 6, IRON, Metal);
            m.add_cylinder(at(0.53), Vec3::X, 0.085, 0.48, 10, red, Metal);
            for x in [-0.24, 0.24] {
                m.add_cylinder(v(x, 0.53, 0.), Vec3::X, 0.1, 0.055, 8, IRON, Metal);
            }
        }
        GlassPane => {
            m.add_box(at(1.2), v(1.92, 2.32, 0.018), PANE, Glass);
            for x in [-0.98, 0.98] {
                m.add_box(v(x, 1.2, 0.), v(0.04, 2.4, 0.08), IRON, Metal);
            }
            for y in [0.02, 2.38] {
                m.add_box(at(y), v(1.92, 0.04, 0.08), IRON, Metal);
            }
        }
        Bench => {
            for x in [-0.68, 0.68] {
                m.add_box(v(x, 0.21, 0.), v(0.08, 0.42, 0.43), IRON, Metal);
                m.add_box(v(x, 0.65, 0.23), v(0.08, 0.55, 0.065), IRON, Metal);
            }
            for z in [-0.18, -0.06, 0.06, 0.18] {
                m.add_box(v(0., 0.45, z), v(1.82, 0.06, 0.108), WOOD, Matte);
            }
            for y in [0.63, 0.76, 0.89] {
                m.add_box(v(0., y, 0.17), v(1.82, 0.115, 0.06), WOOD, Matte);
            }
        }
        Bin => {
            m.add_box(at(0.5), v(0.62, 0.88, 0.66), GREEN, Matte);
            m.add_box(at(0.97), v(0.68, 0.09, 0.72), IRON, Matte);
            m.add_box(v(0., 1.03, -0.27), v(0.29, 0.04, 0.07), GREEN, Matte);
            for x in [-0.31, 0.31] {
                m.add_cylinder(v(x, 0.115, 0.23), Vec3::X, 0.115, 0.08, 12, DARK, Rubber);
            }
        }
        Cone => {
            m.add_box(at(0.03), v(0.42, 0.06, 0.42), DARK, Rubber);
            let point = |i: i32, y: f32| {
                let (s, c) = (TAU * i as f32 / 12.).sin_cos();
                at(y) + v(c, 0., s) * (0.18 - 0.2 * y)
            };
            for (a, b, color) in [
                (0.06, 0.36, ORANGE),
                (0.36, 0.49, WHITE),
                (0.49, 0.72, ORANGE),
            ] {
                for i in 0..12 {
                    m.push_quad(
                        point(i, a),
                        point(i, b),
                        point(i + 1, b),
                        point(i + 1, a),
                        color,
                        Matte,
                    );
                }
            }
            m.add_cylinder(at(0.72), Vec3::Y, 0.036, 0.012, 12, ORANGE, Matte);
        }
    }
    m
}

/// A single loose piece, centred for tumbling.
pub fn debris_mesh(kind: PropKind) -> Mesh {
    let mut m = Mesh::default();
    match kind {
        StreetLamp | TrafficLight => {
            m.add_cylinder(Vec3::ZERO, Vec3::Y, 0.074, 0.26, 10, IRON, Metal);
        }
        GlassPane => {
            let a = v(-0.09, -0.12, 0.);
            let b = v(0.09, -0.06, 0.);
            let c = v(-0.04, 0.12, 0.);
            m.push_triangle(a, b, c, PANE, Glass);
            m.push_triangle(c, b, a, PANE, Glass);
        }
        Hydrant => {
            for p in [Vec3::ZERO, v(0.06, 0.09, 0.), v(-0.06, -0.09, 0.02)] {
                m.add_sphere(p, 0.064 - p.y.abs() * 0.38, 8, [0.18, 0.56, 0.86], Water);
            }
        }
        Bench => m.add_box(Vec3::ZERO, v(0.34, 0.05, 0.11), WOOD, Matte),
        Bin => m.add_box(Vec3::ZERO, v(0.21, 0.16, 0.025), GREEN, Matte),
        Cone => m.add_box(Vec3::ZERO, v(0.14, 0.09, 0.018), ORANGE, Rubber),
    }
    m
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn street_sizes_and_normals() {
        for kind in [
            StreetLamp,
            Hydrant,
            GlassPane,
            Bench,
            Bin,
            Cone,
            TrafficLight,
        ] {
            let whole = mesh(kind);
            let piece = debris_mesh(kind);
            let (lo, hi) = bounds(&whole, 0);
            assert!(lo.y.abs() < 0.001 && (0.6..6.2).contains(&hi.y));
            if kind == GlassPane {
                assert!((hi.x - lo.x - 2.).abs() < 0.001 && (hi.y - 2.4).abs() < 0.001);
            }
            let (a, b) = bounds(&piece, 0);
            assert!((b - a).length() < 0.5);
            for vertex in whole.vertices.iter().chain(&piece.vertices) {
                assert!(Vec3::from_array(vertex.position).is_finite());
                assert!(Vec3::from_array(vertex.normal).is_normalized());
            }
        }
    }
}
