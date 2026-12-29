use glam::Vec3;
use kage_physics::walker::Walker;

pub enum Mode {
    Car,
    Helicopter,
    Foot(Walker),
}

pub struct Seat {
    pub position: Vec3,
    pub speed: f32,
    pub grounded: bool,
}

impl Seat {
    fn parked(&self) -> bool {
        self.grounded && self.speed.abs() < 1.0
    }
}

impl Mode {
    pub fn toggle(&mut self, car: Seat, heli: Seat, beside: impl FnOnce(Vec3) -> Vec3) {
        *self = match self {
            Self::Car if car.parked() => Self::Foot(Walker::new(beside(car.position))),
            Self::Helicopter if heli.parked() => Self::Foot(Walker::new(beside(heli.position))),
            Self::Foot(walker) => {
                let distance = |seat: &Seat| walker.position().distance(seat.position);
                let a = distance(&car);
                let b = distance(&heli);
                if car.parked() && a <= 6.0 && (!heli.parked() || a <= b) {
                    Self::Car
                } else if heli.parked() && b <= 6.0 {
                    Self::Helicopter
                } else {
                    return;
                }
            }
            _ => return,
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seat(x: f32, speed: f32, grounded: bool) -> Seat {
        Seat {
            position: Vec3::X * x,
            speed,
            grounded,
        }
    }

    fn exit(p: Vec3) -> Vec3 {
        p + Vec3::X * 2.0
    }

    #[test]
    fn cannot_leave_at_speed_or_in_the_air() {
        for (speed, grounded) in [(1.0, true), (0.0, false)] {
            let parked = || seat(0., speed, grounded);
            let mut mode = Mode::Car;
            mode.toggle(parked(), parked(), exit);
            assert!(matches!(mode, Mode::Car));
            mode = Mode::Helicopter;
            mode.toggle(parked(), parked(), exit);
            assert!(matches!(mode, Mode::Helicopter));
        }
    }

    #[test]
    fn enters_only_the_nearest_vehicle_in_reach() {
        let mut mode = Mode::Car;
        mode.toggle(seat(0., 0., true), seat(3., 0., true), exit);
        assert!(matches!(mode, Mode::Foot(_)));
        mode.toggle(seat(0., 0., true), seat(3., 0., true), exit);
        assert!(matches!(mode, Mode::Helicopter));
        mode.toggle(seat(0., 0., true), seat(3., 0., true), exit);
        mode.toggle(seat(-5., 0., true), seat(12., 0., true), exit);
        assert!(matches!(mode, Mode::Foot(_)));
        mode.toggle(seat(6., 0., true), seat(12., 0., true), exit);
        assert!(matches!(mode, Mode::Car));
    }
}
