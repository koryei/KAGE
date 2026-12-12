//! The map and the life in it.

pub mod life;
mod map;

pub const NAME: &str = "kage-world";
pub use map::{
    breakables, colliders, sidewalk_routes, static_mesh, terrain, traffic_routes, Terrain, HELIPAD,
    JET_PARKING, SPAWN, SPAWN_YAW,
};
