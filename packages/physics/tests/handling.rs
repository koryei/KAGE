use glam::Vec3;
use kage_physics::vehicle::{CarInput, Vehicle};

use kage_core::sim::{Breakable, Contact, Event, FlatGround, Ground, PropKind, Scenery, Surface};

struct Ramp;
impl Ground for Ramp {
    fn contact(&self, _: f32, z: f32) -> Contact {
        let slope = if (-80.0..-60.0).contains(&z) {
            0.14
        } else {
            0.0
        };
        Contact {
            height: if z < -80.0 {
                0.0
            } else {
                (-60.0 - z).max(0.0) * slope
            },
            normal: Vec3::new(0., 1., slope).normalize(),
            surface: Surface::Asphalt,
        }
    }
}

#[test]
fn launches_and_settles() {
    let mut car = Vehicle::new(Vec3::ZERO, 0.);
    let mut scene = Scenery {
        ground: &Ramp,
        solids: &[],
        breakables: &mut [],
    };
    let mut flight = 0;
    for _ in 0..600 {
        car.drive(&GAS, DT, &mut scene);
        if car.airborne() {
            flight += 1;
        }
    }
    assert!(flight > 10 && flight < 150);
    assert!(!car.airborne() && car.velocity().y.abs() < 0.2);
}

#[test]
fn lamp_then_wall() {
    let mut car = Vehicle::new(Vec3::ZERO, 0.);
    let mut props = [Breakable {
        position: Vec3::NEG_Z * 20.,
        kind: PropKind::StreetLamp,
        half_extents: Vec3::new(0.1, 2., 0.1),
        yaw: 0.,
        broken: false,
    }];
    let wall = [(Vec3::new(-10., 0., -41.), Vec3::new(10., 4., -40.))];
    let mut scene = Scenery {
        ground: &FlatGround,
        solids: &wall,
        breakables: &mut props,
    };
    let mut broke = false;
    let mut crashed = false;
    for _ in 0..300 {
        for event in car.drive(&GAS, DT, &mut scene) {
            broke |= matches!(event, Event::Broke { index: 0, .. });
            crashed |= matches!(event, Event::Crash { position, .. } if position.z < -39.);
        }
        assert!(car.position().z >= -37.85);
    }
    assert!(broke && crashed && props[0].broken);
    assert!(!car.dents().is_empty() && car.health() < 1.);
    car.repair();
    assert!(car.dents().is_empty() && car.health() == 1.);
}

const DT: f32 = 1.0 / 60.0;
const GAS: CarInput = CarInput {
    throttle: 1.0,
    steer: 0.0,
    handbrake: false,
};

fn accelerate(kmh: f32) -> (Vehicle, usize) {
    let mut car = Vehicle::new(Vec3::ZERO, 0.0);
    for frame in 1..600 {
        car.step(&GAS, DT);
        if car.speed() * 3.6 >= kmh {
            return (car, frame);
        }
    }
    panic!("did not reach {kmh} km/h");
}

#[test]
fn settles() {
    let mut car = Vehicle::new(Vec3::Y * 0.12, 0.0);
    for _ in 0..180 {
        car.step(&CarInput::default(), DT);
    }
    assert!(car.speed() < 0.01);
    assert!((car.orientation() * Vec3::Y - Vec3::Y).length() < 0.005);
    for wheel in car.wheels() {
        assert!(wheel.compression > 0.0);
        assert!((wheel.centre.y - 0.34).abs() < 0.001);
    }
}

#[test]
fn acceleration_and_top_speed() {
    let (mut car, frames) = accelerate(100.0);
    assert!((3.5..7.0).contains(&(frames as f32 * DT)));
    for _ in frames..3600 {
        car.step(&GAS, DT);
    }
    assert!((250.0..320.0).contains(&(car.speed() * 3.6)));
}

#[test]
fn launch_squat_and_rebound() {
    let mut car = Vehicle::new(Vec3::ZERO, 0.);
    let pitch = |car: &Vehicle| car.forward().y.asin().to_degrees();
    let mut peak = 0.0_f32;
    for _ in 0..60 {
        car.step(&GAS, DT);
        peak = peak.max(pitch(&car));
    }
    assert!((1.5..3.0).contains(&peak), "squat {peak}");
    let mut rebound = 0.0_f32;
    for _ in 0..60 {
        car.step(&CarInput::default(), DT);
        rebound = rebound.min(pitch(&car));
    }
    // The nose dips just past level and settles; it must not keep nodding.
    assert!((-0.5..-0.01).contains(&rebound), "rebound {rebound}");
    assert!(pitch(&car).abs() < 0.25);
}

#[test]
fn stopping_distance() {
    let (mut car, _) = accelerate(100.0);
    let start = car.position();
    let mut dive = 0.0_f32;
    for _ in 0..360 {
        car.step(
            &CarInput {
                throttle: -1.0,
                ..GAS
            },
            DT,
        );
        dive = dive.max((-car.forward().y).asin().to_degrees());
        if car.speed() < 0.1 {
            break;
        }
    }
    // PLAN.md section 6: a hard brake pitches the nose down 1.5 to 4 degrees.
    assert!((1.5..4.0).contains(&dive), "dive {dive}");
    assert!(car.speed() < 0.1);
    assert!((33.0..55.0).contains(&start.distance(car.position())));
}

const TURN: CarInput = CarInput {
    steer: 1.0,
    throttle: 0.0,
    handbrake: false,
};

#[test]
fn outward_roll() {
    let (mut car, _) = accelerate(80.0);
    let mut peak = 0.0_f32;
    for _ in 0..300 {
        car.step(&TURN, DT);
        let up = car.orientation() * Vec3::Y;
        assert!(up.y > 0.95);
        let right = car.forward().cross(Vec3::Y);
        peak = peak.max(up.dot(right).asin().to_degrees());
    }
    // docs/LOOK_AND_FEEL.md: 4 to 6 degrees of body roll in a hard corner.
    assert!((4.0..6.0).contains(&peak), "roll {peak}");
}

#[test]
fn handbrake_breaks_rear_grip() {
    let (mut car, _) = accelerate(80.0);
    for _ in 0..30 {
        car.step(&TURN, DT);
    }
    let mut sliding = car.clone();
    for _ in 0..20 {
        sliding.step(
            &CarInput {
                handbrake: true,
                ..TURN
            },
            DT,
        );
        car.step(&TURN, DT);
    }
    let rate = |mut c: Vehicle| {
        let before = c.yaw();
        c.step(&TURN, DT);
        (c.yaw() - before) / DT
    };
    assert!(sliding.wheels()[2..].iter().all(|w| w.slipping));
    assert!(
        sliding
            .velocity()
            .dot(sliding.forward().cross(Vec3::Y))
            .abs()
            > car.velocity().dot(car.forward().cross(Vec3::Y)).abs()
    );
    assert!(rate(sliding) > rate(car));
}

#[test]
fn random_controls_stay_finite() {
    let (mut car, _) = accelerate(100.0);
    let mut seed = 173_u32;
    let mut random = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed as f32 / u32::MAX as f32 * 2.0 - 1.0
    };
    for _ in 0..1800 {
        let input = CarInput {
            throttle: random(),
            steer: random(),
            handbrake: random() > 0.8,
        };
        car.step(&input, DT);
        assert!(car.position().is_finite() && car.velocity().is_finite());
        assert!(car.orientation().is_finite() && car.rpm().is_finite());
        for w in car.wheels() {
            assert!(w.centre.is_finite() && w.spin_angle.is_finite());
            assert!(w.compression.is_finite() && w.steer_angle.is_finite());
        }
    }
}
