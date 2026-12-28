use glam::{Mat4, Vec3};

mod renderer;
pub use renderer::{MeshId, Particle, Renderer};

pub const NAME: &str = "kage-render";

mod passes;
const SIZE: i32 = 2048;
const DEFAULT_HOUR: f32 = 17.;

fn sun_direction(hour: f32) -> Vec3 {
    let hour = if hour.is_finite() {
        hour.clamp(6., 18.)
    } else {
        DEFAULT_HOUR
    };
    // Fit the daylight arc through the original late-afternoon light. Keeping
    // a southward component also keeps the shadow camera upright at noon.
    let angle = |h: f32| ((h - 12.) * 15.).to_radians();
    let (west, height) = angle(hour).sin_cos();
    let (west_ref, height_ref) = angle(DEFAULT_HOUR).sin_cos();
    Vec3::new(
        -0.55 * (west / west_ref),
        0.24 * (height.max(0.) / height_ref),
        -0.45,
    )
    .normalize()
}

fn cascade(focus: Vec3, radius: f32, sun: Vec3) -> Mat4 {
    let rotation = Mat4::look_at_rh(Vec3::ZERO, -sun, Vec3::Y);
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
        let sun = sun_direction(DEFAULT_HOUR);
        let vp = cascade(focus, 300., sun);
        for axis in [Vec3::X, -Vec3::X, Vec3::Z, -Vec3::Z] {
            assert!(vp.project_point3(focus + axis * 250.).abs().max_element() < 1.);
        }
        assert_eq!(
            cascade(Vec3::ZERO, 320., sun),
            cascade(Vec3::Z * 0.01, 320., sun)
        );
    }

    #[test]
    fn cascade_edges_allow_room_for_filtering() {
        let sun = sun_direction(DEFAULT_HOUR);
        for radius in [12., 60., 300.] {
            let vp = cascade(Vec3::ZERO, radius, sun);
            let edge = vp.project_point3(Vec3::Y * (radius * 0.99));
            assert!(edge.abs().max_element() < 0.995);
            assert_eq!(vp, cascade(Vec3::X * 0.001, radius, sun));
        }
    }

    #[test]
    fn daylight_preserves_the_coastal_default() {
        let original = Vec3::new(-0.55, 0.24, -0.45).normalize();
        assert_eq!(sun_direction(DEFAULT_HOUR), original);
        assert_eq!(sun_direction(f32::NAN), original);
        assert_eq!(sun_direction(0.), sun_direction(6.));
        assert_eq!(sun_direction(23.), sun_direction(18.));
        let [morning, noon, evening] = [7., 12., 17.].map(sun_direction);
        assert!(morning.x > 0. && noon.x.abs() < 1e-6 && evening.x < 0.);
        assert!(noon.y > morning.y && noon.y > evening.y);
    }

    #[test]
    fn each_cascade_tracks_the_sun_and_snaps_to_whole_texels() {
        let focus = Vec3::new(123., 4., -98.);
        for sun in [6., 8., 12., 17., 18.].map(sun_direction) {
            assert!(sun.is_normalized() && sun.y >= 0.);
            let right = Vec3::Y.cross(sun).normalize();
            for radius in [12., 60., 300.] {
                let vp = cascade(focus, radius, sun);
                let center = vp.project_point3(focus);
                assert!(center.length() < 0.001);
                let delta = vp.project_point3(focus + sun) - center;
                assert!(delta.truncate().length() < 1e-5 && delta.z < 0.);

                let texel = right * (2. * radius / SIZE as f32);
                let grid = cascade(Vec3::ZERO, radius, sun);
                assert_eq!(grid, cascade(texel * 0.49, radius, sun));
                let moved = cascade(texel * 0.51, radius, sun);
                assert!((moved.w_axis.x + 2. / SIZE as f32).abs() < 1e-6);
            }
        }
    }
}
