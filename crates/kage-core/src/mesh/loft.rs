use super::{Material, Mesh};
use glam::Vec3;

impl Mesh {
    /// Close the skin at both ends. Rings omit the repeated closing point and
    /// must list corresponding points in the same order.
    pub fn add_loft(
        &mut self,
        rings: &[Vec<Vec3>],
        color: [f32; 3],
        material: Material,
        smooth: bool,
    ) {
        if rings.len() < 2 {
            return;
        }
        let width = rings[0].len();
        if width < 3 || rings.iter().any(|ring| ring.len() != width) {
            return;
        }
        let last = (rings.len() - 1) * width;
        let points: Vec<Vec3> = rings.iter().flatten().copied().collect();
        let mut faces = Vec::new();
        for base in (0..last).step_by(width) {
            for i in 0..width {
                let a = base + i;
                let b = base + (i + 1) % width;
                faces.extend([[a, b, b + width], [a, b + width, a + width]]);
            }
        }
        let Some(start) = cap(&rings[0]) else { return };
        let Some(end) = cap(&rings[rings.len() - 1]) else {
            return;
        };
        faces.extend(start.into_iter().map(|[a, b, c]| [a, c, b]));
        faces.extend(end.into_iter().map(|face| face.map(|i| last + i)));

        // Signed volume detects inward winding even when a ring is concave.
        let origin = points[0];
        let volume: f32 = faces
            .iter()
            .map(|face| {
                let [a, b, c] = face.map(|i| points[i] - origin);
                a.dot(b.cross(c))
            })
            .sum();
        if volume < 0.0 {
            for face in &mut faces {
                face.swap(1, 2);
            }
        }

        let mut normals = Vec::new();
        if smooth {
            normals.resize(points.len(), Vec3::ZERO);
            for face in &faces {
                let [a, b, c] = face.map(|i| points[i]);
                let cross = (b - a).cross(c - a);
                for &i in face {
                    normals[i] += cross;
                }
            }
            for normal in &mut normals {
                *normal = normal.normalize_or_zero();
            }
        }
        for face in faces {
            let [a, b, c] = face.map(|i| points[i]);
            if smooth {
                self.triangle([a, b, c], face.map(|i| normals[i]), color, material);
            } else {
                self.push_triangle(a, b, c, color, material);
            }
        }
    }
}

// Clip ears in the plane of the cap, preserving the ring's winding.
fn cap(ring: &[Vec3]) -> Option<Vec<[usize; 3]>> {
    let origin = ring[0];
    let normal = (1..ring.len() - 1).fold(Vec3::ZERO, |sum, i| {
        sum + (ring[i] - origin).cross(ring[i + 1] - origin)
    });
    let turn =
        |a: usize, b: usize, c: usize| (ring[b] - ring[a]).cross(ring[c] - ring[a]).dot(normal);
    let mut remaining: Vec<usize> = (0..ring.len()).collect();
    let mut faces = Vec::new();
    while remaining.len() > 3 {
        let len = remaining.len();
        let (i, face) = (0..len).find_map(|i| {
            let (a, b, c) = (
                remaining[(i + len - 1) % len],
                remaining[i],
                remaining[(i + 1) % len],
            );
            if turn(a, b, c) <= 0.0
                || remaining.iter().any(|&p| {
                    p != a
                        && p != b
                        && p != c
                        && turn(a, b, p) >= 0.0
                        && turn(b, c, p) >= 0.0
                        && turn(c, a, p) >= 0.0
                })
            {
                None
            } else {
                Some((i, [a, b, c]))
            }
        })?;
        faces.push(face);
        remaining.remove(i);
    }
    faces.push([remaining[0], remaining[1], remaining[2]]);
    Some(faces)
}
