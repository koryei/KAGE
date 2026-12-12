//! Self-driving cars and people on the pavement (not written yet).

use glam::Vec3;
use kage_core::sim::Ground;

/// A car or a person, as the game needs to draw it.
#[derive(Clone, Copy, Debug)]
pub struct Actor {
    pub position: Vec3,
    pub yaw: f32,
    /// Walk cycle from 0 to 1 for people, distance driven for cars.
    pub phase: f32,
    /// What a person is saying right now.
    pub line: Option<&'static str>,
    /// Which look to use.
    pub variant: usize,
}

#[derive(Default)]
pub struct Life {
    cars: Vec<Actor>,
    people: Vec<Actor>,
}

impl Life {
    pub fn new(_traffic: Vec<Vec<Vec3>>, _sidewalks: Vec<Vec<Vec3>>) -> Self {
        Self::default()
    }

    pub fn update(&mut self, _dt: f32, _player: Vec3, _player_speed: f32, _ground: &dyn Ground) {}

    pub fn cars(&self) -> &[Actor] {
        &self.cars
    }

    pub fn people(&self) -> &[Actor] {
        &self.people
    }

    /// Solid boxes around the traffic, so the player can crash into it.
    pub fn car_boxes(&self) -> Vec<(Vec3, Vec3)> {
        Vec::new()
    }
}
