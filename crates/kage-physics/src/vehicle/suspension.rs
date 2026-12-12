//! Springs, dampers and anti-roll bars: how much weight each wheel carries.

use super::{patch, Vehicle, HEIGHT, MASS, R};
use glam::Quat;

const GRAVITY_M_S2: f32 = super::GRAVITY;
const SPRING: f32 = 27000.0;

impl Vehicle {
    pub(super) fn suspension(&mut self) -> [f32; 4] {
        let mut loads = [0.0; 4];
        let rot = Quat::from_rotation_y(self.yaw());
        for (i, w) in self.wheels.iter_mut().enumerate() {
            let p = patch(i);
            let static_load = MASS * GRAVITY_M_S2 * (if i < 2 { 1.22 } else { 1.38 }) / 5.2;
            let distance = self.pos.y + self.angles.z * p.x - self.angles.x * p.z;
            let travel = HEIGHT + static_load / SPRING - distance;
            w.compression = travel.clamp(0.0, 0.22);
            w.centre = self.pos + rot * p;
            w.centre.y = R + (-travel).max(0.0);
            if travel <= 0.0 {
                continue;
            }
            let rate = -self.vel.y - self.rates.z * p.x + self.rates.x * p.z;
            let damper = if rate > 0.0 { 2450.0 } else { 3500.0 };
            loads[i] = SPRING * w.compression + damper * rate + 150000.0 * (travel - 0.22).max(0.0);
        }
        for i in [0, 2] {
            let bar = if i == 0 { 4700.0 } else { 3100.0 };
            let difference = self.wheels[i].compression - self.wheels[i + 1].compression;
            if self.wheels[i].compression > 0.0 {
                loads[i] += bar * difference;
            }
            if self.wheels[i + 1].compression > 0.0 {
                loads[i + 1] -= bar * difference;
            }
        }
        loads.map(|f| f.max(0.0))
    }
}
