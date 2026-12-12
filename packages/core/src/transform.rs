//! Where a thing is in the world: position, rotation and scale.

use glam::{Mat4, Quat, Vec3};

/// A placed object in the world, described the way people think about it
/// (where it is, which way it faces, how big it is) rather than as a matrix.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Transform {
    pub position: Vec3,
    pub rotation: Quat,
    pub scale: Vec3,
}

impl Transform {
    /// The transform that does nothing: at the origin, facing nowhere new,
    /// at normal size.
    pub const IDENTITY: Transform = Transform {
        position: Vec3::ZERO,
        rotation: Quat::IDENTITY,
        scale: Vec3::ONE,
    };

    /// The model matrix for this transform.
    ///
    /// The order is scale, then rotate, then translate, because that is the
    /// order an object's own vertices have to travel through: grow it at the
    /// origin, turn it, and only then move it into place.
    pub fn matrix(&self) -> Mat4 {
        Mat4::from_scale_rotation_translation(self.scale, self.rotation, self.position)
    }

    /// The same rotation and scale, moved by `offset` in world space.
    pub fn translated(self, offset: Vec3) -> Transform {
        Transform {
            position: self.position + offset,
            ..self
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Transform;
    use glam::{Mat4, Quat, Vec3};

    #[test]
    fn identity_matrix_is_the_identity() {
        assert_eq!(Transform::IDENTITY.matrix(), Mat4::IDENTITY);
    }

    #[test]
    fn translated_moves_the_position_by_the_offset() {
        let start = Transform {
            position: Vec3::new(1.0, 2.0, 3.0),
            rotation: Quat::IDENTITY,
            scale: Vec3::ONE,
        };

        let moved = start.translated(Vec3::new(0.5, -1.0, 2.0));

        assert_eq!(moved.position, Vec3::new(1.5, 1.0, 5.0));
        // Nothing else changes.
        assert_eq!(moved.rotation, start.rotation);
        assert_eq!(moved.scale, start.scale);
    }

    #[test]
    fn matrix_sends_the_origin_to_the_position() {
        let transform = Transform {
            position: Vec3::new(1.0, 2.0, 3.0),
            rotation: Quat::IDENTITY,
            scale: Vec3::ONE,
        };

        assert_eq!(
            transform.matrix().transform_point3(Vec3::ZERO),
            Vec3::new(1.0, 2.0, 3.0)
        );
    }
}
