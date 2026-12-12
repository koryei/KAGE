#[path = "targets.rs"]
mod targets;
use glow::{HasContext, *};
use targets::{Size, Target, Targets};

#[cfg(target_arch = "wasm32")]
fn seconds() -> f64 {
    js_sys::Date::now() * 0.001
}

#[cfg(not(target_arch = "wasm32"))]
fn seconds() -> f64 {
    use std::time::Instant;
    static START: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_secs_f64()
}

fn adaptation(dt: f32) -> f32 {
    1.0 - (-1.6 * dt.max(0.0)).exp()
}

pub struct Post {
    program: Program,
    format: u32,
    targets: Targets,
    last: Option<f64>,
}

impl Post {
    pub fn new(gl: &Context) -> Result<Self, String> {
        let format = if gl.supported_extensions().contains("EXT_color_buffer_float") {
            RGBA16F
        } else {
            RGBA8
        };
        let mut viewport = [0; 4];
        unsafe {
            gl.get_parameter_i32_slice(VIEWPORT, &mut viewport);
        }
        let size = (viewport[2].max(1), viewport[3].max(1));
        let program = super::build_program(
            gl,
            include_str!("../shaders/sky.vert"),
            include_str!("../shaders/post.frag"),
        )?;
        let targets = Targets::new(gl, size, format)
            .inspect_err(|_| unsafe { gl.delete_program(program) })?;
        Ok(Self {
            program,
            format,
            targets,
            last: None,
        })
    }

    pub fn begin(&mut self, gl: &Context, size: Size) {
        // draw returns (), so keep rendering at the last good size on allocation failure.
        if self.targets.scene.size != size {
            if let Ok(next) = Targets::new(gl, size, self.format) {
                self.targets.destroy(gl);
                self.targets = next;
                self.last = None;
            }
        }
        self.targets.scene.bind(gl);
    }

    pub fn finish(&mut self, gl: &Context, screen: Size, vp: glam::Mat4) {
        let now = seconds();
        let weight = self
            .last
            .replace(now)
            .map_or(1.0, |t| adaptation((now - t) as f32));
        let p = self.program;
        let t = &mut self.targets;
        unsafe {
            gl.disable(DEPTH_TEST);
            gl.use_program(Some(p));
            let uniform = |name| gl.get_uniform_location(p, name);
            for (i, name) in ["source", "extra", "exposure", "depthMap", "effects"]
                .iter()
                .enumerate()
            {
                gl.uniform_1_i32(uniform(name).as_ref(), i as i32);
            }
            gl.uniform_1_f32(uniform("weight").as_ref(), weight);
            gl.uniform_1_f32(
                uniform("threshold").as_ref(),
                if self.format == RGBA16F { 1.65 } else { 0.82 },
            );
            gl.active_texture(TEXTURE3);
            gl.bind_texture(TEXTURE_2D, t.scene.depth);
            let sun = vp * crate::SUN.normalize().extend(0.0);
            gl.uniform_3_f32(uniform("sunClip").as_ref(), sun.x, sun.y, sun.w);
            gl.uniform_matrix_4_f32_slice(
                uniform("invVP").as_ref(),
                false,
                &vp.inverse().to_cols_array(),
            );
            let mode = uniform("mode");
            let pass = |kind, dst: Option<&Target>, inputs: &[&Target]| {
                if let Some(out) = dst {
                    out.bind(gl);
                } else {
                    gl.bind_framebuffer(FRAMEBUFFER, None);
                    gl.viewport(0, 0, screen.0, screen.1);
                }
                for unit in 0..3 {
                    gl.active_texture(TEXTURE0 + unit as u32);
                    gl.bind_texture(
                        TEXTURE_2D,
                        Some(inputs.get(unit).unwrap_or(&inputs[0]).color),
                    );
                }
                gl.uniform_1_i32(mode.as_ref(), kind);
                gl.draw_arrays(TRIANGLES, 0, 3);
            };
            pass(7, Some(&t.effects[0]), &[&t.scene]);
            pass(8, Some(&t.effects[1]), &[&t.effects[0]]);
            gl.active_texture(TEXTURE4);
            gl.bind_texture(TEXTURE_2D, Some(t.effects[1].color));
            let mut src = &t.scene;
            for (i, dst) in t.down.iter().enumerate() {
                pass(if i == 0 { 0 } else { 9 }, Some(dst), &[src]);
                src = dst;
            }
            for (dst, detail) in t.up.iter().zip(&t.down).rev() {
                pass(2, Some(dst), &[src, detail]);
                src = dst;
            }
            let bloom = src;
            src = &t.scene;
            for (i, dst) in t.meter.iter().enumerate() {
                pass(if i == 0 { 3 } else { 1 }, Some(dst), &[src]);
                src = dst;
            }
            pass(4, Some(&t.history[1]), &[src, &t.history[0]]);
            t.history.swap(0, 1);
            pass(5, Some(&t.display), &[&t.scene, bloom, &t.history[0]]);
            pass(6, None, &[&t.display]);
            for unit in (0..5).rev() {
                gl.active_texture(TEXTURE0 + unit);
                gl.bind_texture(TEXTURE_2D, None);
            }
            gl.enable(DEPTH_TEST);
        }
    }

    pub fn destroy(&self, gl: &Context) {
        self.targets.destroy(gl);
        unsafe {
            gl.delete_program(self.program);
        }
    }
}

#[test]
fn exposure_is_frame_rate_independent() {
    assert_eq!(adaptation(0.0), 0.0);
    let a = adaptation(0.5);
    assert!(a > 0.0 && a < 1.0);
    assert!((a + (1.0 - a) * a - adaptation(1.0)).abs() < 1e-6);
}
