mod fallen;

use super::*;
use fallen::Fallen;
use kage_assets::props;
use kage_core::{
    mesh::{Material, Mesh},
    sim::PropKind,
};
use kage_render::MeshId;
use std::collections::VecDeque;
use wasm_bindgen::prelude::wasm_bindgen;

// Batch soft sprites in one browser call, without touching scene meshes.
#[wasm_bindgen(inline_js = r#"
let ctx;
export function paint(data,w,h) {
    if (!ctx) {
        const layer = document.createElement('canvas');
        layer.style.cssText = 'position:fixed;inset:0;width:100%;height:100%;pointer-events:none';
        document.getElementById('game').after(layer);
        ctx = layer.getContext('2d');
    }
    const c = ctx.canvas;
    if (c.width !== w || c.height !== h) { c.width=w; c.height=h; }
    ctx.clearRect(0,0,w,h);
    for (let i=0;i<data.length;i+=5) {
        const x=data[i], y=data[i+1], r=data[i+2];
        const color=['#d9d8d2','#c69b73','#90dfff','#ffbd48'][data[i+4]];
        const g=ctx.createRadialGradient(x,y,0,x,y,r);
        g.addColorStop(0,color); g.addColorStop(1,color+'00');
        ctx.globalAlpha=data[i+3]; ctx.fillStyle=g;
        ctx.fillRect(x-r,y-r,2*r,2*r);
    }
}
"#)]
extern "C" {
    fn paint(data: &[f32], w: i32, h: i32);
}

struct Puff {
    p: Vec3,
    v: Vec3,
    age: f32,
    kind: u8,
}

struct Chip {
    kind: PropKind,
    p: Vec3,
    v: Vec3,
    angle: f32,
    settled: bool,
}

#[derive(Default)]
pub struct Effects {
    chips: VecDeque<Chip>,
    chip_ids: Vec<(PropKind, MeshId)>,
    fallen: Fallen,
    /// Broken hydrants: where the water comes out and how long it has left.
    jets: Vec<(Vec3, f32)>,
    smoke: VecDeque<Puff>,
    sprites: Vec<f32>,
    marks: Mesh,
    mark_id: Option<MeshId>,
    previous: [Option<Vec3>; 4],
    smoke_delay: [f32; 4],
    dirty: bool,
    cursor: usize,
    next: f64,
}

fn scatter() -> Vec3 {
    let random = || js_sys::Math::random() as f32;
    Vec3::new(random() - 0.5, random() + 0.2, random() - 0.5)
}

impl Effects {
    fn puff(&mut self, p: Vec3, kind: u8) {
        if self.smoke.len() == 256 {
            self.smoke.pop_front();
        }
        let speed = [1., 2., 5., 8.][usize::from(kind)];
        self.smoke.push_back(Puff {
            p,
            v: scatter() * speed,
            age: 0.,
            kind,
        });
    }

    /// `yaw` is how the broken object was standing, so it falls from that pose.
    pub fn event(&mut self, event: Event, yaw: f32) {
        match event {
            Event::Broke {
                position,
                velocity,
                kind,
                ..
            } => {
                self.fallen.add(kind, position, velocity, yaw);
                let pieces = if kind == PropKind::GlassPane { 28 } else { 9 };
                for _ in 0..pieces {
                    if self.chips.len() == 256 {
                        self.chips.pop_front();
                    }
                    let spread = scatter();
                    self.chips.push_back(Chip {
                        kind,
                        p: position + Vec3::Y * (0.4 + spread.y),
                        v: velocity * 0.3 + spread * 6.,
                        angle: 0.,
                        settled: false,
                    });
                }
                for _ in 0..9 {
                    self.puff(position, 1);
                }
                if kind == PropKind::Hydrant {
                    self.jets.push((position, 8.));
                }
            }
            Event::Crash { position, .. } => {
                for _ in 0..8 {
                    self.puff(position, 3);
                    self.puff(position, 1);
                }
            }
            Event::Splash { position } => {
                for _ in 0..24 {
                    self.puff(position, 2);
                }
            }
        }
    }

