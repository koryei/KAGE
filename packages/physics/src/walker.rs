use glam::{Vec2, Vec3};
use kage_core::sim::Scenery;

const DT: f32 = 1.0 / 120.0;
const RADIUS: f32 = 0.3;
const HEIGHT: f32 = 1.8;

#[derive(Clone, Copy, Debug, Default)]
pub struct WalkerInput {
    /// World X and Z, so the camera can choose what counts as forward.
    pub direction: Vec2,
    /// Shift held.
    pub sprint: bool,
    /// Space held.
    pub jump: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Walker {
    feet: Vec3,
    velocity: Vec3,
    grounded: bool,
    jump_held: bool,
}

impl Walker {
    pub fn new(feet: Vec3) -> Self {
        Self {
            feet,
            velocity: Vec3::ZERO,
            grounded: false,
            jump_held: false,
        }
    }

    pub fn position(&self) -> Vec3 {
        self.feet
    }

    pub fn velocity(&self) -> Vec3 {
        self.velocity
    }

    pub fn grounded(&self) -> bool {
        self.grounded
    }

    /// Advance one 120 Hz tick, independent of the display frame rate.
    pub fn step(&mut self, input: &WalkerInput, scene: &Scenery<'_>) {
        let floor = scene.ground.contact(self.feet.x, self.feet.z).height;
        self.feet.y = self.feet.y.max(floor);
        let supported = self.grounded || self.feet.y == floor;
        if input.jump && !self.jump_held && supported {
            self.velocity.y = 5.0;
        }
        self.jump_held = input.jump;
        self.velocity.y -= 9.81 * DT;

        // Limit diagonals without speeding up small analogue inputs.
        let speed = if input.sprint { 6.0 } else { 3.0 };
        let motion = input.direction.clamp_length_max(1.0) * speed;
        self.velocity.x = motion.x;
        self.velocity.z = motion.y;
        // Separate axes let the walker slide along the unblocked direction.
        self.move_axis(0, scene.solids);
        self.move_axis(2, scene.solids);
        self.grounded = false;
        self.move_axis(1, scene.solids);

        let floor = scene.ground.contact(self.feet.x, self.feet.z).height;
        // Follow gentle downhill slopes without bouncing between steps.
        let downhill = supported && self.velocity.y < 0.0 && self.feet.y - floor < 0.1;
        if self.feet.y <= floor || downhill {
            self.feet.y = floor;
            self.velocity.y = 0.0;
            self.grounded = true;
        }
    }

    fn move_axis(&mut self, axis: usize, solids: &[(Vec3, Vec3)]) {
        let start = self.feet[axis];
        let mut end = start + self.velocity[axis] * DT;
        let a = (axis + 1) % 3;
        let b = (axis + 2) % 3;
        for &(min, max) in solids {
            // Expand each box so we can sweep just the feet point, even for thin walls.
            let lo = min - Vec3::new(RADIUS, HEIGHT, RADIUS);
            let hi = max + Vec3::new(RADIUS, 0.0, RADIUS);
            let inside = |i: usize| self.feet[i] > lo[i] && self.feet[i] < hi[i];
            if !inside(a) || !inside(b) {
                continue;
            }
            if start <= lo[axis] && end > lo[axis] {
                end = lo[axis];
            } else if start >= hi[axis] && end < hi[axis] {
                end = hi[axis];
                if axis == 1 {
                    self.grounded = true;
                }
            } else {
                continue;
            }
            self.velocity[axis] = 0.0;
        }
        self.feet[axis] = end;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kage_core::sim::FlatGround;

    fn tick(walker: &mut Walker, input: WalkerInput, solids: &[(Vec3, Vec3)]) {
        let scene = Scenery {
            ground: &FlatGround,
            solids,
            breakables: &mut [],
        };
        walker.step(&input, &scene);
    }

    #[test]
    fn speed_over_one_second() {
        for (sprint, expected) in [(false, 3.0), (true, 6.0)] {
            let mut walker = Walker::new(Vec3::ZERO);
            let input = WalkerInput {
                direction: Vec2::ONE,
                sprint,
                jump: false,
            };
            for _ in 0..120 {
                tick(&mut walker, input, &[]);
            }
            assert!((walker.position().length() - expected).abs() < 0.001);
        }
    }

    #[test]
    fn holding_space_lands_without_jumping_again() {
        let mut walker = Walker::new(Vec3::ZERO);
        let input = WalkerInput {
            jump: true,
            ..WalkerInput::default()
        };
        tick(&mut walker, input, &[]);
        assert!(walker.position().y > 0.0 && !walker.grounded());
        for _ in 0..180 {
            tick(&mut walker, input, &[]);
        }
        assert!(walker.grounded());
        assert_eq!(walker.position().y, 0.0);
        assert_eq!(walker.velocity().y, 0.0);
    }

    fn replay(jump: bool) -> Walker {
        let wall = [(Vec3::new(2.01, 0.0, -5.0), Vec3::new(2.02, 4.0, 5.0))];
        let mut walker = Walker::new(Vec3::ZERO);
        for i in 0..120 {
            let input = WalkerInput {
                direction: Vec2::X,
                sprint: true,
                jump: jump && i == 15,
            };
            tick(&mut walker, input, &wall);
            assert!(walker.position().x <= wall[0].0.x - RADIUS);
        }
        walker
    }

    #[test]
    fn sprint_stops_at_thin_wall() {
        let walker = replay(false);
        assert_eq!(walker.position().x, 2.01 - RADIUS);
        assert_eq!(walker.velocity().x, 0.0);
    }

    #[test]
    fn same_inputs_reproduce_midair_state() {
        assert_eq!(replay(true), replay(true));
    }
}
