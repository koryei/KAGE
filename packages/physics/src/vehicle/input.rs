//! What the driver is asking the car to do on this frame.

#[derive(Default, Clone, Copy)]
pub struct CarInput {
    /// Positive drives forward; negative brakes, then reverses.
    pub throttle: f32,
    /// Positive steers left.
    pub steer: f32,
    pub handbrake: bool,
}
