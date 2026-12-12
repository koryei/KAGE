use glam::Vec3;

pub const NAME: &str = "kage-world";

#[derive(Debug, Clone, Copy)]
pub struct Block {
    pub center: Vec3,
    /// Full width, height, and depth in metres.
    pub size: Vec3,
    /// Linear RGB, with each channel in 0..=1.
    pub color: [f32; 3],
}

fn block(center: [f32; 3], size: [f32; 3], color: [f32; 3]) -> Block {
    Block {
        center: Vec3::new(center[0], center[1], center[2]),
        size: Vec3::new(size[0], size[1], size[2]),
        color,
    }
}

fn random(seed: &mut u32) -> f32 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 17;
    *seed ^= *seed << 5;
    (*seed >> 8) as f32 / 16_777_216.0
}

pub fn test_map() -> Vec<Block> {
    let mut blocks = vec![block(
        [0.0, -0.5, 0.0],
        [600.0, 1.0, 600.0],
        [0.08, 0.085, 0.09],
    )];
    let mut seed = 42;
    for cross_road in [false, true] {
        // Swap X and Z to lay out the same features along the cross road.
        let oriented = |mut center: [f32; 3], mut size: [f32; 3], color| {
            if cross_road {
                center.swap(0, 2);
                size.swap(0, 2);
            }
            block(center, size, color)
        };
        for i in -29_i32..=29 {
            if i != 0 {
                blocks.push(oriented(
                    [0.0, 0.01, i as f32 * 10.0],
                    [0.15, 0.02, 3.0],
                    [0.86, 0.82, 0.64],
                ));
            }
        }
        for side in [-1.0, 1.0] {
            // Leave the intersection clear, including the crossing road's edges.
            for i in -14..=14 {
                if i != 0 {
                    let color = if i % 2 == 0 {
                        [0.9, 0.3, 0.04]
                    } else {
                        [0.05, 0.55, 0.8]
                    };
                    blocks.push(oriented(
                        [side * 9.5, 0.5, i as f32 * 20.0],
                        [0.25, 1.0, 0.25],
                        color,
                    ));
                }
            }
            for direction in [-1.0, 1.0] {
                for i in 0..9 {
                    let height = 4.0 + 22.0 * random(&mut seed);
                    let tint = random(&mut seed);
                    blocks.push(oriented(
                        [
                            side * 21.0,
                            height * 0.5,
                            direction * (45.0 + i as f32 * 28.0),
                        ],
                        [14.0, height, 12.0 + 8.0 * random(&mut seed)],
                        [0.58 + 0.3 * tint, 0.28 + 0.32 * tint, 0.16 + 0.24 * tint],
                    ));
                }
            }
        }
    }
    blocks
}

pub fn car_body() -> Vec<Block> {
    let red = [0.72, 0.026, 0.02];
    let glass = [0.035, 0.052, 0.065];
    let rubber = [0.015, 0.015, 0.018];
    // The low nose is at -Z; the rear deck and wing are at +Z.
    let mut blocks = vec![
        block([0.0, 0.45, 0.22], [1.84, 0.48, 4.02], red),
        block([0.0, 0.39, -1.84], [1.78, 0.32, 0.82], red),
        block([0.0, 0.89, -0.26], [1.42, 0.42, 1.64], glass),
        block([0.0, 1.15, -0.15], [1.36, 0.10, 1.26], red),
        block([0.0, 1.04, 1.93], [1.88, 0.10, 0.36], red),
    ];
    for side in [-1.0, 1.0] {
        blocks.push(block([side * 0.65, 0.84, 1.93], [0.12, 0.32, 0.16], rubber));
        for z in [-1.38, 1.44] {
            blocks.push(block([side * 0.85, 0.32, z], [0.30, 0.64, 0.68], rubber));
        }
    }
    blocks
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn name_is_set() {
        assert_eq!(NAME, "kage-world");
    }

    #[test]
    fn map_keeps_roads_clear() {
        let map = test_map();
        let ground = map[0];
        assert_eq!(ground.size, Vec3::new(600.0, 1.0, 600.0));
        assert_eq!(ground.center.y + ground.size.y * 0.5, 0.0);
        assert!(map.iter().filter(|b| b.size.y >= 4.0).count() >= 40);
        for b in map.iter().skip(1).filter(|b| b.size.y > 0.02) {
            let edge = b.center.abs() - b.size * 0.5;
            assert!(edge.x >= 7.0 && edge.z >= 7.0);
            assert!(edge.x.hypot(edge.z) >= 8.0);
        }
    }

    #[test]
    fn car_fits_and_touches_ground() {
        let mut min = Vec3::splat(f32::INFINITY);
        let mut max = Vec3::splat(f32::NEG_INFINITY);
        for b in car_body() {
            min = min.min(b.center - b.size * 0.5);
            max = max.max(b.center + b.size * 0.5);
        }
        let size = max - min;
        assert_eq!(min.y, 0.0);
        assert!(size.x <= 2.2 && size.y <= 1.4 && size.z <= 4.8);
    }
}
