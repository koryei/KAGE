//! Street things that break. Origin: centre of the base, front towards -Z.

use crate::prelude::*;

use kage_core::sim::PropKind;

pub fn mesh(_kind: PropKind) -> Mesh {
    placeholder(v(0.3, 1.0, 0.3))
}

/// One small piece thrown out when the thing breaks, centred on its own origin.
pub fn debris_mesh(_kind: PropKind) -> Mesh {
    placeholder(v(0.15, 0.15, 0.15))
}

fn placeholder(size: Vec3) -> Mesh {
    let mut mesh = Mesh::default();
    mesh.add_box(Vec3::Y * size.y * 0.5, size, [0.5; 3], Matte);
    mesh
}
