use super::*;
use kage_core::sim::Surface;

pub fn beside(ground: &dyn Ground, pad: Vec3) -> Vec3 {
    let x = pad.x + 5.;
    Vec3::new(x, ground.contact(x, pad.z).height, pad.z)
}

// Locate the high road, a water crossing and the widest paved strip near the jet.
pub fn points(ground: &dyn Ground) -> [(&'static str, Vec3, f32); 5] {
    let spawn = (world::SPAWN, world::SPAWN_YAW);
    let mut hills = spawn;
    let mut bridge = spawn;
    let mut runway = spawn;
    let mut best = f32::NEG_INFINITY;
    let mut span = 0;
    for x in (-1200..=1200).step_by(10) {
        for z in (-1200..=1200).step_by(10) {
            let (x,z) = (x as f32, z as f32);
            let c = ground.contact(x,z);
            if c.surface != Surface::Asphalt { continue; }
            let p = Vec3::new(x,c.height,z);
            let surface = |v: Vec3| ground.contact(v.x,v.z).surface;
            for (along, across, yaw) in [(Vec3::Z,Vec3::X,0.), (Vec3::X,Vec3::Z,std::f32::consts::FRAC_PI_2)] {
                let road = |v: Vec3| surface(p + v) == Surface::Asphalt && surface(p - v) == Surface::Asphalt;
                if !road(along * 12.) || !road(across * 2.) { continue; }
                if p.y > hills.0.y { hills = (p,yaw); }
                let water = |v: Vec3| surface(p + v) == Surface::Water && surface(p - v) == Surface::Water;
                let width = [16.,30.,50.].into_iter().filter(|d| water(across * *d)).count();
                if width > span {
                    span = width;
                    bridge = (p,yaw);
                }
                let distance = p.distance(world::JET_PARKING);
                if !(30.0..700.).contains(&distance) || !road(across * 9.) { continue; }
                let length = (1..=15).take_while(|i| road(along * (*i as f32 * 25.))).count();
                let score = length as f32 * 100. - distance;
                if score > best {
                    best = score;
                    runway = (p,yaw);
                }
            }
        }
    }
    [
        ("spawn", spawn.0, spawn.1),
        ("hills", hills.0, hills.1),
        ("bridge", bridge.0, bridge.1),
        ("runway", runway.0, runway.1),
        ("helipad", beside(ground, world::HELIPAD), 0.),
    ]
}
