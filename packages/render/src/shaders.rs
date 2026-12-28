use super::{build_program, probe};
use glow::{Context, HasContext, UniformLocation};

const SCENE_VERTEX: &str = include_str!("../shaders/scene.vert");
const SCREEN_VERTEX: &str = include_str!("../shaders/sky.vert");
const EMPTY: &str = "#version 300 es\nprecision highp float; void main() {}";
const LIGHTING: [&str; 3] = ["eye", "sun", "encodedProbe"];

pub struct Lighting {
    pub eye: UniformLocation,
    pub sun: UniformLocation,
    pub encoded: UniformLocation,
}

// Keep the names checked without a GPU identical to those queried at link time.
macro_rules! shader {
    ($name:ident, $test:ident, $vertex:expr, $fragment:expr,
     $($field:ident: $uniform:literal),+ $(; $lighting:ident)?) => {
        pub struct $name {
            pub id: glow::Program,
            $(pub $field: UniformLocation,)+
            $(pub $lighting: Lighting,)?
        }

        impl $name {
            pub fn new(gl: &Context) -> Result<Self, String> {
                let id = build_program(gl, $vertex, $fragment)?;
                let location = |name| unsafe {
                    gl.get_uniform_location(id, name).ok_or_else(|| {
                        gl.delete_program(id);
                        format!("{}: missing uniform {name}", stringify!($name))
                    })
                };
                Ok(Self {
                    id,
                    $($field: location($uniform)?,)+
                    $($lighting: {
                        let [eye, sun, encoded] = LIGHTING;
                        Lighting { eye: location(eye)?, sun: location(sun)?, encoded: location(encoded)? }
                    },)?
                })
            }
        }

        #[test]
        fn $test() {
            let names = [$($uniform),+].into_iter();
            $(let $lighting = LIGHTING;
              let names = names.chain($lighting);)?
            tests::check($vertex, $fragment, names);
        }
    };
}

shader!(Scene, scene, SCENE_VERTEX,
    concat!(include_str!("../shaders/common.glsl"), "\n", include_str!("../shaders/scene.frag")),
    model: "model", view: "viewProj", light: "lightVP", mid: "midVP", far: "farVP",
    time: "time", focus: "focus", count: "carCount", centers: "centers[0]", axes: "axes[0]",
    near_map: "shadowMap", mid_map: "midMap", far_map: "farMap", environment: "environment";
    lighting);

shader!(Sky, sky, SCREEN_VERTEX,
    concat!(include_str!("../shaders/common.glsl"), "\n", include_str!("../shaders/sky.frag")),
    inverse: "inverseVP"; lighting);

shader!(City, city, SCENE_VERTEX, probe::CITY, model: "model", view: "viewProj"; lighting);
shader!(Depth, depth, include_str!("../shaders/shadow.vert"), EMPTY, model: "model", light: "lightVP");
shader!(Prepass, prepass, SCENE_VERTEX, EMPTY, model: "model", view: "viewProj");
shader!(Puff, puff, include_str!("../shaders/puff.vert"), include_str!("../shaders/puff.frag"),
    vp: "vp", sun: "sun");
shader!(Post, post, SCREEN_VERTEX, include_str!("../shaders/post.frag"),
    source: "source", extra: "extra", exposure: "exposure", depth: "depthMap", effects: "effects",
    weight: "weight", threshold: "threshold", sun: "sunClip", inverse: "invVP", mode: "mode");

#[cfg(test)]
mod tests {
    fn source(raw: &str) -> String {
        let code = raw
            .lines()
            .map(|line| line.split("//").next().unwrap())
            .collect::<Vec<_>>()
            .join("\n");
        assert_eq!(code.lines().next(), Some("#version 300 es"));
        assert_eq!(code.matches("#version").count(), 1);
        assert!(!code.contains("#include"));
        let mut closing = Vec::new();
        for c in code.chars() {
            match c {
                '{' => closing.push('}'),
                '(' => closing.push(')'),
                '[' => closing.push(']'),
                '}' | ')' | ']' => assert_eq!(closing.pop(), Some(c), "unexpected {c}"),
                _ => (),
            }
        }
        assert!(closing.is_empty(), "missing {closing:?}");
        code
    }

    fn declares(code: &str, name: &str) -> bool {
        code.split(';').any(|statement| {
            let mut words = statement.split_whitespace().skip_while(|w| *w != "uniform");
            words.next();
            if matches!(words.next(), Some("highp" | "mediump" | "lowp")) {
                words.next();
            }
            words.collect::<String>().split(',').any(|field| {
                if let Some(array) = name.strip_suffix("[0]") {
                    field.split_once('[').is_some_and(|(base, _)| base == array)
                } else {
                    field == name
                }
            })
        })
    }

    pub(super) fn check(vertex: &str, fragment: &str, names: impl Iterator<Item = &'static str>) {
        let stages = [source(vertex), source(fragment)];
        for name in names {
            assert!(
                stages.iter().any(|s| declares(s, name)),
                "undeclared uniform {name}"
            );
        }
    }

    #[test]
    fn all_lookups_use_checked_bindings() {
        for file in [
            include_str!("renderer.rs"),
            include_str!("probe.rs"),
            include_str!("post.rs"),
            include_str!("streams.rs"),
        ] {
            assert!(
                !file.contains("get_uniform_location"),
                "register uniforms with shader! instead"
            );
        }
    }
}
