//! A flat-ground driving model with tyre grip and sprung body lean.

use glam::Vec3;

pub const CAR_MASS_KG: f32 = 1230.0;

#[derive(Default, Clone, Copy)]
pub struct CarInput {
    /// Positive drives forward; negative brakes, then reverses.
    pub throttle: f32,
    /// Positive steers left.
    pub steer: f32,
    pub handbrake: bool,
}

pub struct Car {
    pub position: Vec3,
    pub yaw: f32,
    pub velocity: Vec3,
    pub roll: f32,
    pub pitch: f32,
    roll_rate: f32,
    pitch_rate: f32,
    reverse_delay: f32,
}

impl Car {
    pub fn new(position: Vec3, yaw: f32) -> Self {
        Self {
            position: Vec3::new(position.x, 0.0, position.z),
            yaw,
            velocity: Vec3::ZERO,
            roll: 0.0,
            pitch: 0.0,
            roll_rate: 0.0,
            pitch_rate: 0.0,
            reverse_delay: 0.0,
        }
    }

    pub fn speed(&self) -> f32 {
        self.velocity.length()
    }

    pub fn forward(&self) -> Vec3 {
        Vec3::new(-self.yaw.sin(), 0.0, -self.yaw.cos())
    }

    pub fn step(&mut self, input: &CarInput, dt: f32) {
        if !dt.is_finite() || dt <= 0.0 {
            return;
        }
        self.position.y = 0.0;
        self.velocity.y = 0.0;

        // Small steps keep the tyres and body springs stable on slow frames.
        let steps = (dt * 120.0).ceil() as u32;
        let h = dt / steps as f32;
        for _ in 0..steps {
            self.advance(input, h);
        }
    }

    fn advance(&mut self, input: &CarInput, dt: f32) {
        let throttle = input.throttle.clamp(-1.0, 1.0);
        let steer = input.steer.clamp(-1.0, 1.0);
        let speed = self.speed();
        let along = self.velocity.dot(self.forward());
        self.yaw += steer * 0.07 * along / (1.0 + (speed / 20.0).powi(2)) * dt;

        let forward = self.forward();
        let left = forward.cross(Vec3::NEG_Y);
        let longitudinal = self.velocity.dot(forward);
        let lateral = self.velocity.dot(left);

        // Releasing and pressing again selects reverse immediately at rest.
        // A held brake pauses at the stop so it doesn't instantly back up.
        let drive = if throttle >= 0.0 {
            self.reverse_delay = 0.0;
            5.8 * throttle * dt
        } else if longitudinal > 0.01 {
            self.reverse_delay = 2.5;
            (10.0 * throttle * dt).max(-longitudinal)
        } else if self.reverse_delay > 0.0 {
            self.reverse_delay -= dt;
            -longitudinal
        } else {
            3.0 * throttle * dt
        };

        // Quadratic drag balances full forward power at about 80 m/s.
        let drag = 1.0 + (5.8 / (80.0 * 80.0)) * speed * dt;
        let grip: f32 = if input.handbrake { 0.8 } else { 8.0 };
        let next_longitudinal = (longitudinal + drive) / drag;
        let next_lateral = lateral * (-grip * dt).exp() / drag;
        self.velocity = forward * next_longitudinal + left * next_lateral;
        self.position += self.velocity * dt;

        let roll_target = -0.015 * (next_lateral - lateral) / dt;
        let pitch_target = 0.010 * (next_longitudinal - longitudinal) / dt;
        spring(&mut self.roll, &mut self.roll_rate, roll_target, dt);
        spring(&mut self.pitch, &mut self.pitch_rate, pitch_target, dt);
    }
}

fn spring(angle: &mut f32, rate: &mut f32, target: f32, dt: f32) {
    let target = target.clamp(-0.10, 0.10);
    *rate += (64.0 * (target - *angle) - 13.0 * *rate) * dt;
    *angle = (*angle + *rate * dt).clamp(-0.11, 0.11);
}
