//! Street furniture after a crash. Tall things hinge over at the foot and stay
//! lying in the road; light things are thrown and tumble until they land.

use super::*;
use kage_assets::props;

/// Enough for a long rampage; the oldest wreckage is cleared first.
const MOST: usize = 96;

struct Wreck {
    kind: PropKind,
    position: Vec3,
    velocity: Vec3,
    yaw: f32,
    axis: Vec3,
    angle: f32,
    spin: f32,
}

#[derive(Default)]
pub struct Fallen {
    wrecks: VecDeque<Wreck>,
    meshes: Vec<(PropKind, MeshId)>,
}

/// Posts and hydrants are bolted down, so they fold over instead of flying.
fn hinged(kind: PropKind) -> bool {
    matches!(
        kind,
        PropKind::StreetLamp | PropKind::TrafficLight | PropKind::Hydrant
    )
}

impl Fallen {
    pub fn add(&mut self, kind: PropKind, position: Vec3, velocity: Vec3, yaw: f32) {
        // Glass shatters completely; its shards are drawn as loose chips.
        if kind == PropKind::GlassPane {
            return;
        }
        if self.wrecks.len() == MOST {
            self.wrecks.pop_front();
        }
        let flat = Vec3::new(velocity.x, 0., velocity.z);
        let away = flat.normalize_or(Vec3::Z);
        let speed = flat.length();
        self.wrecks.push_back(Wreck {
            kind,
            position,
            velocity: if hinged(kind) {
                Vec3::ZERO
            } else {
                flat * 0.6 + Vec3::Y * (1. + speed * 0.15)
            },
            yaw,
            axis: Vec3::Y.cross(away),
            angle: 0.02,
            spin: 0.5 + speed * if hinged(kind) { 0.12 } else { 0.35 },
        });
    }

    pub fn step(&mut self, dt: f32, ground: &dyn Ground) {
        const FLAT: f32 = std::f32::consts::FRAC_PI_2;
        for w in &mut self.wrecks {
            if hinged(w.kind) {
                if w.spin == 0. {
                    continue;
                }
                // Gravity pulls harder the further it has tipped.
                w.spin += 4. * w.angle.sin() * dt;
                w.angle += w.spin * dt;
                if w.angle >= FLAT - 0.03 {
                    w.angle = FLAT - 0.03;
                    // One small bounce, then it lies still.
                    w.spin = if w.spin > 1.5 { -w.spin * 0.22 } else { 0. };
                }
                continue;
            }
            let floor = ground.contact(w.position.x, w.position.z).height;
            w.velocity.y -= 9.81 * dt;
            w.position += w.velocity * dt;
            if w.position.y <= floor {
                w.position.y = floor;
                w.velocity *= Vec3::new(0.9, -0.25, 0.9);
                if w.velocity.length() < 0.8 {
                    w.velocity = Vec3::ZERO;
                    w.spin = 0.;
                    w.angle = FLAT;
                }
            }
            w.angle += w.spin * dt;
        }
    }

    pub fn draw(&mut self, renderer: &mut Renderer, items: &mut Vec<(MeshId, Mat4)>) {
        for w in &self.wrecks {
            let id = match self.meshes.iter().find(|(kind, _)| *kind == w.kind) {
                Some((_, id)) => *id,
                None => {
                    let id = renderer.upload(&props::mesh(w.kind)).unwrap();
                    self.meshes.push((w.kind, id));
                    id
                }
            };
            let lift = Vec3::Y * 0.12 * w.angle.sin().abs();
            items.push((
                id,
                Mat4::from_translation(w.position + lift)
                    * Mat4::from_axis_angle(w.axis, w.angle)
                    * Mat4::from_rotation_y(w.yaw),
            ));
        }
    }
}
