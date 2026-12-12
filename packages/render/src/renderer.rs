#[path = "post.rs"]
mod post;
#[path = "probe.rs"]
mod probe;
use super::{passes::Shadow, Mat4, Vec3};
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

struct Mesh {
    array: glow::VertexArray,
    buffer: glow::Buffer,
    count: i32,
    painted: bool,
}

pub struct Renderer {
    gl: glow::Context,
    program: glow::Program,
    sky: glow::Program,
    depth: glow::Program,
    shadow: Shadow,
    middle: Shadow,
    far: Shadow,
    probe: probe::Probe,
    post: RefCell<post::Post>,
    meshes: Vec<Mesh>,
}

fn build_program(
    gl: &glow::Context,
    vertex: &str,
    fragment: &str,
) -> Result<glow::Program, String> {
    unsafe {
        let program = gl.create_program()?;
        for (kind, source) in [
            (glow::VERTEX_SHADER, vertex),
            (glow::FRAGMENT_SHADER, fragment),
        ] {
            let shader = gl
                .create_shader(kind)
                .inspect_err(|_| gl.delete_program(program))?;
            gl.shader_source(shader, source);
            gl.compile_shader(shader);
            if !gl.get_shader_compile_status(shader) {
                let error = gl.get_shader_info_log(shader);
                gl.delete_shader(shader);
                gl.delete_program(program);
                return Err(error);
            }
            gl.attach_shader(program, shader);
            // Attached shaders stay alive until the program releases them.
            gl.delete_shader(shader);
        }
        gl.link_program(program);
        if !gl.get_program_link_status(program) {
            let error = gl.get_program_info_log(program);
            gl.delete_program(program);
            return Err(error);
        }
        Ok(program)
    }
}

impl Renderer {
    pub fn new(gl: glow::Context) -> Result<Renderer, String> {
        let common = include_str!("../shaders/common.glsl");
        let program = build_program(
            &gl,
            include_str!("../shaders/scene.vert"),
            &format!("{}\n{}", common, include_str!("../shaders/scene.frag")),
        )?;
        let sky = build_program(
            &gl,
            include_str!("../shaders/sky.vert"),
            &format!("{}\n{}", common, include_str!("../shaders/sky.frag")),
        )?;
        let depth = build_program(
            &gl,
            include_str!("../shaders/shadow.vert"),
            "#version 300 es\nprecision highp float; void main() {}",
        )?;
        let shadow = Shadow::new(&gl)?;
        let far = Shadow::new(&gl).inspect_err(|_| unsafe {
            gl.delete_framebuffer(shadow.frame);
            gl.delete_texture(shadow.texture);
            for p in [program, sky, depth] {
                gl.delete_program(p);
            }
        })?;
        let release = || unsafe {
            for map in [&shadow, &far] {
                gl.delete_framebuffer(map.frame);
                gl.delete_texture(map.texture);
            }
            for p in [program, sky, depth] {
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
        unsafe {
            gl.enable(glow::DEPTH_TEST);
            gl.enable(glow::CULL_FACE);
            gl.cull_face(glow::BACK);
            gl.front_face(glow::CCW);
        }
        Ok(Self {
            gl,
            program,
            sky,
            depth,
            shadow,
            middle,
            far,
            probe,
            post,
            meshes: Vec::new(),
        })
    }

    pub fn upload(&mut self, mesh: &kage_core::mesh::Mesh) -> Result<MeshId, String> {
        let count = i32::try_from(mesh.vertices.len()).map_err(|_| "Too many vertices")?;
        let mut data = Vec::with_capacity(mesh.vertices.len() * 10);
        for v in &mesh.vertices {
            data.extend(v.position);
            data.extend(v.normal);
            data.extend(v.color);
            data.push(v.material);
        }
        let gl = &self.gl;
        let id = MeshId(self.meshes.len());
        unsafe {
            let array = gl.create_vertex_array()?;
            let buffer = gl
                .create_buffer()
                .inspect_err(|_| gl.delete_vertex_array(array))?;
            gl.bind_vertex_array(Some(array));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(buffer));
            // The initialized floats stay alive until GL copies their bytes.
            let bytes = std::slice::from_raw_parts(
                data.as_ptr().cast::<u8>(),
                std::mem::size_of_val(data.as_slice()),
            );
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, bytes, glow::STATIC_DRAW);
            for index in 0..4 {
                gl.enable_vertex_attrib_array(index);
                gl.vertex_attrib_pointer_f32(
                    index,
                    if index == 3 { 1 } else { 3 },
                    glow::FLOAT,
                    false,
                    40,
                    index as i32 * 12,
                );
            }
            gl.bind_vertex_array(None);
            gl.bind_buffer(glow::ARRAY_BUFFER, None);
            self.meshes.push(Mesh {
                array,
                buffer,
                count,
                painted: mesh.vertices.iter().any(|v| v.material == 5.0),
            });
        }
        Ok(id)
    }