    pub fn step(&mut self, dt: f32, ground: &dyn Ground) {
        self.fallen.step(dt, ground);
        self.spray(dt);
        for delay in &mut self.smoke_delay {
            *delay -= dt;
        }
        for chip in &mut self.chips {
            if chip.settled {
                continue;
            }
            chip.v.y -= 9.81 * dt;
            chip.p += chip.v * dt;
            chip.angle += chip.v.length() * dt;
            let floor = ground.contact(chip.p.x, chip.p.z).height + 0.05;
            if chip.p.y <= floor {
                chip.p.y = floor;
                chip.settled = true;
            }
        }
        self.smoke.retain_mut(|s| {
            s.age += if s.kind == 3 { dt * 3. } else { dt };
            // Water falls back down; smoke and sparks hang in the air.
            if s.kind == 2 {
                s.v.y -= 9.81 * dt;
            }
            s.p += s.v * dt;
            s.age < 1.
        });
    }

    /// A fountain from each broken hydrant.
    fn spray(&mut self, dt: f32) {
        let mut outlets = Vec::new();
        self.jets.retain_mut(|(at, left)| {
            *left -= dt;
            outlets.push(*at);
            *left > 0.
        });
        for at in outlets {
            let drift = scatter();
            if self.smoke.len() == 256 {
                self.smoke.pop_front();
            }
            self.smoke.push_back(Puff {
                p: at + Vec3::Y * 0.4,
                v: Vec3::new(drift.x * 2., 7. + drift.y, drift.z * 2.),
                age: 0.,
                kind: 2,
            });
        }
    }

    pub fn detach(&mut self) {
        self.previous = [None; 4];
    }

    pub fn skids(&mut self, car: &Vehicle, ground: &dyn Ground) {
        for (i, w) in car.wheels().into_iter().enumerate() {
            let Some(p) = w.contact.filter(|_| w.slip >= 1.) else {
                self.previous[i] = None;
                continue;
            };
            let n = ground.contact(p.x, p.z).normal;
            let end = p + n * 0.02;
            if self.smoke_delay[i] <= 0. {
                self.puff(end, 0);
                self.smoke_delay[i] = 0.045;
            }
            let Some(start) = self.previous[i] else {
                self.previous[i] = Some(end);
                continue;
            };
            if start.distance(end) < 0.18 {
                continue;
            }
            self.previous[i] = Some(end);
            let side = n.cross(end - start).normalize_or_zero() * 0.11;
            self.marks.push_quad(
                start - side,
                end - side,
                end + side,
                start + side,
                [0.023, 0.022, 0.021],
                Material::Rubber,
            );
            let vertices = &mut self.marks.vertices;
            if vertices.len() > 24_000 {
                vertices.copy_within(24_000.., self.cursor);
                vertices.truncate(24_000);
                self.cursor = (self.cursor + 6) % 24_000;
            }
            self.dirty = true;
        }
    }

    pub fn draw(&mut self, renderer: &mut Renderer, items: &mut Vec<(MeshId, Mat4)>, now: f64) {
        if self.dirty && now >= self.next {
            if let Some(id) = self.mark_id {
                let _ = renderer.update(id, &self.marks);
            } else {
                self.mark_id = Some(renderer.upload(&self.marks).unwrap());
            }
            self.dirty = false;
            self.next = now + 100.;
        }
        if let Some(id) = self.mark_id {
            items.push((id, Mat4::IDENTITY));
        }
        self.fallen.draw(renderer, items);
        for chip in &self.chips {
            let id = match self.chip_ids.iter().find(|(kind, _)| *kind == chip.kind) {
                Some((_, id)) => *id,
                None => {
                    let id = renderer.upload(&props::debris_mesh(chip.kind)).unwrap();
                    self.chip_ids.push((chip.kind, id));
                    id
                }
            };
            items.push((
                id,
                Mat4::from_translation(chip.p)
                    * Mat4::from_rotation_y(chip.angle)
                    * Mat4::from_rotation_x(chip.angle * 1.7),
            ));
        }
    }

    pub fn puffs(&mut self, view: Mat4, w: i32, h: i32) {
        if self.sprites.is_empty() && self.smoke.is_empty() {
            return;
        }
        self.sprites.clear();
        for s in &self.smoke {
            let clip = view * s.p.extend(1.);
            if clip.w < 0.5 {
                continue;
            }
            let p = clip / clip.w;
            let spark = s.kind == 3;
            let size = if spark { 0.05 } else { 0.18 + s.age * 0.8 };
            let opacity = if spark { 1. } else { 0.28 };
            self.sprites.extend_from_slice(&[
                (1. + p.x) * w as f32 * 0.5,
                (1. - p.y) * h as f32 * 0.5,
                size * h as f32 / clip.w,
                opacity * (1. - s.age),
                f32::from(s.kind),
            ]);
        }
        paint(&self.sprites, w, h);
    }
}
