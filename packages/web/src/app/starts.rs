use glam::Vec3;
use kage_core::sim::Ground;
use kage_world as world;
use std::f32::consts::FRAC_PI_2;

pub fn beside(ground: &dyn Ground, pad: Vec3) -> Vec3 {
    let x = pad.x + 5.;
    Vec3::new(x, ground.contact(x, pad.z).height, pad.z)
}

/// Named places to start from (`?at=hills`), each facing the thing it is named for.
/// A yaw of 0 looks towards -Z; a quarter turn to the right looks towards +X.
pub fn points(ground: &dyn Ground) -> [(&'static str, Vec3, f32); 5] {
    let on_ground = |x: f32, z: f32| Vec3::new(x, ground.contact(x, z).height, z);
    [
        ("spawn", world::SPAWN, world::SPAWN_YAW),
        // The foot of the steep street, looking up it.
        ("hills", on_ground(2., -112.), 0.),
        // The city end of the bridge, looking across the water.
        ("bridge", on_ground(212., 3.5), -FRAC_PI_2),
        // The south end of the runway, looking up at the parked jet.
        ("runway", on_ground(-418., 90.), 0.),
        ("helipad", beside(ground, world::HELIPAD), 0.),
    ]
}
