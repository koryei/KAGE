use glam::{Mat4, Vec3};

mod renderer;
pub use renderer::{MeshId, Particle, Renderer};

pub const NAME: &str = "kage-render";

mod passes;
const SIZE: i32 = 2048;
const SUN: Vec3 = Vec3::new(-0.55, 0.24, -0.45);

fn light_matrix(focus: Vec3) -> Mat4 {
    cascade(focus, 12.)
}

fn cascade(focus: Vec3, radius: f32) -> Mat4 {
    let rotation = Mat4::look_at_rh(Vec3::ZERO, -SUN, Vec3::Y);
    let center = rotation.transform_point3(focus);
    let step = 2.0 * radius / SIZE as f32;
    let snapped = (center / step).round() * step;
    Mat4::orthographic_rh_gl(-radius, radius, -radius, radius, -480., 480.)
        * Mat4::from_translation(-snapped)
        * rotation
}

pub fn follow_camera(target: Vec3, yaw: f32, aspect: f32) -> (Mat4, Vec3) {
    let forward = Vec3::new(-yaw.sin(), 0.0, -yaw.cos());
    let eye = target - forward * 6.2 + Vec3::Y * 2.1;
    let view = Mat4::look_at_rh(eye, target + Vec3::Y * 0.8, Vec3::Y);
    let projection = Mat4::perspective_rh_gl(60_f32.to_radians(), aspect, 0.1, 2000.0);
    (projection * view, eye)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn camera_tracks_target() {
        let (vp, eye) = follow_camera(Vec3::ZERO, 0., 1.5);
        assert_eq!(eye, Vec3::new(0., 2.1, 6.2));
        assert!(vp.project_point3(Vec3::Y * 0.8).truncate().length() < 1e-5);
        assert!(follow_camera(Vec3::ZERO, 1.57, 1.).1.x > 6.19);
    }

    #[test]
    fn far_grid_covers_the_city() {
        let focus = Vec3::new(130., 2., -510.);
        let vp = cascade(focus, 300.);
        for axis in [Vec3::X, -Vec3::X, Vec3::Z, -Vec3::Z] {
            assert!(vp.project_point3(focus + axis * 250.).abs().max_element() < 1.);
        }
        assert_eq!(cascade(Vec3::ZERO, 320.), cascade(Vec3::Z * 0.01, 320.));
    }

    #[test]
    fn cascade_edges_allow_room_for_filtering() {
        for radius in [12., 60., 300.] {
            let vp = cascade(Vec3::ZERO, radius);
            let edge = vp.project_point3(Vec3::Y * (radius * 0.99));
            assert!(edge.abs().max_element() < 0.995);
            assert_eq!(vp, cascade(Vec3::X * 0.001, radius));
        }
    }

    #[test]
    fn shadow_grid_is_stable() {
        assert_eq!(light_matrix(Vec3::ZERO), light_matrix(Vec3::X * 0.001));
        let focus = Vec3::new(123., 4., -98.);
        let vp = light_matrix(focus);
        assert!(vp.project_point3(focus).length() < 0.001);
        assert!(vp.project_point3(focus + SUN).z < 0.);
    }
}
