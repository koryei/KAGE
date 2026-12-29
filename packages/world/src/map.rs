//! Coastal city and its transport network.

use glam::{vec3, Vec3};
use kage_core::{
    mesh::Mesh,
    sim::{Breakable, Contact, Ground},
};

#[path = "city.rs"]
mod city;
mod land;
mod landmarks;
mod routes;
mod scenery;
mod victorians;

/// The shape of the land.
pub struct Terrain;

impl Ground for Terrain {
    fn contact(&self, x: f32, z: f32) -> Contact {
        land::contact(x, z)
    }
}

pub fn terrain() -> Terrain {
    Terrain
}

/// Where the player starts, facing `SPAWN_YAW` (0 is towards -Z).
pub const SPAWN: Vec3 = vec3(2.0, 0.0, 90.0);
pub const SPAWN_YAW: f32 = 0.0;
pub const HELIPAD: Vec3 = vec3(-300.0, 0.0, 60.0);
pub const JET_PARKING: Vec3 = vec3(-420.0, 0.0, -60.0);

/// Everything in the map that never moves or breaks.
pub fn static_mesh() -> Mesh {
    let mut mesh = city::city_mesh();
    land::draw(&mut mesh);
    landmarks::build(&mut mesh, &mut Vec::new());
    mesh
}

/// Solid boxes, as (lowest corner, highest corner).
pub fn colliders() -> Vec<(Vec3, Vec3)> {
    let mut solids = city::city_colliders();
    landmarks::build(&mut Mesh::default(), &mut solids);
    solids
}

pub fn breakables() -> Vec<Breakable> {
    city::props()
}

/// Closed loops of lane points for self-driving cars.
pub fn traffic_routes() -> Vec<Vec<Vec3>> {
    routes::traffic()
}

/// Closed loops of pavement points for people on foot.
pub fn sidewalk_routes() -> Vec<Vec<Vec3>> {
    routes::walks()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn walker_can_reach_jet_parking_from_south() {
        // Sweep the walker's full body from outside boarding range to the parking spot.
        let low = JET_PARKING - vec3(0.3, 0.0, 0.3);
        let high = JET_PARKING + vec3(0.3, 1.8, 12.0 + 0.3);
        for (min, max) in colliders() {
            assert!(
                min.cmpge(high).any() || max.cmple(low).any(),
                "jet approach blocked by {min:?} to {max:?}"
            );
        }
    }
}
