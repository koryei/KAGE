//! The test map: a sunset street built from the models in `kage-assets`.

mod city;

pub const NAME: &str = "kage-world";
pub use city::{city_colliders, city_mesh};
