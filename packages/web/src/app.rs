use std::{cell::RefCell, collections::HashSet, rc::Rc};

use glam::{Mat4, Vec3};
mod hud;
use kage_assets::vehicles::sports_car::{car_body_mesh, wheel_mesh};
use kage_core::fixed_step::FixedStep;
use kage_core::sim::{Event, Ground, Scenery};
use kage_physics::aircraft::{HeliInput, Helicopter};
use kage_physics::vehicle::{CarInput, Vehicle};
use kage_render::Renderer;
use kage_world::{self as world, life::Life};
mod effects;
mod models;
mod starts;
use wasm_bindgen::{closure::Closure, JsCast};
use web_sys::{HtmlCanvasElement, KeyboardEvent, WebGl2RenderingContext, Window};

mod camera;

#[derive(Default)]
struct Keys {
    held: HashSet<String>,
    tuning: bool,
    reset: bool,
    toggle: bool,
}

impl Keys {
    fn input(&self) -> CarInput {
        let down = |key: &str, arrow: &str| {
            if self.held.contains(key) || self.held.contains(arrow) {
                1.0
            } else {
                0.0
            }
        };
        CarInput {
            throttle: down("KeyW", "ArrowUp") - down("KeyS", "ArrowDown"),
            steer: down("KeyA", "ArrowLeft") - down("KeyD", "ArrowRight"),
            handbrake: self.held.contains("Space"),
        }
    }
}

fn keyboard(window: &Window) -> Rc<RefCell<Keys>> {
    let keys = Rc::new(RefCell::new(Keys::default()));
    for (name, pressed) in [("keydown", true), ("keyup", false)] {
        let state = keys.clone();
        let listener = Closure::<dyn FnMut(KeyboardEvent)>::new(move |event: KeyboardEvent| {
            let code = event.code();
            if matches!(code.as_str(), "KeyT" | "F2") {
                event.prevent_default();
                if pressed && !event.repeat() {
                    let mut keys = state.borrow_mut();
                    *keys = Keys {
                        tuning: !keys.tuning,
                        ..Keys::default()
                    };
                }
                return;
            }
            if state.borrow().tuning {
                return;
            }
            if !matches!(
                code.as_str(),
                "KeyW"
                    | "KeyS"
                    | "KeyA"
                    | "KeyD"
                    | "Space"
                    | "KeyR"
                    | "KeyE"
                    | "KeyC"
                    | "ArrowUp"
                    | "ArrowDown"
                    | "ArrowLeft"
                    | "ArrowRight"
            ) {
                return;
            }
            event.prevent_default();
            let mut keys = state.borrow_mut();
            if pressed {
                if code == "KeyR" && !event.repeat() {
                    keys.reset = true;
                }
                if code == "KeyE" && !event.repeat() {
                    keys.toggle = true;
                }
                keys.held.insert(code);
            } else {
                keys.held.remove(&code);
            }
        });
        window
            .add_event_listener_with_callback(name, listener.as_ref().unchecked_ref())
            .unwrap();
        listener.forget();
    }
    // The browser may send keyup to another tab.
    let state = keys.clone();
    let blur = Closure::<dyn FnMut()>::new(move || state.borrow_mut().held.clear());
    window
        .add_event_listener_with_callback("blur", blur.as_ref().unchecked_ref())
        .unwrap();
    blur.forget();
    keys
}

fn resize(canvas: &HtmlCanvasElement, window: &Window) -> (i32, i32) {
    let scale = window.device_pixel_ratio().min(2.0);
    let pixels = |size: i32| (size as f64 * scale).round().max(1.0) as u32;
    let width = pixels(canvas.client_width());
    let height = pixels(canvas.client_height());
    if canvas.width() != width || canvas.height() != height {
        canvas.set_width(width);
        canvas.set_height(height);
    }
    (width as i32, height as i32)
}

