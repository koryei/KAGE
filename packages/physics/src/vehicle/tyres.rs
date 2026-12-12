use super::{Vec3, WheelState, R};

// Normalized slip of one corresponds to the peak. Beyond it the tread slides.
fn grip(s: f32) -> f32 {
    if s <= 1.0 {
        2.0 * s / (1.0 + s * s)
    } else {
        0.76 + 0.24 / s
    }
}

// One tyre really does need all of these inputs.
#[allow(clippy::too_many_arguments)]
pub(super) fn contact(
    w: &mut WheelState,
    v: Vec3,
    load: f32,
    drive: f32,
    brake: f32,
    rear: bool,
    locked: bool,
    dt: f32,
) -> Vec3 {
    let (sin, cos) = w.steer_angle.sin_cos();
    let forward = Vec3::new(-sin, 0.0, -cos);
    let right = Vec3::new(cos, 0.0, -sin);
    let u = v.dot(forward);
    let side = v.dot(right);
    if locked {
        w.slipping = v.length() > 0.5 && load > 0.0;
        return -v * (0.72 * load / v.length().max(0.6));
    }

    // Fade into viscous friction near rest rather than dividing by road speed.
    let reference = u.abs().max(2.0);
    let angle = side.atan2(reference);
    let lateral = angle / if rear { 0.145 } else { 0.18 };
    let capacity = load * if rear { 1.12 } else { 1.06 };
    let demand = drive - brake * (u / 0.5).clamp(-1.0, 1.0);
    // Quasi-static wheel: invert the rising branch for the requested torque.
    // Traction control leaves room for lateral grip as rear slip builds.
    let limit = if drive != 0.0 {
        0.96 / (1.0 + 2.5 * lateral.abs())
    } else {
        0.98
    };
    let fraction = (demand / capacity.max(1.0)).clamp(-limit, limit);
    let ratio = 0.12 * fraction / (1.0 + (1.0 - fraction * fraction).sqrt());
    let tread = u + ratio * reference;
    w.spin_angle += tread * dt / R;
    let longitudinal = (tread - u) / reference / 0.12;
    let slip = longitudinal.hypot(lateral);
    w.slipping = slip > 1.0 && load > 0.0;
    let scale = capacity * grip(slip) / slip.max(1e-6);
    (forward * longitudinal - right * lateral) * scale
}
