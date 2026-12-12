//! The map. Still just the flat street; the full terrain replaces this.

use glam::{vec3, Vec3};
use kage_core::{
    mesh::Mesh,
    sim::{Breakable, Contact, FlatGround, Ground},
};

#[path = "city.rs"]
mod city;

/// The shape of the land.
pub struct Terrain;

impl Ground for Terrain {
    fn contact(&self, x: f32, z: f32) -> Contact {
        FlatGround.contact(x, z)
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
    city::city_mesh()
}

/// Solid boxes, as (lowest corner, highest corner).
pub fn colliders() -> Vec<(Vec3, Vec3)> {
    city::city_colliders()
}

pub fn breakables() -> Vec<Breakable> {
    Vec::new()
}

/// Closed loops of lane points for self-driving cars.
pub fn traffic_routes() -> Vec<Vec<Vec3>> {
    Vec::new()
}

/// Closed loops of pavement points for people on foot.
pub fn sidewalk_routes() -> Vec<Vec<Vec3>> {
    Vec::new()
}
