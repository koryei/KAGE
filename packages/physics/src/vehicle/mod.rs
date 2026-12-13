mod collision;
#[cfg(test)]
mod collision_tests;
mod drivetrain;
mod input;
mod suspension;
mod tyres;

use glam::{Quat, Vec3};
pub use input::CarInput;

const MASS: f32 = 1650.0;
const R: f32 = 0.34;
const HEIGHT: f32 = 0.45;
const GRAVITY: f32 = 9.81;
const YAW_INERTIA: f32 = 2700.0;
const STEP: f32 = 1.0 / 240.0;

#[derive(Clone, Copy, Debug, Default)]
pub struct WheelState {
    pub centre: Vec3,
    pub steer_angle: f32,
    pub spin_angle: f32,
    pub compression: f32,
    pub contact: Option<Vec3>,
    pub load: f32,
    pub slip: f32,
    pub slipping: bool,
}

#[derive(Clone)]
pub struct Vehicle {
    pos: Vec3,
    vel: Vec3,
    rot: Quat,
    tuning: Tuning,
    dents: Vec<Dent>,
    health: f32,
    wet: bool,
    inverted: f32,
    rates: Vec3,
    lean: Vec3,
    lean_rate: Vec3,
    steer: f32,
    wheels: [WheelState; 4],
    engine: drivetrain::Engine,
}

use kage_core::sim::{Dent, Event, FlatGround, Scenery};

#[derive(Clone, Copy, Debug)]
pub struct Tuning {
    pub grip: f32,
    pub power: f32,
    pub brakes: f32,
    pub springs: f32,
    pub damping: f32,
    pub anti_roll: f32,
    pub steering: f32,
}
impl Default for Tuning {
    fn default() -> Self {
        Self {
            grip: 1.,
            power: 1.,
            brakes: 1.,
            springs: 1.,
            damping: 1.,
            anti_roll: 1.,
            steering: 1.,
        }
    }
}

fn patch(i: usize) -> Vec3 {
    let x = if i.is_multiple_of(2) { -0.83 } else { 0.83 };
    Vec3::new(x, -HEIGHT, if i < 2 { -1.32 } else { 1.32 })
}

impl Vehicle {
    pub fn new(position: Vec3, yaw: f32) -> Self {
        let pos = if position.is_finite() {
            position
        } else {
            Vec3::ZERO
        } + Vec3::Y * HEIGHT;
        let yaw = if yaw.is_finite() { yaw } else { 0.0 };
        let mut car = Self {
            pos,
            vel: Vec3::ZERO,
            rot: Quat::from_rotation_y(yaw),
            tuning: Tuning::default(),
            dents: Vec::new(),
            health: 1.,
            wet: false,
            inverted: 0.,
            rates: Vec3::ZERO,
            lean: Vec3::ZERO,
            lean_rate: Vec3::ZERO,
            steer: 0.0,
            wheels: [WheelState::default(); 4],
            engine: drivetrain::Engine::default(),
        };
        car.suspension(&FlatGround);
        car
    }

    pub fn position(&self) -> Vec3 {
        self.pos - self.rot * Vec3::Y * HEIGHT
    }
    pub fn orientation(&self) -> Quat {
        self.rot * Quat::from_scaled_axis(self.lean)
    }
    pub fn velocity(&self) -> Vec3 {
        self.vel
    }
    pub fn speed(&self) -> f32 {
        self.vel.length()
    }
    pub fn forward(&self) -> Vec3 {
        self.orientation() * Vec3::NEG_Z
    }
    pub fn yaw(&self) -> f32 {
        let f = self.forward();
        (-f.x).atan2(-f.z)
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
        self.drive(
            input,
            dt,
            &mut Scenery {
                ground: &FlatGround,
                solids: boxes,
                breakables: &mut [],
            },
        );
    }

    pub fn tuning(&self) -> Tuning {
        self.tuning
    }
    pub fn set_tuning(&mut self, mut t: Tuning) {
        for x in [
            &mut t.grip,
            &mut t.power,
            &mut t.brakes,
            &mut t.springs,
            &mut t.damping,
            &mut t.anti_roll,
            &mut t.steering,
        ] {
            *x = if x.is_nan() { 1. } else { x.clamp(0.3, 3.) };
        }
        self.tuning = t;
    }
    pub fn dents(&self) -> &[Dent] {
        &self.dents
    }
    pub fn health(&self) -> f32 {
        self.health
    }
    pub fn repair(&mut self) {
        self.health = 1.;
        self.dents.clear();
    }
    pub fn airborne(&self) -> bool {
        self.wheels.iter().all(|w| w.contact.is_none())
    }

