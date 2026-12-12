//! The WayNo self-driving car. Origin: road under its middle, nose towards -Z.

use crate::prelude::*;

/// Where the spinning laser scanner sits on the roof.
pub const LIDAR_OFFSET: Vec3 = v(0.0, 1.75, 0.2);

pub fn body_mesh() -> Mesh {
    placeholder(v(1.9, 1.6, 4.4))
}

/// Spins about +Y around its own origin.
pub fn lidar_mesh() -> Mesh {
    placeholder(v(0.5, 0.25, 0.5))
}

fn placeholder(size: Vec3) -> Mesh {
    let mut mesh = Mesh::default();
    mesh.add_box(Vec3::Y * size.y * 0.5, size, [0.5; 3], Matte);
    mesh
}
