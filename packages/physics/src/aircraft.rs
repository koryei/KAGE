//! Arcade helicopter flight, with the origin at the bottom of the skids.

use std::f32::consts::TAU;

use glam::{Quat, Vec3};
use kage_core::sim::{Event, Ground, Scenery};

#[derive(Clone, Copy, Debug, Default)]
pub struct HeliInput {
    pub pitch: f32,
    pub turn: f32,
    pub climb: f32,
}

pub struct Helicopter {
    position: Vec3,
    velocity: Vec3,
    yaw: f32,
    pitch: f32,
    bank: f32,
    running: bool,
    rotor_speed: f32,
    rotor_angle: f32,
    landed: bool,
}

impl Helicopter {
    pub fn new(position: Vec3, yaw: f32) -> Self {
        Self {
            position,
            velocity: Vec3::ZERO,
            yaw,
            pitch: 0.0,
            bank: 0.0,
            running: false,
            rotor_speed: 0.0,
            rotor_angle: 0.0,
            landed: position.y <= 0.0,
        }
    }

    pub fn set_running(&mut self, running: bool) {
        self.running = running;
    }

    pub fn position(&self) -> Vec3 {
        self.position
    }

    pub fn orientation(&self) -> Quat {
        Quat::from_rotation_y(self.yaw)
            * Quat::from_rotation_x(self.pitch)
            * Quat::from_rotation_z(self.bank)
    }

    pub fn velocity(&self) -> Vec3 {
        self.velocity
    }

    pub fn speed(&self) -> f32 {
        self.velocity.length()
    }

    pub fn altitude(&self, ground: &dyn Ground) -> f32 {
        let p = self.position;
        (p.y - ground.contact(p.x, p.z).height).max(0.0)
    }

    pub fn rotor_angle(&self) -> f32 {
        self.rotor_angle
    }

    pub fn rotor_speed(&self) -> f32 {
        self.rotor_speed
    }

    pub fn landed(&self) -> bool {
        self.landed
    }

    pub fn step(&mut self, input: &HeliInput, dt: f32, scenery: &mut Scenery<'_>) -> Vec<Event> {
        let mut events = Vec::new();
        if !dt.is_finite() || dt <= 0.0 {
            return events;
        }
        // Keep each move shorter than the cabin, even on slow frames.
        let mut remaining = dt.min(30.0);
        while remaining > 0.0 {
            let h = remaining.min(1.0 / 90.0);
            self.fly(input, h, self.altitude(scenery.ground));
            self.position += self.velocity * h;
            for &(low, high) in scenery.solids {
                self.hit_box(low, high, &mut events);
            }
            self.resolve_ground(scenery.ground, &mut events);
            remaining -= h;
        }
        events
    }

    fn fly(&mut self, input: &HeliInput, dt: f32, height: f32) {
        let spool = if self.running { 0.25 } else { -0.35 };
        self.rotor_speed = (self.rotor_speed + spool * dt).clamp(0.0, 1.0);
        self.rotor_angle = (self.rotor_angle + self.rotor_speed * 36.0 * dt) % TAU;
        let powered = self.running && self.rotor_speed >= 0.95;
        let climb = input.climb.clamp(-1.0, 1.0);
        if powered {
            // Cushion descents near the ground without pushing a hover upwards.
            let cushion = (1.0 - height / 5.0).max(0.0);
            let target = 12.0 * climb + 2.0 * cushion * climb.abs();
            self.velocity.y += (target - self.velocity.y) * (3.5 * dt);
        } else {
            self.velocity.y = (self.velocity.y - 9.81 * dt).max(-55.0);
        }

        let flying = powered && (height > 0.0 || self.velocity.y > 0.0);
        let pitch = if flying {
            input.pitch.clamp(-1.0, 1.0)
        } else {
            0.0
        };
        let turn = if flying {
            input.turn.clamp(-1.0, 1.0)
        } else {
            0.0
        };
        self.pitch += (-0.32 * pitch - self.pitch) * (3.0 * dt);
        self.bank += (0.48 * turn - self.bank) * (3.5 * dt);
        self.yaw = (self.yaw + self.bank * 2.0 * dt) % TAU;

        let forward = Quat::from_rotation_y(self.yaw) * Vec3::NEG_Z;
        let horizontal = Vec3::new(self.velocity.x, 0.0, self.velocity.z);
        let along = horizontal.dot(forward);
        let drift = horizontal - forward * along;
        let thrust = if flying {
            -self.pitch * (70.0 / 0.32)
        } else {
            0.0
        };
        self.velocity += (forward * (thrust - along) * 0.38 - drift * 1.8) * dt;
    }

