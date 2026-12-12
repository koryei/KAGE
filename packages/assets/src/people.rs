//! People on the pavement. Origin: ground between the feet, facing -Z.

use crate::prelude::*;

pub const VARIANTS: usize = 4;
pub const POSES: usize = 4;

/// One person of a given look, frozen at one point of the walk cycle.
pub fn mesh(_variant: usize, _pose: usize) -> Mesh {
    placeholder(v(0.45, 1.75, 0.3))
}

fn placeholder(size: Vec3) -> Mesh {
    let mut mesh = Mesh::default();
    mesh.add_box(Vec3::Y * size.y * 0.5, size, [0.5; 3], Matte);
    mesh
}
