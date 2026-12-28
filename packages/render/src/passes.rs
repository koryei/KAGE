use super::SIZE;
use glow::{HasContext, *};

pub(super) struct Shadow {
    pub frame: Framebuffer,
    pub texture: Texture,
}

impl Shadow {
    pub fn new(gl: &Context) -> Result<Self, String> {
        unsafe {
            let texture = gl.create_texture()?;
            let frame = gl
                .create_framebuffer()
                .inspect_err(|_| gl.delete_texture(texture))?;
            gl.bind_texture(TEXTURE_2D, Some(texture));
            gl.tex_storage_2d(TEXTURE_2D, 1, DEPTH_COMPONENT24, SIZE, SIZE);
            for param in [TEXTURE_MIN_FILTER, TEXTURE_MAG_FILTER] {
                gl.tex_parameter_i32(TEXTURE_2D, param, LINEAR as i32);
            }
            gl.tex_parameter_i32(
                TEXTURE_2D,
                TEXTURE_COMPARE_MODE,
                COMPARE_REF_TO_TEXTURE as i32,
            );
            gl.tex_parameter_i32(TEXTURE_2D, TEXTURE_COMPARE_FUNC, LEQUAL as i32);
            for param in [TEXTURE_WRAP_S, TEXTURE_WRAP_T] {
                gl.tex_parameter_i32(TEXTURE_2D, param, CLAMP_TO_EDGE as i32);
            }
            gl.bind_texture(TEXTURE_2D, None);
            gl.bind_framebuffer(FRAMEBUFFER, Some(frame));
            gl.framebuffer_texture_2d(FRAMEBUFFER, DEPTH_ATTACHMENT, TEXTURE_2D, Some(texture), 0);
            gl.draw_buffers(&[NONE]);
            gl.read_buffer(NONE);
            let status = gl.check_framebuffer_status(FRAMEBUFFER);
            gl.bind_framebuffer(FRAMEBUFFER, None);
            if status != FRAMEBUFFER_COMPLETE {
                gl.delete_framebuffer(frame);
                gl.delete_texture(texture);
                return Err(format!("Shadow framebuffer incomplete: {status:#x}"));
            }
            Ok(Self { frame, texture })
        }
    }

    pub fn begin(&self, gl: &Context) {
        unsafe {
            gl.active_texture(TEXTURE0);
            gl.bind_texture(TEXTURE_2D, None);
            gl.bind_framebuffer(FRAMEBUFFER, Some(self.frame));
            gl.viewport(0, 0, SIZE, SIZE);
            gl.clear(DEPTH_BUFFER_BIT);
        }
    }
}

pub(super) fn build_program(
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
