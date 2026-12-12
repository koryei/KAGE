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
                gl.tex_parameter_i32(TEXTURE_2D, param, NEAREST as i32);
            }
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
