use glam::{Mat4, Vec3};
use kage_core::sim::Ground;
use web_sys::{UrlSearchParams, Window};

pub struct Camera {
    mode: Option<String>,
    anchor: Vec3,
    yaw: f32,
    shake: f32,
    /// How much of the way out to its usual spot the chase camera is (0 to 1).
    reach: f32,
}

/// How far along the line from `from` to `to` (0 to 1) it first enters a
/// building. Thin things such as posts and tree trunks are looked past.
fn clear_fraction(from: Vec3, to: Vec3, solids: &[(Vec3, Vec3)]) -> f32 {
    let step = to - from;
    solids
        .iter()
        .filter(|(low, high)| high.x - low.x > 1.5 && high.z - low.z > 1.5)
        .filter_map(|&(low, high)| {
            let a = (low - from) / step;
            let b = (high - from) / step;
            let enter = a.min(b).max_element();
            let leave = a.max(b).min_element();
            (enter <= leave && (0.0..1.0).contains(&enter)).then_some(enter)
        })
        .fold(1.0, f32::min)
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
            reach: 1.0,
        }
    }

    pub fn hit(&mut self) {
        self.shake = 0.32;
    }

    pub fn reset(&mut self, anchor: Vec3) {
        self.anchor = anchor;
        self.shake = 0.0;
        self.yaw = 0.0;
        self.reach = 1.0;
    }

    pub fn view(
        &mut self,
        (pos, yaw, speed, flying): (Vec3, f32, f32, bool),
        ground: &dyn Ground,
        solids: &[(Vec3, Vec3)],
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
                // Move in at once when a wall comes between, ease back out after.
                let clear = (clear_fraction(center, eye, solids) - 0.06).max(0.2);
                self.reach = if clear < self.reach {
                    clear
                } else {
                    self.reach + (clear - self.reach) * (1.0 - (-3.0 * dt).exp())
                };
                (center.lerp(eye, self.reach), center, 60.0 + speed * 6.0)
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

#[test]
fn a_wall_behind_the_car_pulls_the_camera_in() {
    let wall = [(Vec3::new(-5., 0., 3.), Vec3::new(5., 4., 8.))];
    let from = Vec3::Y;
    let to = Vec3::new(0., 2., 6.);
    assert!((clear_fraction(from, to, &wall) - 0.5).abs() < 0.01);
    assert_eq!(clear_fraction(from, to, &[]), 1.0);
}
