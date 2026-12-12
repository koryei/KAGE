use kage_core::fixed_step::FixedStep;
use kage_physics::suspension::suspension_force;

#[test]
fn car_settles_to_expected_ride_height() {
    const STEPS_PER_SECOND: u32 = 240;
    let mut clock = FixedStep::new(1.0 / STEPS_PER_SECOND as f32, 1);
    let dt = clock.step_seconds();
    let quarter_mass = 1230.0 / 4.0;
    let gravity = 9.81;
    let stiffness = 60_000.0;
    let damping = 5_000.0;
    let expected_compression = quarter_mass * gravity / stiffness;

    // Downward is positive. Negative compression means the spring is unloaded.
    let mut compression = expected_compression - 0.05;
    let mut speed = 0.0;
    let mut steps = 0;
    for _ in 0..6 * STEPS_PER_SECOND {
        for _ in 0..clock.advance(dt) {
            let force = suspension_force(compression, speed, stiffness, damping);
            speed += (gravity - force / quarter_mass) * dt;
            compression += speed * dt;
            steps += 1;
            if steps >= 5 * STEPS_PER_SECOND {
                assert!(speed.abs() < 0.01, "speed at step {steps}: {speed} m/s");
            }
        }
    }

    assert_eq!(steps, 6 * STEPS_PER_SECOND);
    assert!(
        (compression - expected_compression).abs() <= 0.02 * expected_compression,
        "final compression {compression} m, expected {expected_compression} m"
    );
}
