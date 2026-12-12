use super::{Vec3, Vehicle, MASS, YAW_INERTIA};
use kage_core::sim::{Breakable, Dent, Event, FlatGround, PropKind, Scenery};

// Dent scale and fraction of speed lost on breaking through.
fn resistance(kind: PropKind) -> (f32, f32) {
    match kind {
        PropKind::GlassPane => (0.01, 0.005),
        PropKind::Cone => (0.02, 0.01),
        PropKind::Bin => (0.05, 0.025),
        PropKind::Bench => (0.09, 0.04),
        PropKind::StreetLamp => (0.7, 0.18),
        PropKind::TrafficLight => (0.9, 0.23),
        PropKind::Hydrant => (1.4, 0.35),
    }
}

// Half-edge vectors of a rectangle in the road plane.
type Edges = [Vec3; 2];

fn radius(edges: Edges, axis: Vec3) -> f32 {
    edges[0].dot(axis).abs() + edges[1].dot(axis).abs()
}

// Tangent interval of the face (or single corner) furthest along n.
fn face(edges: Edges, n: Vec3, t: Vec3) -> (f32, f32) {
    let mut centre = 0.0;
    let mut span = 0.0;
    for edge in edges {
        let d = edge.dot(n);
        if d.abs() < 1e-5 {
            span += edge.dot(t).abs();
        } else {
            centre += d.signum() * edge.dot(t);
        }
    }
    (centre - span, centre + span)
}

impl Vehicle {
    /// Resolve current x-z overlaps with static (min, max) world boxes.
    /// For frame-sized steps use `step_with_colliders` to avoid tunnelling.
    pub fn collide(&mut self, boxes: &[(Vec3, Vec3)]) {
        self.resolve(
            &mut Scenery {
                ground: &FlatGround,
                solids: boxes,
                breakables: &mut [],
            },
            &mut Vec::new(),
        );
        self.suspension(&FlatGround);
    }

    pub(super) fn resolve(&mut self, scene: &mut Scenery<'_>, events: &mut Vec<Event>) {
        if scene.solids.is_empty() && scene.breakables.is_empty() {
            return;
        }
        let right = (self.rot * Vec3::NEG_Z).cross(Vec3::Y).normalize_or_zero();
        let front = Vec3::Y.cross(right);
        let car = [right * 0.95, front * 2.2];
        // Recheck neighbours after pushing out at a corner. Bound the work
        // for impossible fits such as a gap narrower than the car.
        for _ in 0..8 {
            let mut moved = false;
            let solids = scene.solids.iter().map(|&(a, b)| (a, b, None));
            let props = scene
                .breakables
                .iter_mut()
                .enumerate()
                .filter(|(_, p)| !p.broken)
                .map(|(index, p)| {
                    let centre = p.position + Vec3::Y * p.half_extents.y;
                    (
                        centre - p.half_extents,
                        centre + p.half_extents,
                        Some((index, p)),
                    )
                });
            // Breakables first: a shop window stands a few centimetres in front of
            // its wall, and the wall must not push the car back before the glass
            // has been hit.
            for (min, max, prop) in props.chain(solids) {
                if self.pos.y - 0.35 >= max.y || self.pos.y + 0.75 <= min.y {
                    continue;
                }
                let half = (max - min) * 0.5;
                let wall = [Vec3::X * half.x, Vec3::Z * half.z];
                let delta = self.pos - (min + half);
                let mut depth = f32::INFINITY;
                let mut n = Vec3::ZERO;
                for axis in [Vec3::X, Vec3::Z, right, front] {
                    let d = delta.dot(axis);
                    let overlap = radius(car, axis) + radius(wall, axis) - d.abs();
                    if overlap < depth {
                        depth = overlap;
                        n = axis * d.signum();
                    }
                }
                if depth <= 0.0 {
                    continue;
                }

                // Midpoint of the touching faces keeps square hits symmetric.
                let t = Vec3::Y.cross(n);
                let (a, b) = face(car, -n, t);
                let (c, d) = face(wall, n, t);
                let offset = delta.dot(t);
                let along = (a.max(c - offset) + b.min(d - offset)) * 0.5;
                let arm = -n * radius(car, n) + t * along;
                let closing = -self.vel.dot(n) - arm.cross(n).y * self.rates.y;
                let point = self.pos + arm;
                let scale = prop.as_ref().map_or(1., |(_, p)| resistance(p.kind).0);
                self.damage(point, n, closing, scale, events);
                if prop.is_some_and(|(index, p)| self.break_prop(index, p, closing, events)) {
                    continue;
                }
                self.pos += n * (depth + 0.0001);
                moved = true;
                let normal = self.impulse(arm, n, 0.12, 0.0, f32::INFINITY);
                let friction = 0.25 * normal;
                self.impulse(arm, t, 0.0, -friction, friction);
            }
            if !moved {
                break;
            }
        }
    }

    fn damage(&mut self, position: Vec3, n: Vec3, speed: f32, scale: f32, events: &mut Vec<Event>) {
        if speed > 3. {
            events.push(Event::Crash { position, speed });
        }
        if speed > 6. {
            let depth = (speed * 0.009).min(0.35) * scale;
            self.health = (self.health - depth).max(0.);
            if self.dents.len() < 24 {
                self.dents.push(Dent {
                    point: self.rot.conjugate() * (position - self.position()),
                    direction: self.rot.conjugate() * n,
                    depth,
                    radius: 0.45 + depth,
                });
            }
        }
    }

    fn break_prop(
        &mut self,
        index: usize,
        p: &mut Breakable,
        speed: f32,
        events: &mut Vec<Event>,
    ) -> bool {
        let threshold = if p.kind == PropKind::GlassPane {
            2.
        } else {
            4.
        };
        if speed <= threshold {
            return false;
        }
        p.broken = true;
        events.push(Event::Broke {
            index,
            kind: p.kind,
            position: p.position,
            velocity: self.vel,
        });
        self.vel *= 1. - resistance(p.kind).1;
        true
    }

    fn impulse(&mut self, arm: Vec3, axis: Vec3, bounce: f32, low: f32, high: f32) -> f32 {
        let lever = arm.cross(axis).y;
        let speed = self.vel.dot(axis) + self.rates.y * lever;
        let inverse_mass = 1.0 / MASS + lever * lever / YAW_INERTIA;
        let j = (-(1.0 + bounce) * speed / inverse_mass).clamp(low, high);
        self.vel += axis * (j / MASS);
        self.rates.y = (self.rates.y + lever * j / YAW_INERTIA).clamp(-4.0, 4.0);
        j
    }
}
