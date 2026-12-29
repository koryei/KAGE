mod standing;

use super::*;
use kage_assets::{aircraft::helicopter as craft, people, props, vehicles::wayno};
use kage_core::{
    mesh::Mesh,
    sim::{dented, Breakable, Dent, PropKind},
};
use kage_render::MeshId;
use standing::Standing;

type Items = Vec<(MeshId, Mat4)>;

pub struct Models {
    map: MeshId,
    pristine: Mesh,
    body: MeshId,
    dents: usize,
    wheel: MeshId,
    heli: MeshId,
    jet: MeshId,
    rotor: MeshId,
    tail: MeshId,
    traffic: MeshId,
    lidar: MeshId,
    people: Vec<MeshId>,
    shapes: Vec<(PropKind, Mesh)>,
    standing: Standing,
}

impl Models {
    pub fn new(renderer: &mut Renderer) -> Self {
        use PropKind::*;
        let mut upload = |mesh: &Mesh| renderer.upload(mesh).unwrap();
        let pristine = car_body_mesh();
        let mut walkers = Vec::new();
        for variant in 0..people::VARIANTS {
            for pose in 0..people::POSES {
                walkers.push(upload(&people::mesh(variant, pose)));
            }
        }
        let kinds = [
            StreetLamp,
            Hydrant,
            GlassPane,
            Bench,
            Bin,
            Cone,
            TrafficLight,
        ];
        let jet = kage_assets::aircraft::jet::mesh();
        let mut map = world::static_mesh();
        // The map includes a copy of the aircraft. Remove its vertex run once so
        // the same movable model can serve both parked and flying states.
        let count = jet.vertices.len();
        let parked = map.vertices.windows(count).position(|run| {
            let start = Vec3::from(run[0].position);
            if start.distance_squared(world::JET_PARKING) > 225. {
                return false;
            }
            run.iter().zip(&jet.vertices).all(|(a, b)| {
                let height = a.position[1] - world::JET_PARKING.y;
                a.color == b.color && (height - b.position[1]).abs() < 0.01
            })
        });
        if let Some(start) = parked {
            map.vertices.drain(start..start + count);
        }
        Self {
            map: upload(&map),
            jet: upload(&jet),
            body: upload(&pristine),
            pristine,
            dents: 0,
            wheel: upload(&wheel_mesh()),
            heli: upload(&craft::body_mesh()),
            rotor: upload(&craft::rotor_mesh()),
            tail: upload(&craft::tail_rotor_mesh()),
            traffic: upload(&wayno::body_mesh()),
            lidar: upload(&wayno::lidar_mesh()),
            people: walkers,
            shapes: kinds
                .into_iter()
                .map(|kind| (kind, props::mesh(kind)))
                .collect(),
            standing: Standing::default(),
        }
    }

    pub fn player(
        &mut self,
        renderer: &mut Renderer,
        items: &mut Items,
        car: &Vehicle,
        heli: &Helicopter,
        jet: &Jet,
    ) {
        if self.dents != car.dents().len() {
            self.dents = car.dents().len();
            // Drawn a little deeper than the physics measures, so damage reads
            // from the chase camera.
            let shown: Vec<_> = car
                .dents()
                .iter()
                .map(|dent| Dent {
                    depth: dent.depth * 1.8,
                    radius: dent.radius * 1.4,
                    ..*dent
                })
                .collect();
            let _ = renderer.update(self.body, &dented(&self.pristine, &shown));
        }
        items.push((self.map, Mat4::IDENTITY));
        items.push((
            self.body,
            Mat4::from_rotation_translation(car.orientation(), car.position()),
        ));
        for wheel in car.wheels() {
            let transform = Mat4::from_translation(wheel.centre)
                * Mat4::from_rotation_y(car.yaw() + wheel.steer_angle)
                * Mat4::from_rotation_x(-wheel.spin_angle);
            items.push((self.wheel, transform));
        }
        items.push((
            self.jet,
            Mat4::from_rotation_translation(jet.orientation(), jet.position()),
        ));
        let base = Mat4::from_rotation_translation(heli.orientation(), heli.position());
        let angle = heli.rotor_angle();
        items.push((self.heli, base));
        items.push((
            self.rotor,
            base * Mat4::from_translation(craft::ROTOR_OFFSET) * Mat4::from_rotation_y(angle),
        ));
        items.push((
            self.tail,
            base * Mat4::from_translation(craft::TAIL_ROTOR_OFFSET)
                * Mat4::from_rotation_x(angle * 4.),
        ));
    }

    pub fn street(
        &mut self,
        renderer: &mut Renderer,
        items: &mut Items,
        life: &Life,
        props: &[Breakable],
        pos: Vec3,
        time: f32,
    ) {
        let place = |p, yaw| Mat4::from_translation(p) * Mat4::from_rotation_y(yaw);
        self.standing
            .draw(renderer, items, props, &self.shapes, pos);
        for car in life.cars() {
            if car.position.distance_squared(pos) <= 40_000. {
                let base = place(car.position, car.yaw);
                items.push((self.traffic, base));
                items.push((self.lidar, base * place(wayno::LIDAR_OFFSET, time * 12.)));
            }
        }
        for person in life.people() {
            if person.position.distance_squared(pos) <= 40_000. {
                let pose = (person.phase * 2.) as usize % people::POSES;
                let index = person.variant % people::VARIANTS * people::POSES + pose;
                items.push((self.people[index], place(person.position, person.yaw)));
            }
        }
    }
}
