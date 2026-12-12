//! A simple rigid body: a point mass that forces can push around.
//!
//! There is no gravity built in on purpose. A game has different gravity in
//! different places (a car on a hill, a jet pulling out of a dive), so the
//! caller adds gravity as an ordinary force and decides how strong it is.

use glam::Vec3;

/// A point mass with a velocity, moved by forces.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RigidBody {
    pub position: Vec3,
    pub velocity: Vec3,
    pub mass_kg: f32,
}

impl RigidBody {
    /// A new body at `position`, at rest, weighing `mass_kg`.
    ///
    /// A mass of zero or less has no meaning: dividing a force by it would
    /// give an infinite or backwards acceleration, so it panics right here
    /// instead of turning into NaN movement later.
    pub fn new(position: Vec3, mass_kg: f32) -> RigidBody {
        assert!(
            mass_kg > 0.0,
            "RigidBody needs a mass greater than zero kilograms, got {mass_kg} kg"
        );

        RigidBody {
            position,
            velocity: Vec3::ZERO,
            mass_kg,
        }
    }

    /// Push the body for `dt` seconds with `force_newtons`.
    ///
    /// The force changes the velocity at once (mass resists, speed is
    /// force over mass times time), so a following `integrate` moves the body
    /// at the new speed. That order, speed first and then position, is
    /// semi-implicit Euler: it is the stable choice for a game loop.
    pub fn apply_force(&mut self, force_newtons: Vec3, dt: f32) {
        let acceleration = force_newtons / self.mass_kg;
        self.velocity += acceleration * dt;
    }

    /// Move the body for `dt` seconds at its current velocity.
    pub fn integrate(&mut self, dt: f32) {
        self.position += self.velocity * dt;
    }
}

#[cfg(test)]
mod tests {
    use super::RigidBody;
    use glam::Vec3;

    /// One simulated second at 240 steps, with gravity as the only force.
    #[test]
    fn gravity_for_one_second_falls_at_the_right_speed_and_height() {
        let mass_kg = 1650.0;
        let mut body = RigidBody::new(Vec3::ZERO, mass_kg);
        let gravity = Vec3::new(0.0, -9.81 * mass_kg, 0.0);

        let dt = 1.0 / 240.0;
        for _ in 0..240 {
            body.apply_force(gravity, dt);
            body.integrate(dt);
        }

        assert!(
            (body.velocity.y - -9.81).abs() < 0.05,
            "velocity.y was {}, expected about -9.81",
            body.velocity.y
        );
        assert!(
            (body.position.y - -4.905).abs() < 0.1,
            "position.y was {}, expected about -4.905",
            body.position.y
        );
    }

    #[test]
    fn no_force_keeps_the_velocity_constant() {
        let mut body = RigidBody::new(Vec3::new(1.0, 2.0, 3.0), 80.0);
        body.velocity = Vec3::new(4.0, 0.0, -1.5);

        for _ in 0..60 {
            body.apply_force(Vec3::ZERO, 1.0 / 128.0);
            body.integrate(1.0 / 128.0);
        }

        assert_eq!(body.velocity, Vec3::new(4.0, 0.0, -1.5));
    }

    #[test]
    fn force_pushes_harder_on_a_lighter_body() {
        let force = Vec3::new(10.0, 0.0, 0.0);
        let mut heavy = RigidBody::new(Vec3::ZERO, 10.0);
        let mut light = RigidBody::new(Vec3::ZERO, 5.0);

        heavy.apply_force(force, 0.1);
        light.apply_force(force, 0.1);

        assert_eq!(heavy.velocity.x, 0.1);
        assert_eq!(light.velocity.x, 0.2);
    }

    #[test]
    #[should_panic(expected = "mass greater than zero")]
    fn zero_mass_is_refused() {
        RigidBody::new(Vec3::ZERO, 0.0);
    }

    #[test]
    #[should_panic(expected = "mass greater than zero")]
    fn negative_mass_is_refused() {
        RigidBody::new(Vec3::ZERO, -5.0);
    }
}
