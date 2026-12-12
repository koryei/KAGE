//! Self-driving cars and people on the pavement.

use glam::Vec3;
use kage_core::sim::Ground;

/// A car or a person, as the game needs to draw it.
#[derive(Clone, Copy, Debug)]
pub struct Actor {
    pub position: Vec3,
    pub yaw: f32,
    /// Walk cycle from 0 to 1 for people, distance driven for cars.
    pub phase: f32,
    /// What a person is saying right now.
    pub line: Option<&'static str>,
    /// Which look to use.
    pub variant: usize,
}

mod lines;
#[cfg(test)]
mod tests;

struct Route {
    edges: Vec<(f32, Vec3, Vec3)>,
    length: f32,
}

impl Route {
    fn new(points: Vec<Vec3>) -> Option<Self> {
        let mut edges = Vec::new();
        let mut length = 0.0;
        for (&a, &b) in points.iter().zip(points.iter().cycle().skip(1)) {
            let delta = horizontal(b - a);
            let size = delta.length();
            if size > 0.001 {
                edges.push((length, a, delta / size));
                length += size;
            }
        }
        (!edges.is_empty()).then_some(Self { edges, length })
    }

    fn sample(&self, distance: f32) -> (Vec3, Vec3) {
        let d = distance.rem_euclid(self.length);
        let end = self.edges.partition_point(|e| e.0 <= d);
        let (start, origin, direction) = self.edges[end - 1];
        (origin + direction * (d - start), direction)
    }
}

fn horizontal(mut v: Vec3) -> Vec3 {
    v.y = 0.0;
    v
}

fn yaw(v: Vec3) -> f32 {
    (-v.x).atan2(-v.z)
}

struct Walker {
    route: usize,
    distance: f32,
    speed: f32,
    pause_in: f32,
    offset: f32,
    startled: bool,
}

#[derive(Default)]
struct Group {
    routes: Vec<Route>,
    motion: Vec<Walker>,
    actors: Vec<Actor>,
}

impl Group {
    fn new(paths: Vec<Vec<Vec3>>, cars: bool) -> Self {
        let routes: Vec<_> = paths.into_iter().filter_map(Route::new).collect();
        let mut counts = vec![0; routes.len()];
        for _ in 0..if cars { 14 } else { 30 } {
            let spacing = |i: usize| routes[i].length / (counts[i] + 1) as f32;
            let Some(i) = (0..routes.len()).max_by(|&a, &b| spacing(a).total_cmp(&spacing(b)))
            else {
                break;
            };
            if cars && counts[i] > 0 && spacing(i) < 10.0 {
                break;
            }
            counts[i] += 1;
        }
        let mut group = Self {
            routes,
            ..Self::default()
        };
        for (route, count) in counts.into_iter().enumerate() {
            for j in 0..count {
                let i = group.actors.len();
                let distance = group.routes[route].length * (j as f32 + 0.5) / count as f32;
                let (position, dir) = group.routes[route].sample(distance);
                group.actors.push(Actor {
                    position,
                    yaw: yaw(dir),
                    phase: 0.0,
                    line: None,
                    variant: i % 5,
                });
                group.motion.push(Walker {
                    route,
                    distance,
                    speed: if cars {
                        0.0
                    } else {
                        1.2 + (i % 6) as f32 * 0.1
                    },
                    pause_in: 5.0 + (i % 13) as f32,
                    offset: 0.0,
                    startled: false,
                });
            }
        }
        group
    }
}

#[derive(Default)]
pub struct Life {
    traffic: Group,
    crowd: Group,
    speech: f32,
    next_line: usize,
}

impl Life {
    pub fn new(traffic: Vec<Vec<Vec3>>, sidewalks: Vec<Vec<Vec3>>) -> Self {
        Self {
            traffic: Group::new(traffic, true),
            crowd: Group::new(sidewalks, false),
            ..Self::default()
        }
    }

    pub fn update(&mut self, dt: f32, player: Vec3, player_speed: f32, ground: &dyn Ground) {
        let steps = (dt / 0.05).ceil().max(1.0) as usize;
        let step = dt / steps as f32;
        for _ in 0..steps {
            self.walk(step, player, player_speed, ground);
            self.drive(step, player, ground);
        }
    }

