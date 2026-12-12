//! Flat-road chassis. Forces and moments use yaw-local axes, with small
//! pitch and roll for suspension travel. Translation stays in world axes.
mod collision;
#[cfg(test)]
mod collision_tests;
mod drivetrain;
mod input;
mod tyres;

use glam::{Quat, Vec3};
pub use input::CarInput;

const MASS: f32 = 1230.0;
const R: f32 = 0.34;
const HEIGHT: f32 = 0.45;
const GRAVITY: f32 = 9.81;
const SPRING: f32 = 27000.0;
const YAW_INERTIA: f32 = 2050.0;
const STEP: f32 = 1.0 / 240.0;

#[derive(Clone, Copy, Debug, Default)]
pub struct WheelState {
    pub centre: Vec3,
    pub steer_angle: f32,
    pub spin_angle: f32,
    pub compression: f32,
    pub slipping: bool,
}

#[derive(Clone)]
pub struct Vehicle {
    pos: Vec3,
    vel: Vec3,
    angles: Vec3,
    rates: Vec3,
    steer: f32,
    wheels: [WheelState; 4],
    engine: drivetrain::Engine,
}

// Contact patches relative to the slightly rearward mass centre.
fn patch(i: usize) -> Vec3 {
    let x = if i.is_multiple_of(2) { -0.825 } else { 0.825 };
    Vec3::new(x, -HEIGHT, if i < 2 { -1.38 } else { 1.22 })
}

impl Vehicle {
    pub fn new(position: Vec3, yaw: f32) -> Self {
        let pos = Vec3::new(position.x, HEIGHT + position.y.max(0.0), position.z)
            + Quat::from_rotation_y(yaw) * Vec3::Z * 0.08;
        let mut car = Self {
            pos,
            vel: Vec3::ZERO,
            angles: Vec3::Y * yaw,
            rates: Vec3::ZERO,
            steer: 0.0,
            wheels: [WheelState::default(); 4],
            engine: drivetrain::Engine::default(),
        };
        car.suspension();
        car
    }

    pub fn position(&self) -> Vec3 {
        Vec3::new(self.pos.x, 0.0, self.pos.z) + self.forward() * 0.08
    }
    pub fn orientation(&self) -> Quat {
        Quat::from_rotation_y(self.yaw())
            * Quat::from_rotation_x(self.angles.x)
            * Quat::from_rotation_z(self.angles.z)
    }
    pub fn velocity(&self) -> Vec3 {
        self.vel
    }
    pub fn speed(&self) -> f32 {
        self.vel.length()
    }
    pub fn forward(&self) -> Vec3 {
        Quat::from_rotation_y(self.yaw()) * Vec3::NEG_Z
    }
    pub fn yaw(&self) -> f32 {
        self.angles.y
    }
    pub fn gear(&self) -> i8 {
        self.engine.gear
    }
    pub fn rpm(&self) -> f32 {
        self.engine.rpm
    }
    /// Front left, front right, rear left, rear right.
    pub fn wheels(&self) -> [WheelState; 4] {
        self.wheels
    }

    pub fn step(&mut self, input: &CarInput, dt: f32) {
        self.step_with_colliders(input, dt, &[]);
    }

    /// Use instead of `step` each frame for buildings and posts. At 85 m/s
    /// each physics step travels at most 0.355 m before checking contacts.
    pub fn step_with_colliders(&mut self, input: &CarInput, dt: f32, boxes: &[(Vec3, Vec3)]) {
        if !dt.is_finite() || dt <= 0.0 {
            return;
        }
        let count = (dt / STEP).ceil() as u32;
        for _ in 0..count {
            self.advance(input, dt / count as f32);
            self.collide(boxes);
        }
        self.suspension();
    }

    fn suspension(&mut self) -> [f32; 4] {
        let mut loads = [0.0; 4];
        let rot = Quat::from_rotation_y(self.yaw());
        for (i, w) in self.wheels.iter_mut().enumerate() {
            let p = patch(i);
            let static_load = MASS * GRAVITY * (if i < 2 { 1.22 } else { 1.38 }) / 5.2;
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

    fn advance(&mut self, input: &CarInput, dt: f32) {
        let rot = Quat::from_rotation_y(self.yaw());
        let v = rot.conjugate() * self.vel;
        let planar = Vec3::new(v.x, 0.0, v.z);
        let speed = planar.length();
        let lock = 0.56 / (1.0 + 0.009 * speed * speed);
        self.steer += (lock * input.steer.clamp(-1.0, 1.0) - self.steer) * 6.0 * dt;
        let (drive, brake) = self.engine.update(input.throttle, -v.z, dt);
        let mut force =
            -planar * (0.48 * speed + 2.0) - Vec3::Y * (MASS * GRAVITY + 0.23 * speed * speed);
        let mut moment = Vec3::ZERO;
        for (i, load) in self.suspension().into_iter().enumerate() {
            let p = patch(i);
            let velocity = planar + (Vec3::Y * self.rates.y).cross(p);
            let front = i < 2;
            let w = &mut self.wheels[i];
            w.steer_angle = if front { self.steer } else { 0.0 };
            let torque_force = if front { 0.0 } else { drive * 0.5 };
            let braking = brake * if front { 3920.0 } else { 2180.0 };
            let f = tyres::contact(
                w,
                velocity,
                load,
                torque_force,
                braking,
                !front,
                input.handbrake && !front,
                dt,
            ) + Vec3::Y * load;
            force += f;
            moment += p.cross(f);
        }
        self.vel += rot * force * (dt / MASS);
        self.rates += moment / Vec3::new(1850.0, YAW_INERTIA, 490.0) * dt;
        if speed < 0.035 && drive == 0.0 && self.rates.y.abs() < 0.04 {
            self.vel.x = 0.0;
            self.vel.z = 0.0;
            self.rates.y = 0.0;
        }
        self.pos += self.vel * dt;
        self.angles += self.rates * dt;
    }
}
