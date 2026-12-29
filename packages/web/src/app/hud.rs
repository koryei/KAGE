use super::{world, Event, Helicopter, HtmlCanvasElement, JsCast, Life, Mode, Vec3, Vehicle};
use kage_core::sim::PropKind;
use kage_physics::vehicle::Tuning;
use web_sys::{CanvasRenderingContext2d, Document, HtmlElement, HtmlInputElement};

pub struct Hud {
    doc: Document,
    panel: HtmlElement,
    meter: HtmlElement,
    flight: HtmlElement,
    sliders: [HtmlInputElement; 7],
    map: CanvasRenderingContext2d,
    roads: Vec<Vec<Vec3>>,
    places: [(&'static str, Vec3, f32); 5],
    feed: Vec<(f64, String)>,
    air: f32,
    record: f32,
}

impl Hud {
    pub fn new(doc: &Document, places: [(&'static str, Vec3, f32); 5]) -> Self {
        let element = |id| doc.get_element_by_id(id).unwrap();
        let canvas: HtmlCanvasElement = element("map").dyn_into().unwrap();
        Self {
            doc: doc.clone(),
            panel: element("tuner").dyn_into().unwrap(),
            meter: element("meter").dyn_into().unwrap(),
            flight: element("flight").dyn_into().unwrap(),
            sliders: std::array::from_fn(|i| {
                doc.get_element_by_id(&format!("t{i}"))
                    .unwrap()
                    .dyn_into()
                    .unwrap()
            }),
            map: canvas
                .get_context("2d")
                .unwrap()
                .unwrap()
                .dyn_into()
                .unwrap(),
            roads: world::traffic_routes(),
            places,
            feed: Vec::new(),
            air: 0.,
            record: 0.35,
        }
    }

    fn text(&self, id: &str, value: &str) {
        let node = self.doc.get_element_by_id(id).unwrap();
        if node.text_content().as_deref() != Some(value) {
            node.set_text_content(Some(value));
        }
    }

    pub fn tune(&self, open: bool, car: &mut Vehicle) {
        if self.panel.hidden() == open {
            self.panel.set_hidden(!open);
        }
        // Native form resets don't fire input events. Read the controls before
        // every physics frame, even if the tuner closed right after Reset.
        let [grip, power, brakes, springs, damping, anti_roll, steering] =
            std::array::from_fn(|i| {
                let value = self.sliders[i].value_as_number() as f32;
                if open {
                    self.text(&format!("v{i}"), &format!("{value:.2}×"));
                }
                value
            });
        car.set_tuning(Tuning {
            grip,
            power,
            brakes,
            springs,
            damping,
            anti_roll,
            steering,
        });
    }

    fn alert(&mut self, now: f64, message: String) {
        // One line per kind of news: a second bump or clock tick replaces the previous line.
        let group = ["Crash", "Time ·"]
            .into_iter()
            .find(|prefix| message.starts_with(prefix));
        self.feed.retain(|(_, line)| {
            *line != message && !group.is_some_and(|prefix| line.starts_with(prefix))
        });
        self.feed.insert(0, (now + 3800., message));
        self.feed.truncate(3);
    }

    pub fn sun_time(&mut self, now: f64, hour: f32) {
        let minutes = (hour * 60.).round() as i32;
        self.alert(
            now,
            format!("Time · {:02}:{:02}", minutes / 60, minutes % 60),
        );
    }

    pub fn event(&mut self, event: Event, now: f64) {
        let message = match event {
            Event::Broke { kind, .. } => match kind {
                PropKind::StreetLamp => "Lamp down",
                PropKind::Hydrant => "Hydrant burst",
                PropKind::GlassPane => "Shop window smashed",
                _ => return,
            }
            .to_owned(),
            Event::Crash { speed, .. } if speed >= 10. => {
                format!("Crash · {:.0} km/h", speed * 3.6)
            }
            Event::Splash { .. } => "Splash".to_owned(),
            _ => return,
        };
        self.alert(now, message);
    }

    pub fn airtime(&mut self, car: &Vehicle, step: f32, now: f64) {
        if car.airborne() {
            self.air += step;
        } else {
            if self.air > self.record {
                self.record = self.air;
                self.alert(now, format!("Airtime record · {:.2} s", self.air));
            }
            self.air = 0.;
        }
    }

    pub fn draw(
        &mut self,
        car: &Vehicle,
        heli: &Helicopter,
        player: &Mode,
        pos: Vec3,
        life: &Life,
        now: f64,
    ) {
        self.feed.retain(|(until, _)| *until > now);
        let lines: Vec<_> = self.feed.iter().map(|(_, line)| line.as_str()).collect();
        self.text("feed", &lines.join("\n"));
        let people = life.people();
        let line = people.iter().find_map(|p| p.line.as_ref());
        self.text(
            "subtitle",
            &line.map(ToString::to_string).unwrap_or_default(),
        );
        let prompt = if matches!(player, Mode::Jet) {
            "Jet · Space/C climb/descend · W/S throttle · A/D turn · E exit when stopped"
        } else if matches!(player, Mode::Helicopter) {
            if heli.landed() {
                "Space  lift off · E  exit helicopter"
            } else {
                "W/S  pitch · A/D  turn · Space/C  climb/descend"
            }
        } else if matches!(player, Mode::Car)
            && car.speed() < 1.
            && car.position().distance(heli.position()) <= 6.
        {
            "E  board helicopter"
        } else {
            ""
        };
        self.text("prompt", prompt);
        self.minimap(car, heli.position(), pos);
    }

    pub fn instruments(
        &self,
        car: &Vehicle,
        kmh: f32,
        rpm: f32,
        flight: Option<(f32, f32, Option<f32>)>,
    ) {
        let flying = flight.is_some();
        if self.flight.hidden() == flying {
            self.flight.set_hidden(!flying);
            self.meter.set_hidden(flying);
        }
        if let Some((altitude, vertical_speed, throttle)) = flight {
            self.text("airspeed", &format!("{kmh:.0}"));
            self.text("altitude", &format!("{altitude:.0} m"));
            self.text("vertical", &format!("{vertical_speed:+.1} m/s"));
            if let Some(power) = throttle {
                self.text("power-label", "Throttle");
                self.text("rotor", &format!("{:.0}%", power * 100.));
            } else {
                self.text("power-label", "Rotor");
                self.text("rotor", &format!("{rpm:.0} RPM"));
            }
            return;
        }

        self.text("speed", &format!("{kmh:.0}"));
        let gear = match car.gear() {
            -1 => "R".into(),
            0 => "N".into(),
            n => n.to_string(),
        };
        self.text("gear", &gear);
        self.doc
            .get_element_by_id("revs")
            .unwrap()
            .set_attribute("style", &format!("transform:scaleX({})", rpm / 7200.))
            .unwrap();
        self.text("health", &format!("Body  {:.0}%", car.health() * 100.));
        for (id, wheel) in ["fl", "fr", "rl", "rr"].into_iter().zip(car.wheels()) {
            let load = (wheel.load / 80.).clamp(0., 100.);
            self.doc
                .get_element_by_id(id)
                .unwrap()
                .set_attribute("style", &format!("--load:{load:.0}%"))
                .unwrap();
        }
    }

    fn minimap(&self, car: &Vehicle, heli: Vec3, center: Vec3) {
        let ctx = &self.map;
        let point = |p: Vec3| {
            let d = (p - center) * 0.45;
            (100. + f64::from(d.x), 100. + f64::from(d.z))
        };
        ctx.clear_rect(0., 0., 200., 200.);
        ctx.set_stroke_style_str("#68808e");
        ctx.set_line_width(5.);
        ctx.begin_path();
        for road in &self.roads {
            for (i, &p) in road.iter().enumerate() {
                let (x, y) = point(p);
                if i == 0 {
                    ctx.move_to(x, y);
                } else {
                    ctx.line_to(x, y);
                }
            }
            ctx.close_path();
        }
        ctx.stroke();
        ctx.set_font("bold 13px system-ui");
        ctx.set_fill_style_str("#fff");
        let _ = ctx.fill_text("N", 8., 17.);
        for (name, p, _) in self.places {
            let (x, y) = point(p);
            // Places off the edge of the map are left out rather than cut in half.
            if (12. ..=140.).contains(&x) && (30. ..=190.).contains(&y) {
                let _ = ctx.fill_text(name, x + 11., y - 8.);
            }
        }
        let (x, y) = point(heli);
        ctx.set_fill_style_str("#95ead9");
        let _ = ctx.fill_text("H", x.clamp(10., 190.) - 5., y.clamp(10., 190.) + 5.);
        let (x, y) = point(car.position());
        ctx.save();
        ctx.translate(x, y).unwrap();
        ctx.rotate(-f64::from(car.yaw())).unwrap();
        ctx.set_fill_style_str("#ffb36a");
        ctx.begin_path();
        ctx.move_to(0., -10.);
        ctx.line_to(7., 8.);
        ctx.line_to(0., 5.);
        ctx.line_to(-7., 8.);
        ctx.fill();
        ctx.restore();
    }
}
