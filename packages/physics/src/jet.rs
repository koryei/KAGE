//! Assisted VTOL flight. The origin is at the wheels, with forward along -Z.

use std::f32::consts::TAU;

use glam::{Quat, Vec3};
use kage_core::sim::{Event, Ground, Scenery};

#[derive(Clone, Copy, Debug, Default)]
pub struct JetInput {
    /// Zero commands a powered hover, one commands full forward thrust.
    pub throttle: f32,
    /// Signed climb and steering commands in -1..=1.
    pub climb: f32,
    pub turn: f32,
}

pub struct Jet {
    position: Vec3,
    velocity: Vec3,
    yaw: f32,
    pitch: f32,
    bank: f32,
    power: f32,
    landed: bool,
}

impl Jet {
    pub fn new(position: Vec3, yaw: f32) -> Self {
        Self {
            position,
            velocity: Vec3::ZERO,
            yaw,
            pitch: 0.0,
            bank: 0.0,
            power: 0.0,
            landed: position.y <= 0.0,
        }
    }

    pub fn position(&self) -> Vec3 {
        self.position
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

    pub fn orientation(&self) -> Quat {
        Quat::from_rotation_y(self.yaw)
            * Quat::from_rotation_x(self.pitch)
            * Quat::from_rotation_z(self.bank)
    }

    pub fn landed(&self) -> bool {
        self.landed
    }

    pub fn step(&mut self, input: &JetInput, dt: f32, scenery: &mut Scenery<'_>) -> Vec<Event> {
        let mut events = Vec::new();
        if !dt.is_finite() || dt <= 0.0 {
            return events;
        }
        // Sample terrain often enough to cover only a few metres at Mach 1.
        let mut remaining = dt.min(30.0);
        while remaining > 0.0 {
            let h = remaining.min(1.0 / 120.0);
            self.fly(input, h);
            self.position += self.velocity * h;
            self.touch_down(scenery.ground, &mut events);
            remaining -= h;
        }
        events
    }

    fn fly(&mut self, input: &JetInput, dt: f32) {
        let climb = input.climb.clamp(-1.0, 1.0);
        let turn = input.turn.clamp(-1.0, 1.0);
        self.power += (input.throttle.clamp(0.0, 1.0) - self.power) * dt * 2.0;

        // Wings take over gradually so rotating the nozzles never drops the jet.
        let horizontal = Vec3::new(self.velocity.x, 0.0, self.velocity.z);
        let speed = horizontal.length();
        let wing = (speed / 90.0).min(1.0).powi(2);
        let lift = 9.81 * wing;
        let target = climb * (4.0 + 56.0 * wing);
        let correction = ((target - self.velocity.y) * 3.0).clamp(-9.81, 18.0);
        let vertical_thrust = (9.81 - lift + correction).max(0.0);
        self.velocity.y += correction * dt;

        // Reserve thrust for lift before spending the rest on acceleration.
        let available = (36.0_f32.powi(2) - vertical_thrust.powi(2)).sqrt();
        let forward = Quat::from_rotation_y(self.yaw) * Vec3::NEG_Z;
        let drift = horizontal - forward * horizontal.dot(forward);
        let drag = horizontal * (0.00018 * speed);
        let brake = horizontal.clamp_length_max(24.0) * (1.0 - self.power);
        self.velocity += (forward * (available * self.power) - drag - brake - drift * 2.0) * dt;

        // Limit turn rate at speed to keep sideways acceleration manageable.
        self.bank += (turn * wing - self.bank) * 3.0 * dt;
        self.yaw = (self.yaw + turn * dt * 32.0 / (32.0 + speed)) % TAU;
        let nose = 0.22 * climb * wing - 0.12 * self.power * (1.0 - wing);
        self.pitch += (nose - self.pitch) * 3.0 * dt;
    }

    fn touch_down(&mut self, ground: &dyn Ground, events: &mut Vec<Event>) {
        let floor = ground.contact(self.position.x, self.position.z).height;
        self.landed = self.position.y <= floor && self.velocity.y <= 0.0;
        self.position.y = self.position.y.max(floor);
        if self.landed {
            if self.velocity.y < -6.0 || self.speed() > 12.0 {
                events.push(Event::Crash {
                    position: self.position,
                    speed: self.speed(),
                });
            }
            self.velocity = Vec3::ZERO;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kage_core::sim::FlatGround;

    fn step(jet: &mut Jet, input: JetInput, seconds: f32) {
        let mut scenery = Scenery {
            ground: &FlatGround,
            solids: &[],
            breakables: &mut [],
        };
        assert!(jet.step(&input, seconds, &mut scenery).is_empty());
    }

    #[test]
    fn take_off_hover_and_land() {
        let mut jet = Jet::new(Vec3::ZERO, 0.0);
        let mut input = JetInput {
            climb: 1.0,
            ..JetInput::default()
        };
        step(&mut jet, input, 4.0);
        assert!(!jet.landed());
        input.climb = 0.0;
        step(&mut jet, input, 2.0);
        let height = jet.altitude(&FlatGround);
        assert!(height > 12.0);
        step(&mut jet, input, 20.0);
        assert!((jet.altitude(&FlatGround) - height).abs() < 0.05);
        input.climb = -1.0;
        step(&mut jet, input, 6.0);
        assert!(jet.landed());
        assert_eq!(jet.position(), Vec3::ZERO);
    }

    #[test]
    fn supersonic_at_altitude() {
        let mut jet = Jet::new(Vec3::Y * 2000.0, 0.0);
        let input = JetInput {
            throttle: 1.0,
            ..JetInput::default()
        };
        step(&mut jet, input, 20.0);
        assert!(-jet.velocity().z > 343.0);
        assert!((jet.position().y - 2000.0).abs() < 0.1);
    }

    #[test]
    fn smooth_transition_in_both_directions() {
        let mut jet = Jet::new(Vec3::Y * 500.0, 0.0);
        for throttle in [1.0, 0.0] {
            let input = JetInput {
                throttle,
                ..JetInput::default()
            };
            for _ in 0..1200 {
                let velocity = jet.velocity();
                let attitude = jet.orientation();
                step(&mut jet, input, 1.0 / 60.0);
                assert!(jet.velocity().distance(velocity) < 1.0);
                assert!(jet.orientation().angle_between(attitude) < 0.02);
            }
        }
        assert!(jet.speed() < 1.0);
    }

    #[test]
    fn identical_inputs_replay_exactly() {
        let replay = || {
            let mut jet = Jet::new(Vec3::Y * 100.0, 0.3);
            let input = JetInput {
                throttle: 0.8,
                climb: 0.4,
                turn: -0.6,
            };
            step(&mut jet, input, 8.0);
            (jet.position(), jet.velocity(), jet.orientation())
        };
        assert_eq!(replay(), replay());
    }
}
