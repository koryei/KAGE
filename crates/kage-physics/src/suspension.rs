/// Returns the suspension's pushing force in newtons.
/// Positive compression speed means the spring is shortening.
pub fn suspension_force(
    compression_m: f32,
    compression_speed_mps: f32,
    stiffness_n_per_m: f32,
    damping_ns_per_m: f32,
) -> f32 {
    (stiffness_n_per_m * compression_m + damping_ns_per_m * compression_speed_mps).max(0.0)
}
