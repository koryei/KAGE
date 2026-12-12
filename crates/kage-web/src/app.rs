use std::{cell::RefCell, collections::HashSet, rc::Rc};

use glam::{Mat4, Vec3};
use kage_core::fixed_step::FixedStep;
use kage_physics::drive::{Car, CarInput};
use kage_render::Renderer;
use kage_world::{car_body_mesh, city_mesh, wheel_mesh, WHEEL_OFFSETS, WHEEL_RADIUS};
use wasm_bindgen::{closure::Closure, JsCast};
use web_sys::{HtmlCanvasElement, KeyboardEvent, WebGl2RenderingContext, Window};

mod camera;

#[derive(Default)]
struct Keys {
    held: HashSet<String>,
    reset: bool,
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
            if !matches!(
                code.as_str(),
                "KeyW"
                    | "KeyS"
                    | "KeyA"
                    | "KeyD"
                    | "Space"
                    | "KeyR"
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
    let callback: Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>> = Rc::new(RefCell::new(None));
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
    let map = renderer.upload(&city_mesh()).unwrap();
    let body = renderer.upload(&car_body_mesh()).unwrap();
    let wheel = renderer.upload(&wheel_mesh()).unwrap();
    let keys = keyboard(&window);
    let mut car = Car::new(Vec3::ZERO, 0.0);
    let mut camera = camera::Camera::new(&window);
    let mut steer = 0.0_f32;
    let mut spin = 0.0_f32;
    let mut clock = FixedStep::new(1.0 / 120.0, 16);
    let mut previous = None;
    let mut fps = 0.0;

    animate(move |now| {
        let dt = ((now - previous.replace(now).unwrap_or(now)) * 0.001) as f32;
        let mut keys = keys.borrow_mut();
        if std::mem::take(&mut keys.reset) {
            car = Car::new(Vec3::ZERO, 0.0);
            camera.reset();
            steer = 0.0;
            spin = 0.0;
        }
        let input = keys.input();
        for _ in 0..clock.advance(dt) {
            let start = car.position;
            car.step(&input, clock.step_seconds());
            let travel = car.position - start;
            let direction = travel.dot(car.forward()).signum();
            spin -= direction * travel.length() / WHEEL_RADIUS;
        }
        steer += (input.steer * 0.5 - steer) * (1.0 - (-12.0 * dt).exp());

        let (w, h) = resize(&canvas, &window);
        let (view, eye) = camera.view(&car, dt, w as f32 / h as f32);
        let chassis = Mat4::from_translation(car.position) * Mat4::from_rotation_y(car.yaw);
        let model = chassis * Mat4::from_rotation_z(car.roll) * Mat4::from_rotation_x(car.pitch);
        // Keep the tyres on the road while the body leans.
        let wheels = WHEEL_OFFSETS.map(|offset| {
            let angle = if offset.z < 0.0 { steer } else { 0.0 };
            let transform = chassis
                * Mat4::from_translation(offset)
                * Mat4::from_rotation_y(angle)
                * Mat4::from_rotation_x(spin);
            (wheel, transform)
        });
        let items = [
            (map, Mat4::IDENTITY),
            (body, model),
            wheels[0],
            wheels[1],
            wheels[2],
            wheels[3],
        ];
        renderer.draw(&items, view, eye, car.position, w, h);

        if dt > 0.0 {
            fps = if fps == 0.0 {
                dt.recip()
            } else {
                fps * 0.9 + 0.1 / dt
            };
        }
        speed.set_text_content(Some(&format!("{:.0}", car.speed() * 3.6)));
        counter.set_text_content(Some(&format!("{fps:.0} FPS")));
    });
}
