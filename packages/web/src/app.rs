use std::{cell::RefCell, rc::Rc};

use glam::{Mat4, Vec3};
use kage_assets::vehicles::sports_car::{car_body_mesh, wheel_mesh};
use kage_core::fixed_step::FixedStep;
use kage_core::sim::{Event, Ground, Scenery};
use kage_physics::aircraft::{HeliInput, Helicopter};
use kage_physics::jet::{Jet, JetInput};
use kage_physics::vehicle::Vehicle;
use kage_physics::walker::WalkerInput;
use kage_render::Renderer;
use kage_world::{self as world, life::Life};
use wasm_bindgen::{closure::Closure, JsCast};
use web_sys::{HtmlCanvasElement, WebGl2RenderingContext, Window};

mod camera;
mod effects;
mod foot;
mod hud;
mod keyboard;
mod mode;
mod models;
mod starts;

use mode::{Mode, Seat};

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
    let query =
        web_sys::UrlSearchParams::new_with_str(&window.location().search().unwrap()).unwrap();
    let at = query.get("at");
    let debug = query.get("debug").as_deref() == Some("1");
    let keys = keyboard::listen(&window);
    keys.borrow_mut().debug = debug;
    if debug {
        counter.remove_attribute("hidden").unwrap();
    }
    let initial = starts
        .iter()
        .find(|s| Some(s.0) == at.as_deref())
        .unwrap_or(&starts[0]);
    let mut car = Vehicle::new(initial.1, initial.2);
    let mut heli = Helicopter::new(world::HELIPAD, 0.);
    let mut jet = Jet::new(world::JET_PARKING, 0.);
    let mut throttle = 0.0_f32;
    let mut player = Mode::Car;
    let figure = renderer.upload(&kage_assets::people::mesh(2, 0)).unwrap();
    foot::hint(&document);
    let mut life = Life::new(world::traffic_routes(), world::sidewalk_routes());
    let mut boxes = world::colliders().to_vec();
    let fixed = boxes.len();
    let mut props = world::breakables().to_vec();
    let mut models = models::Models::new(&mut renderer);
    let mut fx = effects::Effects::default();
    let mut camera = camera::Camera::new(&window, car.position());
    let mut clock = FixedStep::new(1. / 120., 16);
    let mut panel = hud::Hud::new(&document, starts);
    let mut previous = None;
    let mut fps = 0.;
    let mut history = std::collections::VecDeque::new();
    let mut wet = 0.;
    let mut sun_hour = 17.0_f32;
    let mut shown_debug = debug;
    let body = document.body().unwrap();
    let mut items = Vec::new();
    animate(move |now| {
        let ground: &world::Terrain = &terrain;
        let dt = ((now - previous.replace(now).unwrap_or(now)) * 0.001) as f32;
        let mut keys = keys.borrow_mut();
        if keys.debug != shown_debug {
            shown_debug = keys.debug;
            if shown_debug {
                counter.remove_attribute("hidden").unwrap();
            } else {
                counter.set_attribute("hidden", "").unwrap();
            }
        }
        let step_hour = std::mem::take(&mut keys.time_step);
        if step_hour != 0 {
            sun_hour = (sun_hour + step_hour as f32 * 0.5).clamp(6.0, 18.0);
            renderer.set_sun_hour(sun_hour);
            panel.sun_time(now, sun_hour);
        }
        if wet > 0. {
            wet -= dt;
            keys.reset |= wet <= 0.;
        }
        if std::mem::take(&mut keys.reset) {
            let pos = match &player {
                Mode::Foot(walker) => walker.position(),
                Mode::Helicopter => heli.position(),
                Mode::Jet => jet.position(),
                Mode::Car => car.position(),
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
            jet = Jet::new(world::JET_PARKING, 0.);
            player = Mode::Car;
            body.remove_attribute("data-foot").unwrap();
            wet = 0.;
            fx.detach();
            camera.reset(car.position());
        }
        if std::mem::take(&mut keys.toggle) && wet <= 0. {
            let car_seat = Seat {
                position: car.position(),
                speed: car.speed(),
                grounded: !car.airborne(),
            };
            let heli_seat = Seat {
                position: heli.position(),
                speed: heli.speed(),
                grounded: heli.landed(),
            };
            let jet_seat = Seat {
                position: jet.position(),
                speed: jet.speed(),
                grounded: jet.landed() || jet.altitude(ground) < 0.01,
            };
            player.toggle(car_seat, heli_seat, jet_seat, |p| starts::beside(ground, p));
            heli.set_running(matches!(player, Mode::Helicopter));
            if matches!(player, Mode::Foot(_)) {
                body.set_attribute("data-foot", "").unwrap();
                fx.detach();
            } else {
                body.remove_attribute("data-foot").unwrap();
            }
        }
        let piloting = matches!(player, Mode::Jet);
        let flying = piloting || matches!(player, Mode::Helicopter);
        if !piloting {
            throttle = 0.;
        }
        let walking = matches!(player, Mode::Foot(_));
        panel.tune(keys.tuning, &mut car);
        let input = keys.input();
        let controls = HeliInput {
            pitch: input.throttle,
            turn: input.steer,
            climb: f32::from(u8::from(input.handbrake))
                - f32::from(u8::from(keys.held.contains("KeyC"))),
        };
        let held = |key: &str| u8::from(keys.held.contains(key)) as f32;
        let right = held("KeyD") - held("KeyA");
        let back = held("KeyS") - held("KeyW");
        let walk = WalkerInput {
            direction: glam::Vec2::new(right, back),
            sprint: held("ShiftLeft") + held("ShiftRight") > 0.,
            jump: held("Space") > 0.,
        };
        let step = clock.step_seconds();
        for _ in 0..clock.advance(dt) {
            history.push_back(now);
            life.update(step, car.position(), car.speed(), ground);
            boxes.truncate(fixed);
            boxes.extend_from_slice(&life.car_boxes());
            let mut scene = Scenery {
                ground,
                solids: &boxes,
                breakables: &mut props,
            };
            let mut events = heli.step(&controls, step, &mut scene);
            if piloting {
                throttle = (throttle + input.throttle * step * 0.5).clamp(0., 1.);
                let command = JetInput {
                    throttle,
                    turn: controls.turn,
                    climb: controls.climb,
                };
                events.extend(jet.step(&command, step, &mut scene));
            } else if let Mode::Foot(walker) = &mut player {
                walker.step(&walk, &scene);
            } else if !flying && wet <= 0. {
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
        let (pos, rot, velocity, airborne, mode) = foot::target(&player, &car, &heli, &jet);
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
        if walking {
            items.push((figure, Mat4::from_translation(pos)));
        }
        models.player(&mut renderer, &mut items, &car, &heli, &jet);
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
        let rpm = if walking || piloting {
            0.
        } else if flying {
            heli.rotor_speed() * 344.
        } else {
            car.rpm()
        };
        let g = if flying || walking { 0 } else { car.gear() };
        let altitude = (pos.y - ground.contact(pos.x, pos.z).height).max(0.);
        let flight = flying.then(|| {
            if piloting {
                (altitude, jet.velocity().y, Some(throttle))
            } else {
                (altitude, heli.velocity().y, None)
            }
        });
        if !walking {
            panel.instruments(&car, kmh, rpm, flight);
        }
        // Messages expire and the map follows the player even outside a vehicle.
        panel.draw(&car, &heli, &player, pos, &life, now);
        let broken = props.iter().filter(|p| p.broken).count();
        let Vec3 { x, y, z } = pos;
        let data = format!(
            r#"{{"x":{x},"y":{y},"z":{z},"kmh":{kmh},"gear":{g},"rpm":{rpm},"roll":{roll},"pitch":{pitch},"airborne":{airborne},"health":{},"dents":{},"broken":{broken},"mode":"{mode}","altitude":{altitude},"hz":{hz}}}"#,
            car.health(),
            car.dents().len()
        );
        body.set_attribute("data-telemetry", &data).unwrap();
        if shown_debug && dt > 0. {
            fps = if fps == 0. {
                dt.recip()
            } else {
                fps * 0.9 + 0.1 / dt
            };
            counter.set_text_content(Some(&format!("{fps:.0} FPS  ·  {hz} Hz")));
        }
    });
}
