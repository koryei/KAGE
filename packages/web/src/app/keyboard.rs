use std::{cell::RefCell, collections::HashSet, rc::Rc};

use kage_physics::vehicle::CarInput;
use wasm_bindgen::{closure::Closure, JsCast};
use web_sys::{KeyboardEvent, Window};

#[derive(Default)]
pub struct Keys {
    pub held: HashSet<String>,
    pub tuning: bool,
    pub reset: bool,
    pub toggle: bool,
    pub debug: bool,
    pub time_step: i8,
}

impl Keys {
    pub fn input(&self) -> CarInput {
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

pub fn listen(window: &Window) -> Rc<RefCell<Keys>> {
    let keys = Rc::new(RefCell::new(Keys::default()));
    for (name, pressed) in [("keydown", true), ("keyup", false)] {
        let state = keys.clone();
        let listener = Closure::<dyn FnMut(KeyboardEvent)>::new(move |event: KeyboardEvent| {
            if pressed && (event.ctrl_key() || event.meta_key() || event.alt_key()) {
                return;
            }
            let code = event.code();
            if matches!(code.as_str(), "KeyT" | "Tab") {
                event.prevent_default();
                if pressed && !event.repeat() {
                    let mut keys = state.borrow_mut();
                    *keys = Keys {
                        tuning: !keys.tuning,
                        debug: keys.debug,
                        ..Keys::default()
                    };
                }
                return;
            }
            if code == "Backquote" {
                event.prevent_default();
                if pressed && !event.repeat() {
                    let mut keys = state.borrow_mut();
                    keys.debug = !keys.debug;
                }
                return;
            }
            if state.borrow().tuning {
                return;
            }
            if matches!(code.as_str(), "BracketLeft" | "BracketRight") {
                event.prevent_default();
                if pressed {
                    let mut keys = state.borrow_mut();
                    keys.time_step += if code == "BracketRight" { 1 } else { -1 };
                }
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
