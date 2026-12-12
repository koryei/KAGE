pub const CAR_MASS_KG: f32 = 1230.0;

#[derive(Default, Clone, Copy)]
pub struct CarInput {
    /// Positive drives forward; negative brakes, then reverses.
    pub throttle: f32,
    /// Positive steers left.
    pub steer: f32,
    pub handbrake: bool,
}
