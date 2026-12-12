use super::land::contact;
use glam::{vec3, Vec3};

fn circuit(left: f32, north: f32, right: f32, south: f32) -> Vec<Vec3> {
    let mut points = Vec::new();
    let corners = [
        (left, south),
        (left, north),
        (right, north),
        (right, south),
        (left, south),
    ];
    for edge in corners.windows(2) {
        let (x, z) = edge[0];
        let dx = edge[1].0 - x;
        let dz = edge[1].1 - z;
        let count = ((dx.abs() + dz.abs()) / 8.).ceil() as usize;
        for i in 0..count {
            let t = i as f32 / count as f32;
            let (a, b) = (x + dx * t, z + dz * t);
            points.push(vec3(a, contact(a, b).height, b));
        }
    }
    points.push(points[0]);
    points
}

pub(super) fn traffic() -> Vec<Vec<Vec3>> {
    let mut routes = vec![
        circuit(4., -86., 176., 176.),
        circuit(-176., 4., -4., 248.),
        circuit(4., -372., 86., 86.),
        circuit(-86., -274., -4., -94.),
    ];
    // Reverse the narrow loop for eastbound traffic on the south half.
    let mut bridge = circuit(90., -4., 660., 4.);
    bridge.reverse();
    routes.push(bridge);
    routes
}

pub(super) fn walks() -> Vec<Vec<Vec3>> {
    let mut routes = Vec::new();
    for x in [-180., -90., 0., 90.] {
        for z in [-90., 0., 90.] {
            routes.push(circuit(x + 11.5, z + 11.5, x + 78.5, z + 78.5));
        }
    }
    routes
}