    fn geometry(&self, program: glow::Program, items: &[(MeshId, Mat4)], exclude: Option<Vec3>) {
        let gl = &self.gl;
        unsafe {
            let model = gl.get_uniform_location(program, "model");
            for (id, transform) in items {
                // During capture skip items with origins within 5 m of focus,
                // including the chassis and separately transformed wheels.
                if let Some(center) = exclude {
                    if transform.w_axis.truncate().distance_squared(center) < 25.0 {
                        continue;
                    }
                }
                let mesh = &self.meshes[id.0];
                gl.uniform_matrix_4_f32_slice(model.as_ref(), false, &transform.to_cols_array());
                gl.bind_vertex_array(Some(mesh.array));
                gl.draw_arrays(glow::TRIANGLES, 0, mesh.count);
            }
            gl.bind_vertex_array(None);
        }
    }

    /// Replaces a mesh's triangles, for dents and growing skid marks.
    pub fn update(&mut self, id: MeshId, mesh: &kage_core::mesh::Mesh) -> Result<(), String> {
        self.upload(mesh)?;
        let Some(fresh) = self.meshes.pop() else {
            return Err("the new mesh was not stored".into());
        };
        let old = std::mem::replace(&mut self.meshes[id.0], fresh);
        unsafe {
            self.gl.delete_vertex_array(old.array);
            self.gl.delete_buffer(old.buffer);
        }
        Ok(())
    }

