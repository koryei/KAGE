use super::{Helicopter, Mode, Vehicle};
use glam::{Quat, Vec3};
use kage_physics::jet::Jet;
use web_sys::Document;

pub fn hint(document: &Document) {
    // Keep walking controls visible even when the dashboard is hidden.
    let hint = document.create_element("div").unwrap();
    hint.set_id("foot-controls");
    hint.set_inner_html(
        r#"<style>
        #foot-controls {position:fixed;top:12px;left:50%;transform:translateX(-50%);
            background:#141820cc;color:white;padding:6px 12px;font:14px sans-serif;
            pointer-events:none;z-index:10;border-radius:5px}
        body[data-foot] :is(#hud,#instruments,#dash,#dashboard,#speed,#gear,#rpm,
            #speedometer,#tachometer,#gauges,canvas:not(#game)) {display:none!important}
        </style>E · Leave when stopped / enter nearest car, helicopter or jet · WASD move · Shift sprint · Space jump"#,
    );
    document.body().unwrap().append_child(&hint).unwrap();
}

pub fn target(
    player: &Mode,
    car: &Vehicle,
    heli: &Helicopter,
    jet: &Jet,
) -> (Vec3, Quat, f32, bool, &'static str) {
    match player {
        Mode::Foot(walker) => (
            walker.position(),
            Quat::IDENTITY,
            walker.velocity().length(),
            !walker.grounded(),
            "foot",
        ),
        Mode::Helicopter => (
            heli.position(),
            heli.orientation(),
            heli.speed(),
            !heli.landed(),
            "helicopter",
        ),
        Mode::Jet => (
            jet.position(),
            jet.orientation(),
            jet.speed(),
            !jet.landed(),
            "jet",
        ),
        Mode::Car => (
            car.position(),
            car.orientation(),
            car.speed(),
            car.airborne(),
            "car",
        ),
    }
}
