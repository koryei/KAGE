use glam::{Mat4, Vec3};
use kage_core::sim::Ground;
use web_sys::{UrlSearchParams, Window};

pub struct Camera {
    mode: Option<String>,
    anchor: Vec3,
    yaw: f32,
    shake: f32,
}

impl Camera {
    pub fn new(window: &Window, anchor: Vec3) -> Self {
        let query = window.location().search().unwrap_or_default();
        let mode = UrlSearchParams::new_with_str(&query)
            .ok()
            .and_then(|p| p.get("cam"));
        Self {
            mode,
            anchor,
            shake: 0.0,
            yaw: 0.0,
        }
    }

    pub fn hit(&mut self) {
        self.shake = 0.32;
    }

    pub fn reset(&mut self, anchor: Vec3) {
        self.anchor = anchor;
        self.shake = 0.0;
        self.yaw = 0.0;
    }

    pub fn view(
        &mut self,
        (pos, yaw, speed, flying): (Vec3, f32, f32, bool),
        ground: &dyn Ground,
        dt: f32,
        aspect: f32,
    ) -> (Mat4, Vec3) {
        let forward = Vec3::new(-yaw.sin(), 0., -yaw.cos());
        let center = pos + Vec3::Y * 0.8;
        let low = pos + Vec3::Y * 1.4;
        let (eye, target, fov) = match self.mode.as_deref() {
            Some("side") => (low + Vec3::Y.cross(forward) * 7.0, center, 60.0),
            Some("front") => (low + forward * 7.0, center, 60.0),
            Some("high") => (pos + (Vec3::Y - forward) * 30.0, center, 60.0),
            _ => {
                // Take the shortest turn across the yaw wrap.
                let delta = yaw - self.yaw;
                self.yaw += delta.sin().atan2(delta.cos()) * (1.0 - (-7.0 * dt).exp());
                self.anchor = self.anchor.lerp(pos, 1.0 - (-18.0 * dt).exp());
                self.anchor = pos + (self.anchor - pos).clamp_length_max(1.2);
                let speed = (speed / 45.0).min(1.0);
                let back = Vec3::new(self.yaw.sin(), 0.0, self.yaw.cos());
                let eye = self.anchor
                    + back * (if flying { 16. } else { 6.2 + speed })
                    + Vec3::Y * if flying { 5. } else { 1.75 };
                (eye, center, 60.0 + speed * 6.0)
            }
        };
        let t = self.shake;
        self.shake = (t - dt).max(0.0);
        let mut eye = eye + Vec3::new((91.0 * t).sin(), (73.0 * t).sin(), 0.0) * (0.32 * t);
        eye.y = eye.y.max(ground.contact(eye.x, eye.z).height + 0.8);
        let view = Mat4::look_at_rh(eye, target, Vec3::Y);
        let projection = Mat4::perspective_rh_gl(fov.to_radians(), aspect, 0.1, 1500.0);
        (projection * view, eye)
    }
}