    /// `time` is seconds since the page opened, for water and other motion.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &self,
        items: &[(MeshId, Mat4)],
        _particles: &[Particle],
        view_proj: Mat4,
        eye: Vec3,
        focus: Vec3,
        _time: f32,
        width: i32,
        height: i32,
    ) {
        let gl = &self.gl;
        if width <= 0 || height <= 0 {
            return;
        }
        let mut post = self.post.borrow_mut();
        let light = super::light_matrix(focus);
        unsafe {
            let matrix = |p, name: &str, m: Mat4| {
                gl.uniform_matrix_4_f32_slice(
                    gl.get_uniform_location(p, name).as_ref(),
                    false,
                    &m.to_cols_array(),
                );
            };
            let atmosphere = |p, eye: Vec3| {
                gl.use_program(Some(p));
                let u = |name| gl.get_uniform_location(p, name);
                gl.uniform_3_f32(u("eye").as_ref(), eye.x, eye.y, eye.z);
                let s = super::SUN.normalize();
                gl.uniform_3_f32(u("sun").as_ref(), s.x, s.y, s.z);
            };
            let mid = super::cascade(focus, 60.0);
            let far = super::cascade(focus, 300.0);
            gl.use_program(Some(self.depth));
            for (map, vp) in [(&self.shadow, light), (&self.middle, mid), (&self.far, far)] {
                map.begin(gl);
                matrix(self.depth, "lightVP", vp);
                self.geometry(self.depth, items, None);
            }
            let sky = |vp: Mat4, origin| {
                gl.disable(glow::DEPTH_TEST);
                gl.depth_mask(false);
                atmosphere(self.sky, origin);
                matrix(self.sky, "inverseVP", vp.inverse());
                gl.draw_arrays(glow::TRIANGLES, 0, 3);
                gl.depth_mask(true);
                gl.enable(glow::DEPTH_TEST);
            };
            let origin = focus + Vec3::Y * 1.3;
            let capture = self.probe.begin(gl, origin);
            sky(capture, origin);
            atmosphere(self.probe.city, origin);
            matrix(self.probe.city, "viewProj", capture);
            self.geometry(self.probe.city, items, Some(focus));

            post.begin(gl, (width, height));
            gl.clear(glow::DEPTH_BUFFER_BIT);
            sky(view_proj, eye);
            atmosphere(self.program, eye);
            matrix(self.program, "farVP", far);
            matrix(self.program, "midVP", mid);
            let u = |name| gl.get_uniform_location(self.program, name);
            gl.uniform_3_f32(u("focus").as_ref(), focus.x, focus.y, focus.z);
            // Project the chassis footprint onto horizontal receivers, independent of camera yaw.
            let mut centers = [0.0; 24];
            let mut axes = [0.0; 16];
            let mut count = 0;
            for (i, (_, m)) in items.iter()
                .filter(|(id, _)| self.meshes[id.0].painted)
                .take(8)
                .enumerate()
            {
                centers[i*3..i*3+3].copy_from_slice(&m.w_axis.truncate().to_array());
                axes[i*2..i*2+2].copy_from_slice(&[m.x_axis.x, m.x_axis.z]);
                count += 1;
            }
            gl.uniform_1_i32(u("carCount").as_ref(), count);
            gl.uniform_3_f32_slice(u("centers[0]").as_ref(), &centers);
            gl.uniform_2_f32_slice(u("axes[0]").as_ref(), &axes);
            gl.active_texture(glow::TEXTURE3);
            gl.bind_texture(glow::TEXTURE_2D, Some(self.middle.texture));
            gl.uniform_1_i32(u("midMap").as_ref(), 3);
            gl.active_texture(glow::TEXTURE2);
            gl.bind_texture(glow::TEXTURE_CUBE_MAP, Some(self.probe.texture));
            gl.uniform_1_i32(u("environment").as_ref(), 2);
            gl.active_texture(glow::TEXTURE1);
            gl.bind_texture(glow::TEXTURE_2D, Some(self.far.texture));
            gl.uniform_1_i32(u("farMap").as_ref(), 1);
            gl.active_texture(glow::TEXTURE0);
            matrix(self.program, "viewProj", view_proj);
            matrix(self.program, "lightVP", light);
            gl.bind_texture(glow::TEXTURE_2D, Some(self.shadow.texture));
            gl.uniform_1_i32(
                gl.get_uniform_location(self.program, "shadowMap").as_ref(),
                0,
            );
            self.geometry(self.program, items, None);
            gl.active_texture(glow::TEXTURE2);
            gl.bind_texture(glow::TEXTURE_CUBE_MAP, None);
            gl.active_texture(glow::TEXTURE1);
            gl.bind_texture(glow::TEXTURE_2D, None);
            gl.active_texture(glow::TEXTURE0);
            gl.bind_texture(glow::TEXTURE_2D, None);
            post.finish(gl, (width, height), view_proj);
            gl.use_program(None);
        }
    }
}

impl Drop for Renderer {
    fn drop(&mut self) {
        unsafe {
            self.post.get_mut().destroy(&self.gl);
            for mesh in &self.meshes {
                self.gl.delete_vertex_array(mesh.array);
                self.gl.delete_buffer(mesh.buffer);
            }
            self.gl.delete_program(self.program);
            self.gl.delete_program(self.sky);
            self.gl.delete_program(self.depth);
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
