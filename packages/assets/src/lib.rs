//! Every model in the game, built from code and sorted by what it is.

pub mod buildings;
pub mod people;
pub mod props;
pub mod aircraft {
    pub mod helicopter;
    pub mod jet;
}
mod shared;
pub mod street;
pub mod vegetation {
    pub mod palm;
}
pub mod vehicles {
    pub mod sports_car;
    pub mod wayno;
}

pub const NAME: &str = "kage-assets";
pub use shared::{bounds, random, Bounds, DARK, SILVER, STONE, WHITE};

/// What every model file starts from.
mod prelude {
    pub use crate::shared::*;
    pub use glam::{vec3 as v, Vec3};
    pub use kage_core::mesh::{Material::*, Mesh};
    pub use std::f32::consts::TAU;
}
