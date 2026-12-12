use super::{box_vertices, BoxInstance, Mat4, Vec3};
use glow::HasContext;

const HORIZON: [f32; 3] = [1.0, 0.76, 0.53];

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
    meshes: Vec<Mesh>,
}

fn build_program(gl: &glow::Context) -> Result<glow::Program, String> {
    unsafe {
        let program = gl.create_program()?;
        for (kind, source) in [
            (glow::VERTEX_SHADER, include_str!("box.vert")),
            (glow::FRAGMENT_SHADER, include_str!("box.frag")),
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
        let program = build_program(&gl)?;
        unsafe {
            gl.enable(glow::DEPTH_TEST);
            gl.enable(glow::CULL_FACE);
            gl.cull_face(glow::BACK);
            gl.front_face(glow::CCW);
        }
        Ok(Self {
            gl,
            program,
            meshes: Vec::new(),
        })
    }

    pub fn upload(&mut self, boxes: &[BoxInstance]) -> Result<MeshId, String> {
        let data: Vec<f32> = boxes.iter().flat_map(box_vertices).collect();
        let count = i32::try_from(data.len() / 9).map_err(|_| "Too many vertices")?;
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
            for index in 0..3 {
                gl.enable_vertex_attrib_array(index);
                gl.vertex_attrib_pointer_f32(index, 3, glow::FLOAT, false, 36, index as i32 * 12);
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

    pub fn draw(
        &self,
        items: &[(MeshId, Mat4)],
        view_proj: Mat4,
        eye: Vec3,
        width: i32,
        height: i32,
    ) {
        let gl = &self.gl;
        let [r, g, b] = HORIZON;
        unsafe {
            gl.viewport(0, 0, width, height);
            gl.clear_color(r, g, b, 1.0);
            gl.clear(glow::COLOR_BUFFER_BIT | glow::DEPTH_BUFFER_BIT);
            gl.use_program(Some(self.program));
            let uniform = |name: &str| gl.get_uniform_location(self.program, name);
            gl.uniform_3_f32(uniform("horizon").as_ref(), r, g, b);
            gl.uniform_3_f32(uniform("eye").as_ref(), eye.x, eye.y, eye.z);
            gl.uniform_matrix_4_f32_slice(
                uniform("viewProj").as_ref(),
                false,
                &view_proj.to_cols_array(),
            );
            let model = uniform("model");
            for (id, transform) in items {
                let mesh = &self.meshes[id.0];
                gl.uniform_matrix_4_f32_slice(model.as_ref(), false, &transform.to_cols_array());
                gl.bind_vertex_array(Some(mesh.array));
                gl.draw_arrays(glow::TRIANGLES, 0, mesh.count);
            }
            gl.bind_vertex_array(None);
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
        }
    }
}
