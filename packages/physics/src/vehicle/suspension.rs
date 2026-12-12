use super::{patch, Quat, Vec3, Vehicle, GRAVITY, HEIGHT, MASS, R};
use kage_core::sim::{Ground, Surface};

const DROOP: f32 = 0.17;

impl Vehicle {
    pub(super) fn suspension(&mut self, ground: &dyn Ground) -> [(Vec3, f32); 4] {
        let mut road = [(Vec3::Y, 1.); 4];
        let up = self.rot * Vec3::Y;
        for (i, w) in self.wheels.iter_mut().enumerate() {
            let rest = self.pos + self.rot * patch(i);
            w.contact = None;
            w.compression = 0.;
            w.load = 0.;
            w.centre = rest + up * (R - DROOP);
            if up.y < 0.25 {
                continue;
            }
            // Intersect the local tangent plane, then refine on the height field.
            let mut point = rest;
            for _ in 0..3 {
                let c = ground.contact(point.x, point.z);
                let slope = up.dot(c.normal).max(0.2);
                point += up * ((c.height - point.y) * c.normal.y / slope);
            }
            let travel = (point - rest).dot(up);
            if !travel.is_finite() || travel < -DROOP {
                continue;
            }
            let c = ground.contact(point.x, point.z);
            if !c.normal.is_finite() {
                continue;
            }
            road[i] = (
                c.normal,
                match c.surface {
                    Surface::Grass => 0.58,
                    Surface::Sand => 0.42,
                    Surface::Water => 0.25,
                    _ => 1.,
                },
            );
            w.contact = Some(point);
            w.compression = DROOP + travel.min(0.14);
            w.centre = rest + up * (R + travel.min(0.14));
            let velocity = self.vel + (self.rot * self.rates).cross(point - self.pos);
            let rate = -velocity.dot(c.normal);
            let damping = if rate > 0. { 3900. } else { 4900. };
            let spring = MASS * GRAVITY * 0.25 + 23500. * self.tuning.springs * travel;
            let bump = (travel - 0.115).max(0.) * 155000.;
            w.load = spring.max(0.) + damping * self.tuning.damping * rate + bump;
        }
        for i in [0, 2] {
            let difference = self.wheels[i].compression - self.wheels[i + 1].compression;
            let bar = if i == 0 { 4700. } else { 3100. };
            let transfer = difference * bar * self.tuning.anti_roll;
            self.wheels[i].load += transfer;
            self.wheels[i + 1].load -= transfer;
        }
        for w in &mut self.wheels {
            w.load = if w.contact.is_some() {
                w.load.clamp(0., 60000.)
            } else {
                0.
            };
        }
        road
    }

    pub(super) fn floor(&mut self, ground: &dyn Ground, dt: f32) {
        let up = self.rot * Vec3::Y;
        let height = ground.contact(self.pos.x, self.pos.z).height;
        let inverted = up.y < 0.25;
        let limit = height + if inverted { 0.86 } else { 0.265 };
        if self.pos.y <= limit && limit.is_finite() {
            self.pos.y = limit;
            self.vel.y = self.vel.y.max(0.);
            if inverted {
                self.vel *= 1. - 3. * dt;
                self.rates *= 1. - 5. * dt;
            }
        }
        if inverted && self.speed() < 0.5 {
            self.inverted += dt;
            if self.inverted >= 3. {
                self.rot = Quat::from_rotation_y(self.yaw());
                self.pos.y = height + HEIGHT;
                self.rates = Vec3::ZERO;
                self.vel = Vec3::ZERO;
            }
        } else {
            self.inverted = 0.;
        }
    }
}
