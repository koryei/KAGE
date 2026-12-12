use super::{build_program, Mesh, MeshId, Particle, Renderer};
use glam::Mat4;
use glow::{HasContext, *};

fn bytes(values: &[f32]) -> &[u8] {
    // Initialized floats have no padding and GL copies them before return.
    unsafe { std::slice::from_raw_parts(values.as_ptr().cast(), std::mem::size_of_val(values)) }
}

fn pack<'a>(mesh: &kage_core::mesh::Mesh, data: &'a mut Vec<f32>) -> &'a [u8] {
    data.clear();
    data.reserve(mesh.vertices.len() * 10);
    for v in &mesh.vertices {
        data.extend(v.position);
        data.extend(v.normal);
        data.extend(v.color);
        data.push(v.material);
    }
    bytes(data)
}

// Keep the same buffer and VAO as trails grow and reset.
fn stream(gl: &Context, buffer: Buffer, capacity: &mut usize, data: &[u8]) {
    if data.is_empty() {
        return;
    }
    unsafe {
        gl.bind_buffer(ARRAY_BUFFER, Some(buffer));
        if data.len() > *capacity {
            *capacity = data.len().next_power_of_two();
            gl.buffer_data_size(ARRAY_BUFFER, *capacity as i32, DYNAMIC_DRAW);
        }
        gl.buffer_sub_data_u8_slice(ARRAY_BUFFER, 0, data);
        gl.bind_buffer(ARRAY_BUFFER, None);
    }
}

impl Renderer {
    pub fn upload(&mut self, mesh: &kage_core::mesh::Mesh) -> Result<MeshId, String> {
        let count = i32::try_from(mesh.vertices.len()).map_err(|_| "Too many vertices")?;
        let data = pack(mesh, &mut self.scratch);
        let gl = &self.gl;
        let id = MeshId(self.meshes.len());
        unsafe {
            let array = gl.create_vertex_array()?;
            let buffer = gl
                .create_buffer()
                .inspect_err(|_| gl.delete_vertex_array(array))?;
            gl.bind_vertex_array(Some(array));
            gl.bind_buffer(glow::ARRAY_BUFFER, Some(buffer));
            gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, data, glow::STATIC_DRAW);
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
                capacity: data.len(),
                painted: mesh.vertices.iter().any(|v| v.material == 5.0),
            });
        }
        Ok(id)
    }

    pub fn update(&mut self, id: MeshId, mesh: &kage_core::mesh::Mesh) -> Result<(), String> {
        let dst = &mut self.meshes[id.0];
        dst.count = i32::try_from(mesh.vertices.len()).map_err(|_| "Too many vertices")?;
        dst.painted = mesh.vertices.iter().any(|v| v.material == 5.0);
        let data = pack(mesh, &mut self.scratch);
        stream(&self.gl, dst.buffer, &mut dst.capacity, data);
        Ok(())
    }
}

pub(super) struct Puffs {
    program: Program,
    array: VertexArray,
    buffer: Buffer,
    capacity: usize,
    data: Vec<f32>,
    sorted: Vec<Particle>,
}

impl Puffs {
    pub fn new(gl: &Context) -> Result<Self, String> {
        let program = build_program(
            gl,
            include_str!("../shaders/puff.vert"),
            include_str!("../shaders/puff.frag"),
        )?;
        unsafe {
            let array = gl
                .create_vertex_array()
                .inspect_err(|_| gl.delete_program(program))?;
            let buffer = gl.create_buffer().inspect_err(|_| {
                gl.delete_vertex_array(array);
                gl.delete_program(program);
            })?;
            gl.bind_vertex_array(Some(array));
            gl.bind_buffer(ARRAY_BUFFER, Some(buffer));
            for (index, offset) in [(0, 0), (1, 16)] {
                gl.enable_vertex_attrib_array(index);
                gl.vertex_attrib_pointer_f32(index, 4, FLOAT, false, 32, offset);
            }
            gl.bind_vertex_array(None);
            gl.bind_buffer(ARRAY_BUFFER, None);
            Ok(Self {
                program,
                array,
                buffer,
                capacity: 0,
                data: Vec::new(),
                sorted: Vec::new(),
            })
        }
    }

    pub fn draw(&mut self, gl: &Context, particles: &[Particle], vp: Mat4) {
        if particles.is_empty() {
            return;
        }
        self.sorted.clear();
        self.sorted.extend_from_slice(particles);
        let depth = |p: &Particle| vp.row(2).dot(p.position.extend(1.0));
        self.sorted
            .sort_unstable_by(|a, b| depth(b).total_cmp(&depth(a)));
        self.data.clear();
        for p in &self.sorted {
            for _ in 0..6 {
                self.data.extend(p.position.to_array());
                self.data.push(p.size);
                self.data.extend(p.color);
            }
        }
        stream(gl, self.buffer, &mut self.capacity, bytes(&self.data));
        unsafe {
            gl.use_program(Some(self.program));
            let u = |name| gl.get_uniform_location(self.program, name);
            gl.uniform_matrix_4_f32_slice(u("vp").as_ref(), false, &vp.to_cols_array());
            let s = crate::SUN.normalize();
            gl.uniform_3_f32(u("sun").as_ref(), s.x, s.y, s.z);
            gl.bind_vertex_array(Some(self.array));
            gl.depth_mask(false);
            gl.enable(BLEND);
            gl.blend_func(SRC_ALPHA, ONE_MINUS_SRC_ALPHA);
            gl.draw_arrays(TRIANGLES, 0, particles.len() as i32 * 6);
            gl.disable(BLEND);
            gl.depth_mask(true);
            gl.bind_vertex_array(None);
        }
    }

    pub fn destroy(&self, gl: &Context) {
        unsafe {
            gl.delete_vertex_array(self.array);
            gl.delete_buffer(self.buffer);
            gl.delete_program(self.program);
        }
    }
}
