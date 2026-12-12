use super::{CarInput, Vec3, Vehicle};

fn obstacle(x: f32, half_width: f32) -> (Vec3, Vec3) {
    (
        Vec3::new(x - half_width, 0.0, -3.4),
        Vec3::new(x + half_width, 4.0, -3.0),
    )
}

fn moving(x: f32, z: f32) -> Vehicle {
    let mut car = Vehicle::new(Vec3::ZERO, 0.0);
    car.vel = Vec3::new(x, 0.0, z);
    car
}

#[test]
fn square_hit_rebounds_slightly() {
    let mut car = moving(0.0, -20.0);
    car.step_with_colliders(&CarInput::default(), 0.06, &[obstacle(0.0, 20.0)]);
    assert!(car.position().z - 2.2 >= -3.0);
    assert!(car.velocity().z > 0.0 && car.velocity().z < 4.0);
    assert!(car.yaw().abs() < 0.001);
}

#[test]
fn glancing_hit_keeps_sliding() {
    let mut car = moving(20.0, -8.0);
    car.step_with_colliders(&CarInput::default(), 0.12, &[obstacle(0.0, 20.0)]);
    assert!((12.0..20.0).contains(&car.velocity().x));
    assert!(car.position().z >= -0.8);
}

#[test]
fn offset_post_turns_the_car() {
    let mut car = moving(0.0, -25.0);
    car.step_with_colliders(&CarInput::default(), 0.08, &[obstacle(0.7, 0.2)]);
    assert!(car.yaw().abs() > 0.01);
    assert!(car.rates.y.abs() <= 4.1);
}

#[test]
fn thin_post_stops_fast_car_in_one_long_frame() {
    let mut car = moving(0.0, -85.0);
    car.step_with_colliders(&CarInput::default(), 0.1, &[obstacle(0.0, 0.2)]);
    assert!(car.position().z >= -0.8);
    assert!(car.velocity().z > 0.0);
}

#[test]
fn empty_world_matches_free_driving() {
    let mut car = moving(1.0, -20.0);
    let mut free = car.clone();
    car.step_with_colliders(&CarInput::default(), 0.1, &[]);
    free.step(&CarInput::default(), 0.1);
    assert_eq!(car.position(), free.position());
    assert_eq!(car.velocity(), free.velocity());
    assert_eq!(car.yaw(), free.yaw());
}
