use super::*;
use kage_core::sim::FlatGround;

fn square() -> Vec<Vec<Vec3>> {
    vec![vec![
        Vec3::ZERO,
        Vec3::X * 50.,
        Vec3::new(50., 0., 50.),
        Vec3::Z * 50.,
    ]]
}

#[test]
fn traffic_circulates_and_queues() {
    let mut life = Life::new(square(), vec![]);
    let far = Vec3::splat(500.);
    life.update(40., far, 0., &FlatGround);
    assert_eq!(life.car_boxes().len(), 14);
    for car in life.cars() {
        assert!(car.phase > 200.);
        let p = car.position;
        assert!(p.x == 0. || p.z == 0. || p.x == 50. || p.z == 50.);
    }
    let player = Vec3::X * 30.;
    life.update(30., player, 0., &FlatGround);
    assert!(life.cars().iter().any(|c| c.position.distance(player) < 5.));
    for (i, car) in life.cars().iter().enumerate() {
        assert!(car.position.distance(player) > 4.);
        for other in &life.cars()[..i] {
            assert!(car.position.distance(other.position) > 4.8);
        }
    }
}

#[test]
fn walkers_move_and_take_turns() {
    let mut life = Life::new(vec![vec![]], square());
    let start = life.people()[0].position;
    life.update(0.5, start, 0., &FlatGround);
    assert!(life.people()[0].position.distance(start) > 0.5);
    assert_eq!(life.people().iter().filter(|p| p.line.is_some()).count(), 1);
    life.update(4., start, 0., &FlatGround);
    assert!(life.people().iter().all(|p| p.line.is_none()));
}

#[test]
fn traffic_waits_for_a_car_beside_its_lane() {
    let mut life = Life::new(square(), vec![]);
    // Three metres off the lane: close enough to be clipped by a passing car.
    let player = Vec3::new(30., 0., 3.);
    life.update(60., player, 0., &FlatGround);
    for car in life.cars() {
        let delta = car.position - player;
        assert!(delta.x.abs() > 3. || delta.z.abs() > 3.5, "{delta}");
    }
}
