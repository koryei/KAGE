use glam::{Mat4, Vec3};
use kage_physics::drive::Car;
use web_sys::{UrlSearchParams, Window};

pub struct Camera {
    mode: Option<String>,
    anchor: Vec3,
    yaw: f32,
}

impl Camera {
    pub fn new(window: &Window) -> Self {
        let query = window.location().search().unwrap_or_default();
        let mode = UrlSearchParams::new_with_str(&query)
            .ok()
            .and_then(|p| p.get("cam"));
        Self {
            mode,
            anchor: Vec3::ZERO,
            yaw: 0.0,
        }
    }

    pub fn reset(&mut self) {
        self.anchor = Vec3::ZERO;
        self.yaw = 0.0;
    }

    pub fn view(&mut self, car: &Car, dt: f32, aspect: f32) -> (Mat4, Vec3) {
        let forward = car.forward();
        let center = car.position + Vec3::Y * 0.8;
        let low = car.position + Vec3::Y * 1.4;
        let (eye, target, fov) = match self.mode.as_deref() {
            Some("side") => (low + Vec3::Y.cross(forward) * 7.0, center, 60.0),
            Some("front") => (low + forward * 7.0, center, 60.0),
            Some("high") => (car.position + (Vec3::Y - forward) * 30.0, center, 60.0),
            _ => {
                // Take the shortest turn across the yaw wrap.
                let delta = car.yaw - self.yaw;
                self.yaw += delta.sin().atan2(delta.cos()) * (1.0 - (-7.0 * dt).exp());
                self.anchor = self.anchor.lerp(car.position, 1.0 - (-18.0 * dt).exp());
                let speed = (car.speed() / 45.0).min(1.0);
                let back = Vec3::new(self.yaw.sin(), 0.0, self.yaw.cos());
                let eye = self.anchor + back * (6.2 + speed) + Vec3::Y * 2.1;
                (eye, center, 60.0 + speed * 6.0)
            }
        };
        let view = Mat4::look_at_rh(eye, target, Vec3::Y);
        let projection = Mat4::perspective_rh_gl(fov.to_radians(), aspect, 0.1, 1500.0);
        (projection * view, eye)
    }
}
