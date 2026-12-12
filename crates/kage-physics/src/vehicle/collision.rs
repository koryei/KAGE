use super::{Vec3, Vehicle, MASS, YAW_INERTIA};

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
        if boxes.is_empty() {
            return;
        }
        let front = self.forward();
        let right = front.cross(Vec3::Y);
        let car = [right * 0.95, front * 2.2];
        // Recheck neighbours after pushing out at a corner. Bound the work
        // for impossible fits such as a gap narrower than the car.
        for pass in 0..8 {
            let mut moved = false;
            for &(min, max) in boxes {
                let half = (max - min) * 0.5;
                let wall = [Vec3::X * half.x, Vec3::Z * half.z];
                let delta = self.position() - (min + half);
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
                self.pos += n * (depth + 0.0001);
                moved = true;

                // Midpoint of the touching faces keeps square hits symmetric.
                let t = Vec3::Y.cross(n);
                let (a, b) = face(car, -n, t);
                let (c, d) = face(wall, n, t);
                let offset = delta.dot(t);
                let along = (a.max(c - offset) + b.min(d - offset)) * 0.5;
                let arm = front * 0.08 - n * radius(car, n) + t * along;
                let normal = self.impulse(arm, n, 0.12, 0.0, f32::INFINITY);
                let friction = 0.25 * normal;
                self.impulse(arm, t, 0.0, -friction, friction);
            }
            if !moved && pass == 0 {
                return;
            }
            if !moved {
                break;
            }
        }
        self.suspension();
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
