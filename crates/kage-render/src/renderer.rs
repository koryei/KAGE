use super::{passes::Shadow, Mat4, Vec3};
use glow::HasContext;

#[derive(Clone, Copy)]
pub struct MeshId(usize);

struct Mesh {
    array: glow::VertexArray,
    buffer: glow::Buffer,
    count: i32,
}

pub struct Renderer {
    gl: glow::Context,
    program: glow::Program,
    sky: glow::Program,
    depth: glow::Program,
    shadow: Shadow,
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
        let common = include_str!("common.glsl");
        let program = build_program(
            &gl,
            include_str!("box.vert"),
            &format!("{}\n{}", common, include_str!("box.frag")),
        )?;
        let sky = build_program(
            &gl,
            include_str!("sky.vert"),
            &format!("{}\n{}", common, include_str!("sky.frag")),
        )?;
        let depth = build_program(
            &gl,
            include_str!("depth.vert"),
            "#version 300 es\nprecision highp float; void main() {}",
        )?;
        let shadow = Shadow::new(&gl)?;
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
            });
        }
        Ok(id)
    }

    fn geometry(&self, program: glow::Program, items: &[(MeshId, Mat4)]) {
        let gl = &self.gl;
        unsafe {
            let model = gl.get_uniform_location(program, "model");
            for (id, transform) in items {
                let mesh = &self.meshes[id.0];
                gl.uniform_matrix_4_f32_slice(model.as_ref(), false, &transform.to_cols_array());
                gl.bind_vertex_array(Some(mesh.array));
                gl.draw_arrays(glow::TRIANGLES, 0, mesh.count);
            }
            gl.bind_vertex_array(None);
        }
    }

    pub fn draw(
        &self,
        items: &[(MeshId, Mat4)],
        view_proj: Mat4,
        eye: Vec3,
        focus: Vec3,
        width: i32,
        height: i32,
    ) {
        let gl = &self.gl;
        let light = super::light_matrix(focus);
        unsafe {
            let matrix = |p, name: &str, m: Mat4| {
                gl.uniform_matrix_4_f32_slice(
                    gl.get_uniform_location(p, name).as_ref(),
                    false,
                    &m.to_cols_array(),
                );
            };
            let atmosphere = |p| {
                gl.use_program(Some(p));
                let u = |name| gl.get_uniform_location(p, name);
                gl.uniform_3_f32(u("eye").as_ref(), eye.x, eye.y, eye.z);
                let s = super::SUN.normalize();
                gl.uniform_3_f32(u("sun").as_ref(), s.x, s.y, s.z);
                gl.uniform_2_f32(u("resolution").as_ref(), width as f32, height as f32);
            };
            self.shadow.begin(gl);
            gl.use_program(Some(self.depth));
            matrix(self.depth, "lightVP", light);
            self.geometry(self.depth, items);
            gl.bind_framebuffer(glow::FRAMEBUFFER, None);
            gl.viewport(0, 0, width, height);
            gl.clear(glow::DEPTH_BUFFER_BIT);
            gl.disable(glow::DEPTH_TEST);
            gl.depth_mask(false);
            atmosphere(self.sky);
            matrix(self.sky, "inverseVP", view_proj.inverse());
            gl.draw_arrays(glow::TRIANGLES, 0, 3);
            gl.depth_mask(true);
            gl.enable(glow::DEPTH_TEST);
            atmosphere(self.program);
            matrix(self.program, "viewProj", view_proj);
            matrix(self.program, "lightVP", light);
            gl.bind_texture(glow::TEXTURE_2D, Some(self.shadow.texture));
            gl.uniform_1_i32(
                gl.get_uniform_location(self.program, "shadowMap").as_ref(),
                0,
            );
            self.geometry(self.program, items);
            gl.bind_texture(glow::TEXTURE_2D, None);
            gl.use_program(None);
        }
    }
}

impl Drop for Renderer {
    fn drop(&mut self) {
        unsafe {
            for mesh in &self.meshes {
                self.gl.delete_vertex_array(mesh.array);
                self.gl.delete_buffer(mesh.buffer);
            }
            self.gl.delete_program(self.program);
            self.gl.delete_program(self.sky);
            self.gl.delete_program(self.depth);
            self.gl.delete_framebuffer(self.shadow.frame);
            self.gl.delete_texture(self.shadow.texture);
        }
    }
}
