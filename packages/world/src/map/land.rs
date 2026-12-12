use glam::vec3;
use kage_core::{
    mesh::{Material, Mesh},
    sim::{Contact, Surface},
};

const STREETS: [f32; 5] = [-180., -90., 0., 90., 180.];
const CROSS: [f32; 8] = [-376., -278., -194., -90., 0., 90., 180., 252.];

fn hill(x: f32, z: f32) -> (f32, f32, f32) {
    if x.abs() >= 190. || !(-500. ..-120.).contains(&z) {
        return (0., 0., 0.);
    }
    let (h, dz) = if z < -400. {
        ((500. + z) * 0.27, 0.27)
    } else if z <= -352. {
        (27., 0.)
    } else {
        let block = ((-z - 120.) / 84.).floor();
        let run = -z - 120. - block * 84.;
        (
            9. * block + run.min(64.) * 9. / 64.,
            if run < 64. { -9. / 64. } else { 0. },
        )
    };
    let t = ((x.abs() - 120.) / 70.).max(0.);
    let weight = 1. - t * t * (3. - 2. * t);
    (
        h * weight,
        -x.signum() * h * 6. * t * (1. - t) / 70.,
        dz * weight,
    )
}

fn deck(x: f32) -> (f32, f32) {
    if x < 290. {
        ((x - 210.) * 0.15, 0.15)
    } else if x > 530. {
        ((610. - x) * 0.15, -0.15)
    } else {
        (12., 0.)
    }
}

fn surface(x: f32, z: f32) -> Surface {
    use Surface::*;
    if (210. ..=610.).contains(&x) && z.abs() <= 8. {
        return Asphalt;
    }
    if x > 215. {
        return if (610. ..=720.).contains(&x) && z.abs() <= 80. {
            if z.abs() <= 8. && x <= 680. {
                Asphalt
            } else {
                Grass
            }
        } else {
            Water
        };
    }
    if (x + 420.).abs() <= 20. && z.abs() <= 320. || (-440. ..=210.).contains(&x) && z.abs() <= 8. {
        return Asphalt;
    }
    if (-400. ..=-260.).contains(&x) && z.abs() <= 120. {
        return Paving;
    }
    if x > 205. {
        return Sand;
    }
    if x >= 196. {
        return Paving;
    }
    let mut distance = f32::INFINITY;
    if (-500. ..=260.).contains(&z) {
        for axis in STREETS {
            if z >= -110. || axis.abs() <= 90. {
                distance = distance.min((x - axis).abs());
            }
        }
    }
    for axis in CROSS {
        if x.abs() <= if axis < -110. { 104. } else { 194. } {
            distance = distance.min((z - axis).abs());
        }
    }
    if distance <= 8. {
        Asphalt
    } else if distance <= 14. || (x.abs() <= 180. && (-90. ..=252.).contains(&z)) {
        Paving
    } else {
        Grass
    }
}

pub(super) fn contact(x: f32, z: f32) -> Contact {
    let surface = surface(x, z);
    let (height, dx, dz) = if surface == Surface::Water {
        (-1.5, 0., 0.)
    } else if (210. ..=610.).contains(&x) && z.abs() <= 8. {
        let (h, slope) = deck(x);
        (h, slope, 0.)
    } else {
        hill(x, z)
    };
    Contact {
        height,
        normal: vec3(-dx, 1., -dz).normalize(),
        surface,
    }
}

fn cuts(mut values: Vec<i32>, roads: &[f32]) -> Vec<f32> {
    for &road in roads {
        for offset in [-14, -8, 8, 14] {
            values.push(road as i32 + offset);
        }
    }
    values.sort_unstable();
    values.dedup();
    values.into_iter().map(|n| n as f32).collect()
}

pub(super) fn draw(m: &mut Mesh) {
    let mut xs = vec![
        -800, -440, -400, -260, -194, 194, 196, 205, 210, 215, 290, 530, 610, 680, 720, 800,
    ];
    // Only the easing bands need fine lateral subdivision.
    for i in 120..=190 {
        xs.extend([-i, i]);
    }
    let xs = cuts(xs, &STREETS);
    let mut zs = vec![-800, -320, -120, -110, -80, 80, 120, 260, 320, 800];
    zs.extend((-500..=-120).step_by(4));
    let zs = cuts(zs, &CROSS);
    for x in xs.windows(2) {
        for z in zs.windows(2) {
            let mid = (x[0] + x[1]) * 0.5;
            let kind = surface(mid, (z[0] + z[1]) * 0.5);
            let (color, mat) = match kind {
                Surface::Grass => ([0.35, 0.48, 0.19], Material::Matte),
                Surface::Sand => ([0.88, 0.72, 0.44], Material::Matte),
                Surface::Water => ([0.03, 0.34, 0.48], Material::Water),
                Surface::Paving => (kage_assets::STONE, Material::Paving),
                Surface::Asphalt => ([0.084, 0.087, 0.099], Material::Asphalt),
            };
            // Sample each shoreline face on its own side of the discontinuity.
            let p = |a, b| {
                let y = if kind == Surface::Water {
                    -1.5
                } else if mid > 210. && mid < 610. && kind == Surface::Asphalt {
                    deck(a).0
                } else {
                    hill(a, b).0
                };
                vec3(a, y, b)
            };
            m.push_quad(
                p(x[0], z[0]),
                p(x[0], z[1]),
                p(x[1], z[1]),
                p(x[1], z[0]),
                color,
                mat,
            );
        }
    }
}
