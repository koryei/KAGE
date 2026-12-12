//! A parked private jet. Origin: ground under the fuselage, nose towards -Z.

use crate::prelude::*;

pub fn mesh() -> Mesh {
    placeholder(v(2.0, 3.0, 15.0))
}

fn placeholder(size: Vec3) -> Mesh {
    let mut mesh = Mesh::default();
    mesh.add_box(Vec3::Y * size.y * 0.5, size, [0.5; 3], Matte);
    mesh
}