    pub fn drive(&mut self, input: &CarInput, dt: f32, scene: &mut Scenery<'_>) -> Vec<Event> {
        let mut events = Vec::new();
        if !dt.is_finite() || dt <= 0. {
            return events;
        }
        let dt = dt.min(60.);
        let count = (dt / STEP).ceil() as u32;
        for _ in 0..count {
            self.advance(input, dt / count as f32, scene, &mut events);
            self.resolve(scene, &mut events);
        }
        self.suspension(scene.ground);
        events
    }

    fn advance(&mut self, input: &CarInput, dt: f32, scene: &Scenery<'_>, events: &mut Vec<Event>) {
        let rot = self.rot;
        let v = rot.conjugate() * self.vel;
        let speed = v.length();
        let lock = 0.56 * self.tuning.steering / (1. + 0.009 * speed * speed);
        let axis = |x: f32| if x.is_finite() { x.clamp(-1., 1.) } else { 0. };
        self.steer += (lock * axis(input.steer) - self.steer) * 6. * dt;
        let (drive, brake) = self.engine.update(axis(input.throttle), -v.z, dt);
        let mut force = -self.vel * (0.51 * speed + 2.) - Vec3::Y * MASS * GRAVITY;
        let mut traction = Vec3::ZERO;
        let mut moment = Vec3::ZERO;
        let contacts = self.suspension(scene.ground);
        let mut wet = false;
        for (i, (normal, grip)) in contacts.into_iter().enumerate() {
            let w = &mut self.wheels[i];
            let rear = i >= 2;
            w.steer_angle = if rear { 0. } else { self.steer };
            let Some(point) = w.contact else {
                w.slipping = false;
                w.slip = 0.;
                continue;
            };
            if grip == 0.25 {
                if !wet && !self.wet {
                    events.push(Event::Splash { position: point });
                }
                wet = true;
            }
            let arm = point - self.pos;
            let velocity = self.vel + (rot * self.rates).cross(arm);
            let up = rot.conjugate() * normal;
            let local = rot.conjugate() * (velocity - normal * velocity.dot(normal));
            let demand = tyres::Demand {
                rear,
                locked: rear && input.handbrake,
                drive: if rear {
                    drive * self.tuning.power * 0.5
                } else {
                    0.
                },
                brake: brake * self.tuning.brakes * if rear { 3100. } else { 5100. },
            };
            let tyre = tyres::contact(w, local, w.load * grip * self.tuning.grip, demand, dt);
            let tangent = tyre - up * tyre.dot(up);
            traction += tangent;
            let f = normal * w.load + rot * tangent;
            force += f;
            moment += arm.cross(f);
        }
        self.wet = wet;
        // Spring the visible body separately so it cannot unload a wheel on a crest.
        // Only tyre forces drive it, not gravity or landing shocks. The springs
        // already lean the car, so this only adds a little weight on top, and it
        // is damped enough to move over once and settle instead of wobbling.
        let accel = traction / MASS;
        let pitch = (-0.0012 * accel.z).clamp(-0.012, 0.009);
        let roll = (0.0015 * accel.x).clamp(-0.01, 0.01);
        let target = Vec3::new(pitch, 0., roll);
        self.lean_rate += ((target - self.lean) * 144. - self.lean_rate * 17.) * dt;
        self.lean += self.lean_rate * dt;
        let inertia = Vec3::new(2350., YAW_INERTIA, 680.);
        let gyro = self.rates.cross(inertia * self.rates);
        self.rates += (rot.conjugate() * moment - gyro) / inertia * dt;
        self.rates = self.rates.clamp_length_max(8.);
        self.vel += force * (dt / MASS);
        if speed < 0.035 && drive == 0. && !self.airborne() {
            self.vel.x = 0.;
            self.vel.z = 0.;
        }
        self.pos += self.vel * dt;
        self.rot = (rot * Quat::from_scaled_axis(self.rates * dt)).normalize();
        self.floor(scene.ground, dt);
    }
}