    fn drive(&mut self, dt: f32, player: Vec3, ground: &dyn Ground) {
        let group = &mut self.traffic;
        // Decide speeds before moving any cars.
        for i in 0..group.motion.len() {
            let car = &group.motion[i];
            let path = &group.routes[car.route];
            let (pos, dir) = path.sample(car.distance);
            let mut target: f32 = 10.0;
            for look in [2.0, 5.0, 10.0] {
                if dir.dot(path.sample(car.distance + look).1) < 0.85 {
                    target = target.min(3.0 + look * 0.4);
                }
            }
            for (j, other) in group.motion.iter().enumerate() {
                if i != j && other.route == car.route {
                    let gap = (other.distance - car.distance).rem_euclid(path.length);
                    target = target.min((gap - 7.0).max(0.0));
                }
            }
            // The player's car may be sitting across the lane, so it is watched
            // for much further to the side than somebody on foot.
            let people = self.crowd.actors.iter().map(|p| (p.position, 2.1));
            for (point, beside) in std::iter::once((player, 3.4)).chain(people) {
                let delta = horizontal(point - pos);
                let ahead = dir.dot(delta);
                if ahead >= 0.0 && dir.cross(delta).y.abs() < beside {
                    target = target.min(((ahead - 4.5) * 1.6).max(0.0));
                }
            }
            group.motion[i].speed = target.min(car.speed + 3.0 * dt);
        }
        for (car, actor) in group.motion.iter_mut().zip(&mut group.actors) {
            let path = &group.routes[car.route];
            let travel = car.speed * dt;
            car.distance = (car.distance + travel) % path.length;
            let (mut pos, dir) = path.sample(car.distance);
            let tangent =
                horizontal(path.sample(car.distance + 1.2).0 - path.sample(car.distance - 1.2).0);
            actor.yaw = yaw(if tangent.length_squared() > 0.001 {
                tangent
            } else {
                dir
            });
            pos.y = ground.contact(pos.x, pos.z).height;
            actor.position = pos;
            actor.phase += travel;
        }
    }

    fn walk(&mut self, dt: f32, player: Vec3, speed: f32, ground: &dyn Ground) {
        self.speech -= dt;
        let mut nearby = None;
        let mut alarm = None;
        let group = &mut self.crowd;
        for (i, (person, actor)) in group.motion.iter_mut().zip(&mut group.actors).enumerate() {
            if self.speech <= 3.0 {
                actor.line = None;
            }
            let range = horizontal(actor.position - player).length();
            if range < 8.0 && nearby.is_none() {
                nearby = Some(i);
            }
            let close = range < 4.0 && speed.abs() > 5.0;
            if close && !person.startled {
                alarm = Some(i);
            }
            person.startled = close;
            person.pause_in -= dt;
            if person.pause_in < -1.6 {
                person.pause_in = 10.0 + (i % 9) as f32;
            }
            let travel = if person.pause_in > 0.0 {
                person.speed * dt
            } else {
                0.0
            };
            let path = &group.routes[person.route];
            person.distance = (person.distance + travel) % path.length;
            let (pos, dir) = path.sample(person.distance);
            let side = dir.cross(Vec3::Y);
            let goal = if close {
                side.dot(pos - player).signum() * 1.1
            } else {
                0.0
            };
            person.offset += (goal - person.offset).clamp(-3.0 * dt, 3.0 * dt);
            actor.position = pos + side * person.offset;
            actor.position.y = ground.contact(actor.position.x, actor.position.z).height;
            actor.yaw = yaw(dir);
            actor.phase = (actor.phase + travel / 1.5).fract();
        }
        if let Some(i) = alarm {
            for actor in &mut group.actors {
                actor.line = None;
            }
            group.actors[i].line = Some("Whoa! I just pivoted!");
            self.speech = 5.0;
        } else if self.speech <= 0.0 {
            if let Some(i) = nearby {
                group.actors[i].line = Some(lines::CHAT[self.next_line]);
                self.next_line = (self.next_line + 1) % lines::CHAT.len();
                self.speech = 6.0;
            }
        }
    }

    pub fn cars(&self) -> &[Actor] {
        &self.traffic.actors
    }

    pub fn people(&self) -> &[Actor] {
        &self.crowd.actors
    }

    pub fn car_boxes(&self) -> Vec<(Vec3, Vec3)> {
        self.cars()
            .iter()
            .map(|car| {
                let (s, c) = car.yaw.sin_cos();
                let half = Vec3::new(c.abs() + 2.4 * s.abs(), 0.0, s.abs() + 2.4 * c.abs());
                (car.position - half, car.position + half + Vec3::Y * 1.7)
            })
            .collect()
    }
}
