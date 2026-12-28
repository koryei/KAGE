#[path = "post.rs"]
mod post;
#[path = "probe.rs"]
mod probe;
#[path = "shaders.rs"]
mod shaders;
use super::{
    passes::{build_program, Shadow},
    Mat4, Vec3,
};
use glow::HasContext;
use std::cell::RefCell;

#[derive(Clone, Copy)]
pub struct MeshId(usize);

/// A soft round puff that always faces the camera: tyre smoke, dust, sparks.
#[derive(Clone, Copy)]
pub struct Particle {
    pub position: Vec3,
    /// Diameter in metres.
    pub size: f32,
    /// Linear RGB and opacity.
    pub color: [f32; 4],
}

#[path = "streams.rs"]
mod streams;

struct Mesh {
    capacity: usize,
    array: glow::VertexArray,
    buffer: glow::Buffer,
    count: i32,
    painted: bool,
}

pub struct Renderer {
    gl: glow::Context,
    sun: Vec3,
    program: shaders::Scene,
    sky: shaders::Sky,
    depth: shaders::Depth,
    /// Lays down depth first, so each pixel is lit only once.
    prepass: shaders::Prepass,
    shadow: Shadow,
    middle: Shadow,
    far: Shadow,
    probe: probe::Probe,
    post: RefCell<post::Post>,
    meshes: Vec<Mesh>,
    scratch: Vec<f32>,
    puffs: RefCell<streams::Puffs>,
}

impl Renderer {
    pub fn new(gl: glow::Context) -> Result<Renderer, String> {
        let program = shaders::Scene::new(&gl)?;
        let sky = shaders::Sky::new(&gl)?;
        let depth = shaders::Depth::new(&gl)?;
        let prepass = shaders::Prepass::new(&gl)?;
        let shadow = Shadow::new(&gl)?;
        let far = Shadow::new(&gl).inspect_err(|_| unsafe {
            gl.delete_framebuffer(shadow.frame);
            gl.delete_texture(shadow.texture);
            for p in [program.id, sky.id, depth.id, prepass.id] {
                gl.delete_program(p);
            }
        })?;
        let release = || unsafe {
            for map in [&shadow, &far] {
                gl.delete_framebuffer(map.frame);
                gl.delete_texture(map.texture);
            }
            for p in [program.id, sky.id, depth.id, prepass.id] {
                gl.delete_program(p);
            }
        };
        let middle = Shadow::new(&gl).inspect_err(|_| release())?;
        let cleanup = || unsafe {
            release();
            gl.delete_framebuffer(middle.frame);
            gl.delete_texture(middle.texture);
        };
        let probe = probe::Probe::new(&gl).inspect_err(|_| cleanup())?;
        let post = RefCell::new(post::Post::new(&gl).inspect_err(|_| {
            probe.destroy(&gl);
            cleanup();
        })?);
        let puffs = RefCell::new(streams::Puffs::new(&gl).inspect_err(|_| {
            post.borrow().destroy(&gl);
            probe.destroy(&gl);
            cleanup();
        })?);
        unsafe {
            gl.enable(glow::DEPTH_TEST);
            gl.enable(glow::CULL_FACE);
            gl.cull_face(glow::BACK);
            gl.front_face(glow::CCW);
        }
        Ok(Self {
            gl,
            sun: super::sun_direction(super::DEFAULT_HOUR),
            program,
            sky,
            depth,
            prepass,
            shadow,
            middle,
            far,
            probe,
            post,
            meshes: Vec::new(),
            scratch: Vec::new(),
            puffs,
        })
    }

    /// Set local solar time in fractional hours. Daylight runs from 06:00 to
    /// 18:00; times outside that range clamp to sunrise or sunset.
    pub fn set_sun_hour(&mut self, hour: f32) {
        self.sun = super::sun_direction(hour);
    }

    fn geometry(
        &self,
        model: &glow::UniformLocation,
        items: &[(MeshId, Mat4)],
        exclude: Option<Vec3>,
    ) {
        let gl = &self.gl;
        unsafe {
            for (id, transform) in items {
                // During capture skip items with origins within 5 m of focus,
                // including the chassis and separately transformed wheels.
                if let Some(center) = exclude {
                    if transform.w_axis.truncate().distance_squared(center) < 25.0 {
                        continue;
                    }
                }
                let mesh = &self.meshes[id.0];
                gl.uniform_matrix_4_f32_slice(Some(model), false, &transform.to_cols_array());
                gl.bind_vertex_array(Some(mesh.array));
                gl.draw_arrays(glow::TRIANGLES, 0, mesh.count);
            }
            gl.bind_vertex_array(None);
        }
    }

