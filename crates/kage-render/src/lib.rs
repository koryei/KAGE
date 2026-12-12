use glam::{Mat4, Vec3};

mod renderer;
pub use renderer::{MeshId, Renderer};

pub const NAME: &str = "kage-render";

pub struct BoxInstance {
    pub center: Vec3,
    pub size: Vec3,
    pub color: [f32; 3],
}

pub fn box_vertices(b: &BoxInstance) -> Vec<f32> {
    let mut vertices = Vec::with_capacity(36 * 9);
    let half = b.size.abs() * 0.5;
    // Each pair of face axes crosses to the outward normal.
    for (normal, u) in [
        (Vec3::X, Vec3::Y),
        (-Vec3::X, Vec3::Y),
        (Vec3::Y, Vec3::Z),
        (-Vec3::Y, Vec3::Z),
        (Vec3::Z, Vec3::X),
        (-Vec3::Z, Vec3::X),
    ] {
        let v = normal.cross(u);
        let corners = [
            normal - u - v,
            normal + u - v,
            normal + u + v,
            normal - u + v,
        ];
        for i in [0, 1, 2, 0, 2, 3] {
            vertices.extend((b.center + half * corners[i]).to_array());
            vertices.extend(normal.to_array());
            vertices.extend(b.color);
        }
    }
    vertices
}

pub fn follow_camera(target: Vec3, yaw: f32, aspect: f32) -> (Mat4, Vec3) {
    let forward = Vec3::new(-yaw.sin(), 0.0, -yaw.cos());
    let eye = target - forward * 8.0 + Vec3::Y * 3.0;
    let view = Mat4::look_at_rh(eye, target + Vec3::Y, Vec3::Y);
    let projection = Mat4::perspective_rh_gl(65_f32.to_radians(), aspect, 0.1, 1500.0);
    (projection * view, eye)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn name_is_set() {
        assert_eq!(NAME, "kage-render");
    }

    #[test]
    fn box_faces_point_outward() {
        let b = BoxInstance {
            center: Vec3::new(5.0, -3.0, 7.0),
            size: Vec3::new(2.0, 4.0, 6.0),
            color: [0.5; 3],
        };
        let data = box_vertices(&b);
        assert_eq!(data.len(), 36 * 9);
        for tri in data.as_chunks::<27>().0 {
            let a = Vec3::from_slice(tri);
            let ab = Vec3::from_slice(&tri[9..]) - a;
            let ac = Vec3::from_slice(&tri[18..]) - a;
            for vertex in tri.as_chunks::<9>().0 {
                let normal = Vec3::from_slice(&vertex[3..]);
                assert!(normal.dot(Vec3::from_slice(vertex) - b.center) > 0.0);
                assert!(ab.cross(ac).dot(normal) > 0.0);
            }
        }
    }

    #[test]
    fn camera_follows_from_above_and_behind() {
        let target = Vec3::new(4.0, 2.0, -9.0);
        let (_, eye) = follow_camera(target, 0.0, 1.5);
        assert_eq!(eye - target, Vec3::new(0.0, 3.0, 8.0));
    }
}
