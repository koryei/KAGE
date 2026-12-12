//! What the map, the physics and the game loop need to agree on: the ground,
//! things that can be broken, what happens in a crash, and dents.

use glam::Vec3;

use crate::mesh::Mesh;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Surface {
    Asphalt,
    Paving,
    Grass,
    Sand,
    Water,
}

/// The ground directly under (or over) one point of the map.
#[derive(Clone, Copy, Debug)]
pub struct Contact {
    pub height: f32,
    /// Unit vector pointing away from the ground.
    pub normal: Vec3,
    pub surface: Surface,
}

/// The shape of the land. One height per point: nothing drives underneath a bridge.
pub trait Ground {
    fn contact(&self, x: f32, z: f32) -> Contact;
}

/// Level asphalt everywhere, used by tests.
pub struct FlatGround;

impl Ground for FlatGround {
    fn contact(&self, _x: f32, _z: f32) -> Contact {
        Contact {
            height: 0.0,
            normal: Vec3::Y,
            surface: Surface::Asphalt,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PropKind {
    StreetLamp,
    Hydrant,
    GlassPane,
    Bench,
    Bin,
    Cone,
    TrafficLight,
}

/// Something a hard enough hit knocks over or shatters.
#[derive(Clone, Copy, Debug)]
pub struct Breakable {
    pub kind: PropKind,
    /// Centre of its base, on the ground.
    pub position: Vec3,
    pub yaw: f32,
    /// Half size of its world-aligned collision box, whose bottom sits at `position`.
    pub half_extents: Vec3,
    pub broken: bool,
}

/// Everything a moving vehicle can touch.
pub struct Scenery<'a> {
    pub ground: &'a dyn Ground,
    /// Immovable boxes as (lowest corner, highest corner).
    pub solids: &'a [(Vec3, Vec3)],
    pub breakables: &'a mut [Breakable],
}

#[derive(Clone, Copy, Debug)]
pub enum Event {
    Crash {
        position: Vec3,
        /// Closing speed in metres per second.
        speed: f32,
    },
    Broke {
        /// Index into `Scenery::breakables`.
        index: usize,
        kind: PropKind,
        position: Vec3,
        /// Velocity of whatever hit it, for throwing debris.
        velocity: Vec3,
    },
    Splash {
        position: Vec3,
    },
}

/// One dent in a vehicle body, in the vehicle's own coordinates.
#[derive(Clone, Copy, Debug)]
pub struct Dent {
    pub point: Vec3,
    /// Unit vector the metal is pushed along (into the body).
    pub direction: Vec3,
    pub depth: f32,
    pub radius: f32,
}

/// A copy of `mesh` with every dent pressed into it.
pub fn dented(mesh: &Mesh, dents: &[Dent]) -> Mesh {
    let mut out = mesh.clone();
    for triangle in out.vertices.chunks_mut(3) {
        let mut moved = false;
        for vertex in triangle.iter_mut() {
            let original = Vec3::from_array(vertex.position);
            let mut position = original;
            for dent in dents {
                let distance = original.distance(dent.point);
                if distance < dent.radius {
                    let falloff = 1.0 - distance / dent.radius;
                    position += dent.direction * dent.depth * falloff * falloff;
                    moved = true;
                }
            }
            vertex.position = position.to_array();
        }
        // Creased metal catches the light flat, one face at a time.
        if moved && triangle.len() == 3 {
            let [a, b, c] = [0, 1, 2].map(|i| Vec3::from_array(triangle[i].position));
            let normal = (b - a).cross(c - a).normalize_or_zero().to_array();
            for vertex in triangle.iter_mut() {
                vertex.normal = normal;
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::Material;

    #[test]
    fn dent_moves_only_nearby_metal() {
        let mut mesh = Mesh::default();
        mesh.add_box(Vec3::ZERO, Vec3::splat(2.0), [1.0; 3], Material::CarPaint);
        let corner = Vec3::splat(1.0);
        let out = dented(
            &mesh,
            &[Dent {
                point: corner,
                direction: Vec3::NEG_X,
                depth: 0.3,
                radius: 0.5,
            }],
        );
        let moved = mesh
            .vertices
            .iter()
            .zip(&out.vertices)
            .filter(|(a, b)| a.position != b.position)
            .count();
        assert!(moved > 0 && moved < mesh.len());
    }
}