    /// `time` is seconds since the page opened, for water and other motion.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &self,
        items: &[(MeshId, Mat4)],
        particles: &[Particle],
        view_proj: Mat4,
        eye: Vec3,
        focus: Vec3,
        time: f32,
        width: i32,
        height: i32,
    ) {
        let gl = &self.gl;
        if width <= 0 || height <= 0 {
            return;
        }
        let mut post = self.post.borrow_mut();
        let [light, mid, far] = [12., 60., 300.].map(|r| super::cascade(focus, r, self.sun));
        unsafe {
            let matrix = |location: &glow::UniformLocation, m: Mat4| {
                gl.uniform_matrix_4_f32_slice(Some(location), false, &m.to_cols_array());
            };
            let atmosphere = |p, u: &shaders::Lighting, eye: Vec3, encoded: bool| {
                gl.use_program(Some(p));
                gl.uniform_3_f32(Some(&u.eye), eye.x, eye.y, eye.z);
                let s = self.sun;
                gl.uniform_3_f32(Some(&u.sun), s.x, s.y, s.z);
                gl.uniform_1_i32(Some(&u.encoded), encoded as i32);
            };
            gl.use_program(Some(self.depth.id));
            for (map, vp) in [(&self.shadow, light), (&self.middle, mid), (&self.far, far)] {
                map.begin(gl);
                matrix(&self.depth.light, vp);
                self.geometry(&self.depth.model, items, None);
            }
            let sky = |vp: Mat4, origin, encoded| {
                gl.disable(glow::DEPTH_TEST);
                gl.depth_mask(false);
                atmosphere(self.sky.id, &self.sky.lighting, origin, encoded);
                matrix(&self.sky.inverse, vp.inverse());
                gl.draw_arrays(glow::TRIANGLES, 0, 3);
                gl.depth_mask(true);
                gl.enable(glow::DEPTH_TEST);
            };
            let origin = focus + Vec3::Y * 1.3;
            let capture = self.probe.begin(gl, origin);
            sky(capture, origin, self.probe.encoded);
            let city = &self.probe.city;
            atmosphere(city.id, &city.lighting, origin, self.probe.encoded);
            matrix(&city.view, capture);
            self.geometry(&city.model, items, Some(focus));
            self.probe.finish(gl);

            post.begin(gl, (width, height));
            gl.clear(glow::DEPTH_BUFFER_BIT);
            sky(view_proj, eye, false);
            // Buildings hide each other many times over downtown, and the lit
            // shader is expensive: find the nearest surface before colouring.
            gl.use_program(Some(self.prepass.id));
            matrix(&self.prepass.view, view_proj);
            gl.color_mask(false, false, false, false);
            self.geometry(&self.prepass.model, items, None);
            gl.color_mask(true, true, true, true);
            gl.depth_func(glow::LEQUAL);
            gl.depth_mask(false);
            let u = &self.program;
            atmosphere(u.id, &u.lighting, eye, self.probe.encoded);
            matrix(&u.far, far);
            matrix(&u.mid, mid);
            gl.uniform_1_f32(Some(&u.time), time);
            gl.uniform_3_f32(Some(&u.focus), focus.x, focus.y, focus.z);
            // Project the chassis footprint onto horizontal receivers, independent of camera yaw.
            let mut centers = [0.0; 24];
            let mut axes = [0.0; 16];
            let mut count = 0;
            for (i, (_, m)) in items
                .iter()
                .filter(|(id, _)| self.meshes[id.0].painted)
                .take(8)
                .enumerate()
            {
                centers[i * 3..i * 3 + 3].copy_from_slice(&m.w_axis.truncate().to_array());
                axes[i * 2..i * 2 + 2].copy_from_slice(&[m.x_axis.x, m.x_axis.z]);
                count += 1;
            }
            gl.uniform_1_i32(Some(&u.count), count);
            gl.uniform_3_f32_slice(Some(&u.centers), &centers);
            gl.uniform_2_f32_slice(Some(&u.axes), &axes);
            gl.active_texture(glow::TEXTURE3);
            gl.bind_texture(glow::TEXTURE_2D, Some(self.middle.texture));
            gl.uniform_1_i32(Some(&u.mid_map), 3);
            gl.active_texture(glow::TEXTURE2);
            gl.bind_texture(glow::TEXTURE_CUBE_MAP, Some(self.probe.texture));
            gl.uniform_1_i32(Some(&u.environment), 2);
            gl.active_texture(glow::TEXTURE1);
            gl.bind_texture(glow::TEXTURE_2D, Some(self.far.texture));
            gl.uniform_1_i32(Some(&u.far_map), 1);
            gl.active_texture(glow::TEXTURE0);
            matrix(&u.view, view_proj);
            matrix(&u.light, light);
            gl.bind_texture(glow::TEXTURE_2D, Some(self.shadow.texture));
            gl.uniform_1_i32(Some(&u.near_map), 0);
            self.geometry(&u.model, items, None);
            gl.depth_func(glow::LESS);
            gl.depth_mask(true);
            gl.active_texture(glow::TEXTURE2);
            gl.bind_texture(glow::TEXTURE_CUBE_MAP, None);
            gl.active_texture(glow::TEXTURE1);
            gl.bind_texture(glow::TEXTURE_2D, None);
            gl.active_texture(glow::TEXTURE0);
            gl.bind_texture(glow::TEXTURE_2D, None);
            self.puffs
                .borrow_mut()
                .draw(gl, particles, view_proj, self.sun);
            post.finish(gl, (width, height), view_proj, self.sun);
            gl.use_program(None);
        }
    }
}

impl Drop for Renderer {
    fn drop(&mut self) {
        unsafe {
            self.puffs.get_mut().destroy(&self.gl);
            self.post.get_mut().destroy(&self.gl);
            for mesh in &self.meshes {
                self.gl.delete_vertex_array(mesh.array);
                self.gl.delete_buffer(mesh.buffer);
            }
            self.gl.delete_program(self.program.id);
            self.gl.delete_program(self.sky.id);
            self.gl.delete_program(self.depth.id);
            self.gl.delete_program(self.prepass.id);
            self.probe.destroy(&self.gl);
            self.gl.delete_framebuffer(self.middle.frame);
            self.gl.delete_texture(self.middle.texture);
            self.gl.delete_framebuffer(self.far.frame);
            self.gl.delete_texture(self.far.texture);
            self.gl.delete_framebuffer(self.shadow.frame);
            self.gl.delete_texture(self.shadow.texture);
        }
    }
}
