use super::R;

#[derive(Clone)]
pub(super) struct Engine {
    pub gear: i8,
    pub rpm: f32,
    shift: f32,
    stop: f32,
}

impl Default for Engine {
    fn default() -> Self {
        Self {
            gear: 0,
            rpm: 850.0,
            shift: 0.0,
            stop: 0.0,
        }
    }
}

impl Engine {
    fn ratio(&self) -> f32 {
        [12.5, 0.0, 13.2, 8.5, 6.0, 4.6, 3.6, 2.9][(self.gear + 1) as usize]
    }

    // Return axle thrust in newtons and service brake demand.
    pub fn update(&mut self, pedal: f32, speed: f32, dt: f32) -> (f32, f32) {
        let pedal = pedal.clamp(-1.0, 1.0);
        self.shift = (self.shift - dt).max(0.0);
        if pedal >= 0.0 {
            self.stop = 0.0;
            if pedal > 0.0 && self.gear <= 0 {
                self.gear = 1;
            }
        } else if self.gear >= 0 {
            if speed > 0.04 {
                self.stop = 1.0;
            }
            self.stop -= dt;
            if self.stop <= 0.0 {
                self.gear = -1;
            }
        }
        let wheel_rpm = speed.abs() * 60.0 / (std::f32::consts::TAU * R);
        let rpm = wheel_rpm * self.ratio();
        if self.shift == 0.0 && self.gear > 0 {
            if rpm > 6650.0 && self.gear < 6 {
                self.gear += 1;
                self.shift = 0.13;
            } else if rpm < 3350.0 && self.gear > 1 {
                self.gear -= 1;
                self.shift = 0.09;
            }
        }
        self.rpm = (wheel_rpm * self.ratio()).clamp(850.0, 7200.0);
        if (pedal < 0.0 && self.gear >= 0) || (pedal > 0.0 && speed < -0.04) {
            return (0.0, pedal.abs());
        }
        if self.shift > 0.0 || self.rpm >= 7200.0 {
            return (0.0, 0.0);
        }
        let torque = 440.0 - 0.000009 * (self.rpm - 4300.0).powi(2);
        let efficiency = if self.gear < 0 { 0.31 } else { 0.92 };
        (pedal * torque * efficiency * self.ratio() / R, 0.0)
    }
}
