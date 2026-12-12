use glam::{vec3 as v, Vec3};
use kage_core::mesh::{Material::*, Mesh};
use std::f32::consts::TAU;

mod car;
mod city;

pub const NAME: &str = "kage-world";
pub use car::{car_body_mesh, wheel_mesh, WHEEL_OFFSETS, WHEEL_RADIUS};
pub use city::{city_colliders, city_mesh};

const DARK: [f32; 3] = [0.022, 0.026, 0.035];
const SILVER: [f32; 3] = [0.55, 0.56, 0.58];