    fn resolve_ground(&mut self, ground: &dyn Ground, events: &mut Vec<Event>) {
        for axis in [0, 2] {
            if self.position[axis].abs() >= 899.9 {
                self.position[axis] = self.position[axis].clamp(-899.9, 899.9);
                if self.velocity[axis] * self.position[axis] > 0.0 {
                    self.velocity[axis] = 0.0;
                }
            }
        }
        let floor = ground.contact(self.position.x, self.position.z).height;
        self.landed = false;
        if self.position.y <= floor {
            self.position.y = floor;
            if self.velocity.y < -6.0 {
                self.bounce(Vec3::Y, events);
            } else if self.velocity.y <= 0.0 {
                self.velocity = Vec3::ZERO;
                self.landed = true;
            }
        } else if self.position.y >= floor + 250.0 {
            self.position.y = floor + 250.0;
            self.velocity.y = self.velocity.y.min(0.0);
        }
    }

    fn hit_box(&mut self, low: Vec3, high: Vec3, events: &mut Vec<Event>) {
        // Expand the obstacle by the cabin and push out through the nearest face.
        let min = low - Vec3::new(1.2, 2.6, 1.2);
        let max = high + Vec3::new(1.2, 0.0, 1.2);
        let mut depth = f32::INFINITY;
        let mut normal = Vec3::ZERO;
        for axis in 0..3 {
            let a = self.position[axis] - min[axis];
            let b = max[axis] - self.position[axis];
            if a <= 0.0 || b <= 0.0 {
                return;
            }
            if a.min(b) < depth {
                depth = a.min(b);
                normal = Vec3::ZERO;
                normal[axis] = if a < b { -1.0 } else { 1.0 };
            }
        }
        self.position += normal * (depth + 0.001);
        self.bounce(normal, events);
    }

    fn bounce(&mut self, normal: Vec3, events: &mut Vec<Event>) {
        let speed = -self.velocity.dot(normal);
        if speed > 0.0 {
            events.push(Event::Crash {
                position: self.position,
                speed,
            });
            self.velocity += normal * (1.35 * speed);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kage_core::sim::FlatGround;

    fn fly(heli: &mut Helicopter, pitch: f32, climb: f32, seconds: f32) -> Vec<Event> {
        let mut scenery = Scenery {
            ground: &FlatGround,
            solids: &[],
            breakables: &mut [],
        };
        heli.step(
            &HeliInput {
                pitch,
                climb,
                turn: 0.0,
            },
            seconds,
            &mut scenery,
        )
    }

    #[test]
    fn spool_hover_and_land() {
        let mut heli = Helicopter::new(Vec3::ZERO, 0.0);
        heli.set_running(true);
        fly(&mut heli, 0.0, 1.0, 3.0);
        assert!(heli.landed());
        fly(&mut heli, 0.0, 1.0, 2.0);
        assert!(heli.position().y > 5.0);
        fly(&mut heli, 0.0, 0.0, 2.0);
        let height = heli.position().y;
        fly(&mut heli, 0.0, 0.0, 5.0);
        assert!((heli.position().y - height).abs() < 0.1);
        assert!(fly(&mut heli, 0.0, -0.25, 10.0).is_empty());
        assert!(heli.landed());
    }

    #[test]
    fn forward_flight_and_hard_landing() {
        let mut heli = Helicopter::new(Vec3::ZERO, 0.0);
        heli.set_running(true);
        fly(&mut heli, 0.0, 1.0, 6.0);
        fly(&mut heli, 1.0, 0.0, 10.0);
        assert!(heli.velocity().z < -65.0);
        let events = fly(&mut heli, 0.0, -1.0, 4.0);
        assert!(matches!(events.first(), Some(Event::Crash { .. })));
        assert!(heli.orientation().is_finite() && heli.position().is_finite());
    }
}
