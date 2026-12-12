use glow::{HasContext, *};

pub type Size = (i32, i32);

fn half((w, h): Size) -> Size {
    ((w / 2).max(1), (h / 2).max(1))
}

pub struct Target {
    pub size: Size,
    pub color: Texture,
    pub depth: Option<Texture>,
    frame: Framebuffer,
}

impl Target {
    pub fn bind(&self, gl: &Context) {
        unsafe {
            gl.bind_framebuffer(FRAMEBUFFER, Some(self.frame));
            gl.viewport(0, 0, self.size.0, self.size.1);
        }
    }

    fn new(gl: &Context, size: Size, format: u32, scene: bool) -> Result<Self, String> {
        unsafe {
            let texture = |format, filter| -> Result<Texture, String> {
                let t = gl.create_texture()?;
                gl.bind_texture(TEXTURE_2D, Some(t));
                gl.tex_storage_2d(TEXTURE_2D, 1, format, size.0, size.1);
                for p in [TEXTURE_MIN_FILTER, TEXTURE_MAG_FILTER] {
                    gl.tex_parameter_i32(TEXTURE_2D, p, filter as i32);
                }
                for p in [TEXTURE_WRAP_S, TEXTURE_WRAP_T] {
                    gl.tex_parameter_i32(TEXTURE_2D, p, CLAMP_TO_EDGE as i32);
                }
                gl.bind_texture(TEXTURE_2D, None);
                Ok(t)
            };
            let frame = gl.create_framebuffer()?;
            let color = texture(format, LINEAR).inspect_err(|_| gl.delete_framebuffer(frame))?;
            let mut target = Self {
                size,
                frame,
                color,
                depth: None,
            };
            if scene {
                target.depth =
                    Some(texture(DEPTH_COMPONENT24, NEAREST).inspect_err(|_| target.destroy(gl))?);
            }
            gl.bind_framebuffer(FRAMEBUFFER, Some(frame));
            gl.framebuffer_texture_2d(FRAMEBUFFER, COLOR_ATTACHMENT0, TEXTURE_2D, Some(color), 0);
            if scene {
                gl.framebuffer_texture_2d(
                    FRAMEBUFFER,
                    DEPTH_ATTACHMENT,
                    TEXTURE_2D,
                    target.depth,
                    0,
                );
            }
            let status = gl.check_framebuffer_status(FRAMEBUFFER);
            gl.bind_framebuffer(FRAMEBUFFER, None);
            if status != FRAMEBUFFER_COMPLETE {
                target.destroy(gl);
                return Err(format!("Post framebuffer {size:?} incomplete: {status:#x}"));
            }
            Ok(target)
        }
    }

    fn destroy(&self, gl: &Context) {
        unsafe {
            gl.delete_framebuffer(self.frame);
            gl.delete_texture(self.color);
            if let Some(t) = self.depth {
                gl.delete_texture(t);
            }
        }
    }
}

pub struct Targets {
    pub scene: Target,
    pub display: Target,
    pub effects: Vec<Target>,
    pub down: Vec<Target>,
    pub up: Vec<Target>,
    pub meter: Vec<Target>,
    pub history: Vec<Target>,
}

impl Targets {
    pub fn new(gl: &Context, size: Size, format: u32) -> Result<Self, String> {
        let scene = Target::new(gl, size, format, true)?;
        let display = Target::new(gl, size, RGBA8, false).inspect_err(|_| scene.destroy(gl))?;
        let mut set = Self {
            scene,
            display,
            effects: vec![],
            down: vec![],
            up: vec![],
            meter: vec![],
            history: vec![],
        };
        set.allocate(gl, size, format)
            .inspect_err(|_| set.destroy(gl))?;
        Ok(set)
    }

    fn allocate(&mut self, gl: &Context, mut size: Size, format: u32) -> Result<(), String> {
        for _ in 0..2 {
            self.effects
                .push(Target::new(gl, half(size), RGBA8, false)?);
        }
        for i in 0..5 {
            size = half(size);
            self.down.push(Target::new(gl, size, format, false)?);
            if size == (1, 1) || i == 4 {
                break;
            }
            self.up.push(Target::new(gl, size, format, false)?);
        }
        for n in [32, 16, 8, 4, 2, 1] {
            self.meter.push(Target::new(gl, (n, n), format, false)?);
        }
        for _ in 0..2 {
            self.history.push(Target::new(gl, (1, 1), RGBA8, false)?);
        }
        Ok(())
    }

    pub fn destroy(&self, gl: &Context) {
        self.scene.destroy(gl);
        self.display.destroy(gl);
        for t in self
            .down
            .iter()
            .chain(&self.effects)
            .chain(&self.up)
            .chain(&self.meter)
            .chain(&self.history)
        {
            t.destroy(gl);
        }
    }
}

#[test]
fn mip_sizes_never_collapse() {
    assert_eq!(half((1921, 1080)), (960, 540));
    assert_eq!(half((1, 5)), (1, 2));
    assert_eq!(half((1, 1)), (1, 1));
}
