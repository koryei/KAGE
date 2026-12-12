//! A light helicopter. Origin: ground under the cabin, nose towards -Z.

use crate::prelude::*;

/// Where the main and tail rotor hubs sit on the body.
pub const ROTOR_OFFSET: Vec3 = v(0.0, 3.0, 0.0);
pub const TAIL_ROTOR_OFFSET: Vec3 = v(0.35, 2.0, 6.0);

pub fn body_mesh() -> Mesh {
    placeholder(v(2.0, 2.5, 6.0))
}

/// Spins about +Y around its own origin.
pub fn rotor_mesh() -> Mesh {
    placeholder(v(10.0, 0.1, 0.3))
}

/// Spins about +X around its own origin.
pub fn tail_rotor_mesh() -> Mesh {
    placeholder(v(0.1, 1.6, 0.2))
}

fn placeholder(size: Vec3) -> Mesh {
    let mut mesh = Mesh::default();
    mesh.add_box(Vec3::Y * size.y * 0.5, size, [0.5; 3], Matte);
    mesh
}