fn animate(mut frame: impl FnMut(f64) + 'static) {
    // Keep one callback alive for the lifetime of the page.
    type Callback = Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>>;
    let callback: Callback = Rc::new(RefCell::new(None));
    let next = callback.clone();
    let request = |f: &Closure<dyn FnMut(f64)>| {
        web_sys::window()
            .unwrap()
            .request_animation_frame(f.as_ref().unchecked_ref())
            .unwrap();
    };
    *callback.borrow_mut() = Some(Closure::new(move |now: f64| {
        frame(now);
        request(next.borrow().as_ref().unwrap());
    }));
    request(callback.borrow().as_ref().unwrap());
}

pub fn run() {
    console_error_panic_hook::set_once();
    let window = web_sys::window().unwrap();
    let document = window.document().unwrap();
    let hud = document.get_element_by_id("hud").unwrap();
    let speed = document.get_element_by_id("speed").unwrap();
    let gear = document.get_element_by_id("gear").unwrap();
    let revs = document.get_element_by_id("revs").unwrap();
    let counter = document.get_element_by_id("fps").unwrap();
    let canvas: HtmlCanvasElement = document
        .get_element_by_id("game")
        .unwrap()
        .dyn_into()
        .unwrap();
    let Some(context) = canvas
        .get_context("webgl2")
        .ok()
        .flatten()
        .and_then(|ctx| ctx.dyn_into::<WebGl2RenderingContext>().ok())
    else {
        hud.set_text_content(Some(
            "Kage needs WebGL 2. It is unavailable in this browser.",
        ));
        return;
    };
    let mut renderer = Renderer::new(glow::Context::from_webgl2_context(context)).unwrap();
    let terrain = world::terrain();
    let ground: &world::Terrain = &terrain;
    let starts = starts::points(ground);
    let at = web_sys::UrlSearchParams::new_with_str(&window.location().search().unwrap())
        .unwrap()
        .get("at");
    let initial = starts
        .iter()
        .find(|s| Some(s.0) == at.as_deref())
        .unwrap_or(&starts[0]);
    let mut car = Vehicle::new(initial.1, initial.2);
    let mut heli = Helicopter::new(world::HELIPAD, 0.);
    let mut flying = false;
    let mut life = Life::new(world::traffic_routes(), world::sidewalk_routes());
    let mut boxes = world::colliders().to_vec();
    let fixed = boxes.len();
    let mut props = world::breakables().to_vec();
    let mut models = models::Models::new(&mut renderer);
    let mut fx = effects::Effects::default();
    let mut camera = camera::Camera::new(&window, car.position());
    let keys = keyboard(&window);
    let mut clock = FixedStep::new(1. / 120., 16);
    let mut panel = hud::Hud::new(&document, starts);
    let mut previous = None;
    let mut fps = 0.;
    let mut history = std::collections::VecDeque::new();
    let mut wet = 0.;
    let body = document.body().unwrap();
    let mut items = Vec::new();
    animate(move |now| {
        let ground: &world::Terrain = &terrain;
        let dt = ((now - previous.replace(now).unwrap_or(now)) * 0.001) as f32;
        let mut keys = keys.borrow_mut();
        if wet > 0. {
            wet -= dt;
            keys.reset |= wet <= 0.;
        }
        if std::mem::take(&mut keys.reset) {
            let pos = if flying {
                heli.position()
            } else {
                car.position()
            };
            let nearest = starts
                .iter()
                .min_by(|a, b| {
                    a.1.distance_squared(pos)
                        .total_cmp(&b.1.distance_squared(pos))
                })
                .unwrap();
            car = Vehicle::new(nearest.1, nearest.2);
            heli.set_running(false);
            flying = false;
            wet = 0.;
            fx.detach();
            camera.reset(car.position());
        }
        if std::mem::take(&mut keys.toggle) && wet <= 0. {
            if flying && heli.landed() {
                flying = false;
                let p = starts::beside(ground, heli.position());
                if car.position().distance(heli.position()) > 6. {
                    car = Vehicle::new(p, 0.);
                }
            } else if !flying && car.speed() < 1. && car.position().distance(heli.position()) <= 6.
            {
                flying = true;
                fx.detach();
            }
            heli.set_running(flying);
        }
        panel.tune(keys.tuning, &mut car);
        let input = keys.input();
        let controls = HeliInput {
            pitch: input.throttle,
            turn: input.steer,
            climb: f32::from(u8::from(input.handbrake))
                - f32::from(u8::from(keys.held.contains("KeyC"))),
        };
        let step = clock.step_seconds();
        for _ in 0..clock.advance(dt) {
            history.push_back(now);
            life.update(step, car.position(), car.yaw(), ground);
            boxes.truncate(fixed);
            boxes.extend_from_slice(&life.car_boxes());
            let mut scene = Scenery {
                ground,
                solids: &boxes,
                breakables: &mut props,
            };
            let mut events = heli.step(&controls, step, &mut scene);
            if !flying && wet <= 0. {
                events.extend(car.drive(&input, step, &mut scene));
                panel.airtime(&car, step, now);
                fx.skids(&car, ground);
            }
            for event in events {
                panel.event(event, now);
                match event {
                    Event::Crash { .. } => camera.hit(),
                    Event::Splash { .. } if wet <= 0. => wet = 2.,
                    _ => (),
                }
                let yaw = match event {
                    Event::Broke { index, .. } => props.get(index).map_or(0., |p| p.yaw),
                    _ => 0.,
                };
                fx.event(event, yaw);
            }
            fx.step(step, ground);
        }
        while history.front().is_some_and(|t| *t <= now - 1000.) {
            history.pop_front();
        }
        let hz = history.len();
        let (pos, rot, velocity, airborne, mode) = if flying {
            (
                heli.position(),
                heli.orientation(),
                heli.speed(),
                !heli.landed(),
                "helicopter",
            )
        } else {
            (
                car.position(),
                car.orientation(),
                car.speed(),
                car.airborne(),
                "car",
            )
        };
        let (yaw, pitch, roll) = rot.to_euler(glam::EulerRot::YXZ);
        let (w, h) = resize(&canvas, &window);
        let (view, eye) = camera.view(
            (pos, yaw, velocity, flying),
            ground,
            &boxes[..fixed],
            dt,
            w as f32 / h as f32,
        );
        items.clear();
        models.player(&mut renderer, &mut items, &car, &heli);
        models.street(
            &mut renderer,
            &mut items,
            &life,
            &props,
            pos,
            (now * 0.001) as f32,
        );
        fx.draw(&mut renderer, &mut items, now);
        renderer.draw(&items, &[], view, eye, pos, (now * 0.001) as f32, w, h);
        fx.puffs(view, w, h);
        let kmh = velocity * 3.6;
        let rpm = if flying {
            heli.rotor_speed() * 344.
        } else {
            car.rpm()
        };
        let g = if flying { 0 } else { car.gear() };
        let altitude = (pos.y - ground.contact(pos.x, pos.z).height).max(0.);
        panel.draw(&car, &heli, flying.then_some(altitude), &life, now);
        let broken = props.iter().filter(|p| p.broken).count();
        let Vec3 { x, y, z } = pos;
        let data = format!(
            r#"{{"x":{x},"y":{y},"z":{z},"kmh":{kmh},"gear":{g},"rpm":{rpm},"roll":{roll},"pitch":{pitch},"airborne":{airborne},"health":{},"dents":{},"broken":{broken},"mode":"{mode}","altitude":{altitude},"hz":{hz}}}"#,
            car.health(),
            car.dents().len()
        );
        body.set_attribute("data-telemetry", &data).unwrap();
        if dt > 0. {
            fps = if fps == 0. {
                dt.recip()
            } else {
                fps * 0.9 + 0.1 / dt
            };
        }
        speed.set_text_content(Some(&format!("{kmh:.0}")));
        let label = match g {
            // The helicopter has no gearbox.
            _ if flying => String::new(),
            -1 => "R".into(),
            0 => "N".into(),
            n => n.to_string(),
        };
        gear.set_text_content(Some(&label));
        let fill = if flying {
            heli.rotor_speed()
        } else {
            rpm / 7200.
        };
        revs.set_attribute("style", &format!("transform:scaleX({fill})"))
            .unwrap();
        counter.set_text_content(Some(&format!("{fps:.0} FPS  ·  {hz} Hz")));
    });
}
