use glam::{Mat4, Vec3};
use glow::{HasContext, *};
use std::cell::Cell;

const SIDE: i32 = 512;

pub struct Probe {
    pub texture: Texture,
    pub city: Program,
    depth: Texture,
    frame: Framebuffer,
    face: Cell<u32>,
}

impl Probe {
    pub fn new(gl: &Context) -> Result<Self, String> {
        // Cheap diffuse city pass; never sample the cube while writing it.
        let city = super::build_program(
            gl,
            include_str!("../shaders/scene.vert"),
            r#"#version 300 es
precision highp float;
in vec3 albedo, faceNormal, world;
flat in float kind;
uniform vec3 sun;
out vec4 pixel;
void main() {
    float light = max(dot(normalize(faceNormal),sun),0.0);
    vec3 tint = vec3(.28,.35,.49)+light*vec3(2.4,1.4,.72);
    vec3 c = albedo*(kind == 8.0 ? vec3(5.0) : tint);
    if (kind == 3.0 && abs(faceNormal.y)<.15) {
        vec2 uv = vec2(dot(world.xz,vec2(faceNormal.z,-faceNormal.x)),world.y)/vec2(2.2,3.2);
        vec2 d = abs(fract(uv)-.5);
        float pane = 1.0-smoothstep(.24,.38,max(d.x,d.y));
        c = mix(c,vec3(.046,.073,.118),pane);
    }
    if (kind == 1.0) c *= .55;
    pixel = vec4(c,1.0);
}"#,
        )?;
        unsafe {
            let texture = gl
                .create_texture()
                .inspect_err(|_| gl.delete_program(city))?;
            let depth = gl.create_texture().inspect_err(|_| {
                gl.delete_texture(texture);
                gl.delete_program(city);
            })?;
            let frame = gl.create_framebuffer().inspect_err(|_| {
                gl.delete_texture(depth);
                gl.delete_texture(texture);
                gl.delete_program(city);
            })?;
            let probe = Self {
                texture,
                depth,
                frame,
                city,
                face: Cell::new(0),
            };
            gl.bind_texture(TEXTURE_CUBE_MAP, Some(texture));
            gl.tex_storage_2d(TEXTURE_CUBE_MAP, 1, RGBA8, SIDE, SIDE);
            for p in [TEXTURE_MIN_FILTER, TEXTURE_MAG_FILTER] {
                gl.tex_parameter_i32(TEXTURE_CUBE_MAP, p, LINEAR as i32);
            }
            for p in [TEXTURE_WRAP_S, TEXTURE_WRAP_T, TEXTURE_WRAP_R] {
                gl.tex_parameter_i32(TEXTURE_CUBE_MAP, p, CLAMP_TO_EDGE as i32);
            }
            gl.bind_texture(TEXTURE_CUBE_MAP, None);
            gl.bind_texture(TEXTURE_2D, Some(depth));
            gl.tex_storage_2d(TEXTURE_2D, 1, DEPTH_COMPONENT24, SIDE, SIDE);
            gl.bind_texture(TEXTURE_2D, None);
            gl.bind_framebuffer(FRAMEBUFFER, Some(frame));
            gl.framebuffer_texture_2d(FRAMEBUFFER, DEPTH_ATTACHMENT, TEXTURE_2D, Some(depth), 0);
            probe.attach(gl, 0);
            let status = gl.check_framebuffer_status(FRAMEBUFFER);
            gl.bind_framebuffer(FRAMEBUFFER, None);
            if status != FRAMEBUFFER_COMPLETE {
                probe.destroy(gl);
                return Err(format!("Probe framebuffer incomplete: {status:#x}"));
            }
            Ok(probe)
        }
    }

    fn attach(&self, gl: &Context, face: u32) {
        unsafe {
            gl.framebuffer_texture_2d(
                FRAMEBUFFER,
                COLOR_ATTACHMENT0,
                TEXTURE_CUBE_MAP_POSITIVE_X + face,
                Some(self.texture),
                0,
            );
        }
    }

    pub fn begin(&self, gl: &Context, eye: Vec3) -> Mat4 {
        let i = self.face.get();
        self.face.set((i + 1) % 6);
        unsafe {
            gl.bind_framebuffer(FRAMEBUFFER, Some(self.frame));
            self.attach(gl, i);
            gl.viewport(0, 0, SIDE, SIDE);
            gl.clear(DEPTH_BUFFER_BIT);
        }
        let direction = [Vec3::X, -Vec3::X, Vec3::Y, -Vec3::Y, Vec3::Z, -Vec3::Z][i as usize];
        let up = match i {
            2 => Vec3::Z,
            3 => -Vec3::Z,
            _ => -Vec3::Y,
        };
        Mat4::perspective_rh_gl(std::f32::consts::FRAC_PI_2, 1., 0.2, 500.)
            * Mat4::look_at_rh(eye, eye + direction, up)
    }

    pub fn destroy(&self, gl: &Context) {
        unsafe {
            gl.delete_program(self.city);
            gl.delete_framebuffer(self.frame);
            gl.delete_texture(self.texture);
            gl.delete_texture(self.depth);
        }
    }
}
