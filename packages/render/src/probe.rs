use glam::{Mat4, Vec3};
use glow::{HasContext, *};
use std::cell::Cell;

const SIDE: i32 = 256;
const LEVELS: i32 = SIDE.ilog2() as i32 + 1;

pub struct Probe {
    pub texture: Texture,
    pub city: Program,
    pub encoded: bool,
    depth: Texture,
    frame: Framebuffer,
    face: Cell<u32>,
}

// Cheap diffuse city pass; never sample the cube while writing it.
const CITY: &str = concat!(
    include_str!("../shaders/common.glsl"),
    r#"
in vec3 albedo, faceNormal, world;
flat in float kind;
void main() {
    float light = max(dot(normalize(faceNormal),sun),0.0);
    vec3 tint = vec3(.41,.46,.53)+light*vec3(2.65,2.42,2.16);
    vec3 c = albedo*(kind == 8.0 ? vec3(5.0) : tint);
    if (kind == 3.0 && abs(faceNormal.y)<.15) {
        vec2 uv = vec2(dot(world.xz,vec2(faceNormal.z,-faceNormal.x)),world.y)/vec2(2.2,3.2);
        vec2 d = abs(fract(uv)-.5);
        float pane = 1.0-smoothstep(.24,.38,max(d.x,d.y));
        c = mix(c,vec3(.09,.13,.18),pane);
    }
    if (kind == 1.0) c *= .72;
    vec3 ray = world-eye;
    float fog = smoothstep(100.0,490.0,length(ray));
    pixel = vec4(probeColor(mix(c,atmosphere(normalize(ray)),fog)),1.0);
}"#,
);

impl Probe {
    pub fn new(gl: &Context) -> Result<Self, String> {
        let city = super::build_program(gl, include_str!("../shaders/scene.vert"), CITY)?;
        unsafe {
            let depth = gl
                .create_texture()
                .inspect_err(|_| gl.delete_program(city))?;
            let frame = gl.create_framebuffer().inspect_err(|_| {
                gl.delete_texture(depth);
                gl.delete_program(city);
            })?;
            gl.bind_texture(TEXTURE_2D, Some(depth));
            gl.tex_storage_2d(TEXTURE_2D, 1, DEPTH_COMPONENT24, SIDE, SIDE);
            gl.bind_texture(TEXTURE_2D, None);
            gl.bind_framebuffer(FRAMEBUFFER, Some(frame));
            gl.framebuffer_texture_2d(FRAMEBUFFER, DEPTH_ATTACHMENT, TEXTURE_2D, Some(depth), 0);
            let ext = gl.supported_extensions();
            let hdr = ext.contains("EXT_color_buffer_float")
                || ext.contains("EXT_color_buffer_half_float");
            // An advertised extension does not guarantee this attachment combination.
            let float_cube = hdr.then(|| Self::cube(gl, RGBA16F)).and_then(Result::ok);
            let encoded = float_cube.is_none();
            let cube = float_cube.map_or_else(|| Self::cube(gl, RGBA8), Ok);
            gl.bind_framebuffer(FRAMEBUFFER, None);
            let texture = cube.inspect_err(|_| {
                gl.delete_framebuffer(frame);
                gl.delete_texture(depth);
                gl.delete_program(city);
            })?;
            Ok(Self {
                texture,
                depth,
                frame,
                city,
                encoded,
                face: Cell::new(0),
            })
        }
    }

    fn cube(gl: &Context, format: u32) -> Result<Texture, String> {
        unsafe {
            let texture = gl.create_texture()?;
            gl.bind_texture(TEXTURE_CUBE_MAP, Some(texture));
            gl.tex_storage_2d(TEXTURE_CUBE_MAP, LEVELS, format, SIDE, SIDE);
            gl.tex_parameter_i32(
                TEXTURE_CUBE_MAP,
                TEXTURE_MIN_FILTER,
                LINEAR_MIPMAP_LINEAR as i32,
            );
            gl.tex_parameter_i32(TEXTURE_CUBE_MAP, TEXTURE_MAG_FILTER, LINEAR as i32);
            for p in [TEXTURE_WRAP_S, TEXTURE_WRAP_T, TEXTURE_WRAP_R] {
                gl.tex_parameter_i32(TEXTURE_CUBE_MAP, p, CLAMP_TO_EDGE as i32);
            }
            gl.bind_texture(TEXTURE_CUBE_MAP, None);
            for face in 0..6 {
                Self::attach(gl, texture, face);
                let status = gl.check_framebuffer_status(FRAMEBUFFER);
                if status != FRAMEBUFFER_COMPLETE {
                    gl.delete_texture(texture);
                    return Err(format!("Probe framebuffer incomplete: {status:#x}"));
                }
                // Transparent faces fall back to the sky during the first six frames.
                gl.clear_buffer_f32_slice(COLOR, 0, &[0.0; 4]);
            }
            Ok(texture)
        }
    }

    fn attach(gl: &Context, texture: Texture, face: u32) {
        unsafe {
            gl.framebuffer_texture_2d(
                FRAMEBUFFER,
                COLOR_ATTACHMENT0,
                TEXTURE_CUBE_MAP_POSITIVE_X + face,
                Some(texture),
                0,
            );
        }
    }

    pub fn begin(&self, gl: &Context, eye: Vec3) -> Mat4 {
        let i = self.face.get();
        self.face.set((i + 1) % 6);
        unsafe {
            gl.bind_framebuffer(FRAMEBUFFER, Some(self.frame));
            Self::attach(gl, self.texture, i);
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

    pub fn finish(&self, gl: &Context) {
        unsafe {
            gl.bind_framebuffer(FRAMEBUFFER, None);
            gl.bind_texture(TEXTURE_CUBE_MAP, Some(self.texture));
            gl.generate_mipmap(TEXTURE_CUBE_MAP);
            gl.bind_texture(TEXTURE_CUBE_MAP, None);
        }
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
