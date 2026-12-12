//! Everything breakable that is still standing, merged into one mesh per patch of
//! city. Drawing each shop window by itself took thousands of draw calls a frame,
//! which ran the browser out of graphics memory.

use super::*;

/// Width of one patch, in metres.
const TILE: f32 = 90.;
/// Patches whose middle is further than this from the player are not drawn.
const REACH: f32 = 300.;

struct Tile {
    key: (i32, i32),
    members: Vec<usize>,
    mesh: MeshId,
    standing: usize,
}

#[derive(Default)]
pub struct Standing {
    tiles: Vec<Tile>,
}

fn key(position: Vec3) -> (i32, i32) {
    (
        (position.x / TILE).floor() as i32,
        (position.z / TILE).floor() as i32,
    )
}

/// One mesh holding every member that has not been broken, in place.
fn merge(members: &[usize], all: &[Breakable], shapes: &[(PropKind, Mesh)]) -> Mesh {
    let mut merged = Mesh::default();
    for prop in members.iter().map(|&i| &all[i]).filter(|p| !p.broken) {
        let Some((_, shape)) = shapes.iter().find(|(kind, _)| *kind == prop.kind) else {
            continue;
        };
        let turn = glam::Quat::from_rotation_y(prop.yaw);
        merged.vertices.extend(shape.vertices.iter().map(|&vertex| {
            let mut placed = vertex;
            placed.position = (turn * Vec3::from_array(vertex.position) + prop.position).to_array();
            placed.normal = (turn * Vec3::from_array(vertex.normal)).to_array();
            placed
        }));
    }
    merged
}

fn standing(members: &[usize], all: &[Breakable]) -> usize {
    members.iter().filter(|&&i| !all[i].broken).count()
}

impl Standing {
    pub fn draw(
        &mut self,
        renderer: &mut Renderer,
        items: &mut Items,
        all: &[Breakable],
        shapes: &[(PropKind, Mesh)],
        player: Vec3,
    ) {
        if self.tiles.is_empty() {
            self.build(renderer, all, shapes);
        }
        for tile in &mut self.tiles {
            let left = standing(&tile.members, all);
            if left != tile.standing {
                tile.standing = left;
                let _ = renderer.update(tile.mesh, &merge(&tile.members, all, shapes));
            }
            let middle = Vec3::new(
                (tile.key.0 as f32 + 0.5) * TILE,
                player.y,
                (tile.key.1 as f32 + 0.5) * TILE,
            );
            if left > 0 && middle.distance_squared(player) <= REACH * REACH {
                items.push((tile.mesh, Mat4::IDENTITY));
            }
        }
    }

    fn build(&mut self, renderer: &mut Renderer, all: &[Breakable], shapes: &[(PropKind, Mesh)]) {
        let mut groups: Vec<((i32, i32), Vec<usize>)> = Vec::new();
        for (index, prop) in all.iter().enumerate() {
            let patch = key(prop.position);
            match groups.iter_mut().find(|(k, _)| *k == patch) {
                Some((_, members)) => members.push(index),
                None => groups.push((patch, vec![index])),
            }
        }
        self.tiles = groups
            .into_iter()
            .map(|(key, members)| Tile {
                key,
                standing: standing(&members, all),
                mesh: renderer.upload(&merge(&members, all, shapes)).unwrap(),
                members,
            })
            .collect();
    }
}
