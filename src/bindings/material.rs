use macroquad::material::{
    gl_use_default_material, gl_use_material, load_material, MaterialParams,
};
use macroquad::math::{Vec3, Vec4};
use macroquad::miniquad::{
    BlendFactor, BlendState, BlendValue, Comparison, CullFace, Equation, PipelineParams,
    ShaderSource, UniformDesc, UniformType,
};
use steel::rvals::{FromSteelVal, IntoSteelVal, Result, SteelVal};
use steel::steel_vm::builtin::BuiltInModule;
use steel::steel_vm::register_fn::RegisterFn;
use steel::stop;

use crate::runtime::assets;
use crate::types::{
    sequence_elements, steel_to_bool, steel_to_color, steel_to_f32, steel_to_symbol_or_str,
    steel_to_vec2, steel_to_vec3, MqColor, MqMaterial, MqTexture,
};

const DEFAULT_LIT_VERTEX_SHADER: &str = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
attribute vec4 normal;

varying lowp vec2 uv;
varying lowp vec4 color;
varying mediump vec3 v_world_pos;
varying mediump vec3 v_normal;

uniform mat4 Model;
uniform mat4 Projection;

void main() {
    vec4 world = Model * vec4(position, 1.0);
    gl_Position = Projection * world;
    v_world_pos = world.xyz;
    v_normal = normalize((Model * vec4(normal.xyz, 0.0)).xyz);
    color = color0 / 255.0;
    uv = texcoord;
}
"#;

const DEFAULT_LIT_FRAGMENT_SHADER: &str = r#"#version 100
precision mediump float;

varying lowp vec2 uv;
varying lowp vec4 color;
varying mediump vec3 v_world_pos;
varying mediump vec3 v_normal;

uniform sampler2D Texture;
uniform vec3 u_light_dir;
uniform vec3 u_light_color;
uniform vec3 u_ambient_color;
uniform vec3 u_camera_pos;
uniform float u_shininess;

void main() {
    vec4 base = texture2D(Texture, uv) * color;
    vec3 n = normalize(v_normal);
    if (length(v_normal) < 0.001) {
        n = vec3(0.0, 1.0, 0.0);
    }
    vec3 l = normalize(u_light_dir);
    float diff = max(dot(n, l), 0.0);

    vec3 v = normalize(u_camera_pos - v_world_pos);
    vec3 h = normalize(l + v);
    float spec = pow(max(dot(n, h), 0.0), max(u_shininess, 1.0)) * step(0.001, diff) * 0.35;

    vec3 lit = base.rgb * (u_ambient_color + u_light_color * diff) + u_light_color * spec;
    gl_FragColor = vec4(lit, base.a);
}
"#;

fn parse_uniform_type(val: &SteelVal) -> Result<UniformType> {
    let s = steel_to_symbol_or_str(val)?.to_ascii_lowercase();
    match s.as_str() {
        "float1" | "f32" | "float" => Ok(UniformType::Float1),
        "float2" | "vec2" => Ok(UniformType::Float2),
        "float3" | "vec3" => Ok(UniformType::Float3),
        "float4" | "vec4" | "color" => Ok(UniformType::Float4),
        "int1" | "i32" | "int" => Ok(UniformType::Int1),
        "int2" | "ivec2" => Ok(UniformType::Int2),
        "int3" | "ivec3" => Ok(UniformType::Int3),
        "int4" | "ivec4" => Ok(UniformType::Int4),
        "mat4" => Ok(UniformType::Mat4),
        other => stop!(
            Generic => "load-material: unknown uniform type '{}'",
            other
        ),
    }
}

fn parse_comparison(val: &SteelVal) -> Result<Comparison> {
    let s = steel_to_symbol_or_str(val)?.to_ascii_lowercase();
    match s.as_str() {
        "always" => Ok(Comparison::Always),
        "never" => Ok(Comparison::Never),
        "less" => Ok(Comparison::Less),
        "less-or-equal" | "lequal" => Ok(Comparison::LessOrEqual),
        "greater" => Ok(Comparison::Greater),
        "greater-or-equal" | "gequal" => Ok(Comparison::GreaterOrEqual),
        "equal" => Ok(Comparison::Equal),
        "not-equal" => Ok(Comparison::NotEqual),
        other => stop!(Generic => "unknown depth-test comparison '{}'", other),
    }
}

fn parse_cull_face(val: &SteelVal) -> Result<CullFace> {
    let s = steel_to_symbol_or_str(val)?.to_ascii_lowercase();
    match s.as_str() {
        "none" | "nothing" => Ok(CullFace::Nothing),
        "back" => Ok(CullFace::Back),
        "front" => Ok(CullFace::Front),
        other => stop!(Generic => "unknown cull-face mode '{}'", other),
    }
}

fn parse_blend_mode(val: &SteelVal) -> Result<Option<BlendState>> {
    let s = steel_to_symbol_or_str(val)?.to_ascii_lowercase();
    match s.as_str() {
        "none" | "opaque" => Ok(None),
        "alpha" => Ok(Some(BlendState::new(
            Equation::Add,
            BlendFactor::Value(BlendValue::SourceAlpha),
            BlendFactor::OneMinusValue(BlendValue::SourceAlpha),
        ))),
        "additive" | "add" => Ok(Some(BlendState::new(
            Equation::Add,
            BlendFactor::Value(BlendValue::SourceAlpha),
            BlendFactor::One,
        ))),
        "multiply" | "mul" => Ok(Some(BlendState::new(
            Equation::Add,
            BlendFactor::Value(BlendValue::DestinationColor),
            BlendFactor::Zero,
        ))),
        other => stop!(Generic => "unknown blend mode '{}'", other),
    }
}

fn parse_uniform_list(val: &SteelVal) -> Result<Vec<UniformDesc>> {
    let elems = sequence_elements(val).ok_or_else(|| {
        steel::SteelErr::new(
            steel::rerrs::ErrorKind::TypeMismatch,
            format!("load-material: expected list of (name type) uniform specs, found: {val}"),
        )
    })?;
    let mut out = Vec::with_capacity(elems.len());
    for entry in &elems {
        let pair = sequence_elements(entry).ok_or_else(|| {
            steel::SteelErr::new(
                steel::rerrs::ErrorKind::TypeMismatch,
                format!("load-material: expected (name type) pair, found: {entry}"),
            )
        })?;
        if pair.len() != 2 {
            stop!(
                ConversionError => "load-material: uniform spec must have 2 elements (name type), got {}",
                pair.len()
            );
        }
        let name = steel_to_symbol_or_str(&pair[0])?;
        let ty = parse_uniform_type(&pair[1])?;
        out.push(UniformDesc::new(&name, ty));
    }
    Ok(out)
}

fn parse_string_list(val: &SteelVal) -> Result<Vec<String>> {
    let elems = sequence_elements(val).ok_or_else(|| {
        steel::SteelErr::new(
            steel::rerrs::ErrorKind::TypeMismatch,
            format!("load-material: expected list of texture uniform names, found: {val}"),
        )
    })?;
    let mut out = Vec::with_capacity(elems.len());
    for item in &elems {
        out.push(steel_to_symbol_or_str(item)?);
    }
    Ok(out)
}

fn steel_to_vec4(val: &SteelVal) -> Result<Vec4> {
    if let Ok(c) = MqColor::from_steelval(val) {
        return Ok(Vec4::new(c.0.r, c.0.g, c.0.b, c.0.a));
    }
    if let Some(elems) = sequence_elements(val) {
        if elems.len() == 4 {
            return Ok(Vec4::new(
                steel_to_f32(&elems[0])?,
                steel_to_f32(&elems[1])?,
                steel_to_f32(&elems[2])?,
                steel_to_f32(&elems[3])?,
            ));
        }
        stop!(ConversionError => "expected color or 4-element list/vector for vec4, got {} elements", elems.len());
    }
    stop!(TypeMismatch => "expected color or 4-element list/vector for vec4, found: {}", val)
}

fn steel_to_rgb_vec3(val: &SteelVal) -> Result<Vec3> {
    if let Ok(c) = steel_to_color(val) {
        return Ok(Vec3::new(c.r, c.g, c.b));
    }
    steel_to_vec3(val)
}

pub fn register(module: &mut BuiltInModule) {
    module
        .register_fn(
            "load-material",
            |vertex: SteelVal,
             fragment: SteelVal,
             uniforms: SteelVal,
             textures: SteelVal|
             -> Result<SteelVal> {
                let vert = steel_to_symbol_or_str(&vertex)?;
                let frag = steel_to_symbol_or_str(&fragment)?;
                let uniform_descs = parse_uniform_list(&uniforms)?;
                let texture_names = parse_string_list(&textures)?;

                let mat = load_material(
                    ShaderSource::Glsl {
                        vertex: &vert,
                        fragment: &frag,
                    },
                    MaterialParams {
                        uniforms: uniform_descs,
                        textures: texture_names,
                        ..Default::default()
                    },
                )
                .map_err(|e| {
                    steel::SteelErr::new(
                        steel::rerrs::ErrorKind::Generic,
                        format!("load-material: shader compilation failed: {e}"),
                    )
                })?;

                let id = assets::insert_material(mat);
                MqMaterial(id).into_steelval()
            },
        )
        .register_fn(
            "load-material-ex",
            |vertex: SteelVal,
             fragment: SteelVal,
             uniforms: SteelVal,
             textures: SteelVal,
             depth_test: SteelVal,
             depth_write: SteelVal,
             cull_face: SteelVal,
             blend: SteelVal|
             -> Result<SteelVal> {
                let vert = steel_to_symbol_or_str(&vertex)?;
                let frag = steel_to_symbol_or_str(&fragment)?;
                let uniform_descs = parse_uniform_list(&uniforms)?;
                let texture_names = parse_string_list(&textures)?;
                let pipeline_params = PipelineParams {
                    depth_test: parse_comparison(&depth_test)?,
                    depth_write: steel_to_bool(&depth_write)?,
                    cull_face: parse_cull_face(&cull_face)?,
                    color_blend: parse_blend_mode(&blend)?,
                    ..Default::default()
                };

                let mat = load_material(
                    ShaderSource::Glsl {
                        vertex: &vert,
                        fragment: &frag,
                    },
                    MaterialParams {
                        pipeline_params,
                        uniforms: uniform_descs,
                        textures: texture_names,
                    },
                )
                .map_err(|e| {
                    steel::SteelErr::new(
                        steel::rerrs::ErrorKind::Generic,
                        format!("load-material-ex: shader compilation failed: {e}"),
                    )
                })?;

                let id = assets::insert_material(mat);
                MqMaterial(id).into_steelval()
            },
        )
        .register_fn("make-lit-material", || -> Result<SteelVal> {
            let mat = load_material(
                ShaderSource::Glsl {
                    vertex: DEFAULT_LIT_VERTEX_SHADER,
                    fragment: DEFAULT_LIT_FRAGMENT_SHADER,
                },
                MaterialParams {
                    pipeline_params: PipelineParams {
                        depth_test: Comparison::LessOrEqual,
                        depth_write: true,
                        cull_face: CullFace::Nothing,
                        color_blend: Some(BlendState::new(
                            Equation::Add,
                            BlendFactor::Value(BlendValue::SourceAlpha),
                            BlendFactor::OneMinusValue(BlendValue::SourceAlpha),
                        )),
                        ..Default::default()
                    },
                    uniforms: vec![
                        UniformDesc::new("u_light_dir", UniformType::Float3),
                        UniformDesc::new("u_light_color", UniformType::Float3),
                        UniformDesc::new("u_ambient_color", UniformType::Float3),
                        UniformDesc::new("u_camera_pos", UniformType::Float3),
                        UniformDesc::new("u_shininess", UniformType::Float1),
                    ],
                    textures: Vec::new(),
                },
            )
            .map_err(|e| {
                steel::SteelErr::new(
                    steel::rerrs::ErrorKind::Generic,
                    format!("make-lit-material: failed to compile built-in lit shader: {e}"),
                )
            })?;

            mat.set_uniform("u_light_dir", Vec3::new(0.5, 1.0, 0.4).normalize());
            mat.set_uniform("u_light_color", Vec3::new(1.0, 0.98, 0.95));
            mat.set_uniform("u_ambient_color", Vec3::new(0.22, 0.24, 0.30));
            mat.set_uniform("u_camera_pos", Vec3::new(0.0, 5.0, 10.0));
            mat.set_uniform("u_shininess", 32.0_f32);

            let id = assets::insert_material(mat);
            MqMaterial(id).into_steelval()
        })
        .register_fn(
            "lit-material-set-light!",
            |mat: SteelVal,
             light_dir: SteelVal,
             light_color: SteelVal,
             ambient_color: SteelVal,
             camera_pos: SteelVal,
             shininess: SteelVal|
             -> Result<()> {
                let handle = MqMaterial::from_steelval(&mat)?;
                let dir = steel_to_vec3(&light_dir)?.normalize_or_zero();
                let lc = steel_to_rgb_vec3(&light_color)?;
                let ac = steel_to_rgb_vec3(&ambient_color)?;
                let cp = steel_to_vec3(&camera_pos)?;
                let sh = steel_to_f32(&shininess)?;

                assets::with_material(handle.0, |m| {
                    m.set_uniform("u_light_dir", dir);
                    m.set_uniform("u_light_color", lc);
                    m.set_uniform("u_ambient_color", ac);
                    m.set_uniform("u_camera_pos", cp);
                    m.set_uniform("u_shininess", sh);
                })
                .ok_or_else(|| {
                    steel::SteelErr::new(
                        steel::rerrs::ErrorKind::Generic,
                        format!(
                            "lit-material-set-light!: invalid or unloaded material #{}",
                            handle.0
                        ),
                    )
                })
            },
        )
        .register_fn(
            "material-set-uniform-f32!",
            |mat: SteelVal, name: SteelVal, val: SteelVal| -> Result<()> {
                let handle = MqMaterial::from_steelval(&mat)?;
                let uname = steel_to_symbol_or_str(&name)?;
                let v = steel_to_f32(&val)?;
                assets::with_material(handle.0, |m| m.set_uniform(&uname, v)).ok_or_else(|| {
                    steel::SteelErr::new(
                        steel::rerrs::ErrorKind::Generic,
                        format!(
                            "material-set-uniform-f32!: invalid or unloaded material #{}",
                            handle.0
                        ),
                    )
                })
            },
        )
        .register_fn(
            "material-set-uniform-vec2!",
            |mat: SteelVal, name: SteelVal, val: SteelVal| -> Result<()> {
                let handle = MqMaterial::from_steelval(&mat)?;
                let uname = steel_to_symbol_or_str(&name)?;
                let v = steel_to_vec2(&val)?;
                assets::with_material(handle.0, |m| m.set_uniform(&uname, v)).ok_or_else(|| {
                    steel::SteelErr::new(
                        steel::rerrs::ErrorKind::Generic,
                        format!(
                            "material-set-uniform-vec2!: invalid or unloaded material #{}",
                            handle.0
                        ),
                    )
                })
            },
        )
        .register_fn(
            "material-set-uniform-vec3!",
            |mat: SteelVal, name: SteelVal, val: SteelVal| -> Result<()> {
                let handle = MqMaterial::from_steelval(&mat)?;
                let uname = steel_to_symbol_or_str(&name)?;
                let v = steel_to_vec3(&val)?;
                assets::with_material(handle.0, |m| m.set_uniform(&uname, v)).ok_or_else(|| {
                    steel::SteelErr::new(
                        steel::rerrs::ErrorKind::Generic,
                        format!(
                            "material-set-uniform-vec3!: invalid or unloaded material #{}",
                            handle.0
                        ),
                    )
                })
            },
        )
        .register_fn(
            "material-set-uniform-vec4!",
            |mat: SteelVal, name: SteelVal, val: SteelVal| -> Result<()> {
                let handle = MqMaterial::from_steelval(&mat)?;
                let uname = steel_to_symbol_or_str(&name)?;
                let v = steel_to_vec4(&val)?;
                assets::with_material(handle.0, |m| m.set_uniform(&uname, v)).ok_or_else(|| {
                    steel::SteelErr::new(
                        steel::rerrs::ErrorKind::Generic,
                        format!(
                            "material-set-uniform-vec4!: invalid or unloaded material #{}",
                            handle.0
                        ),
                    )
                })
            },
        )
        .register_fn(
            "material-set-texture!",
            |mat: SteelVal, name: SteelVal, tex: SteelVal| -> Result<()> {
                let mat_handle = MqMaterial::from_steelval(&mat)?;
                let tex_handle = MqTexture::from_steelval(&tex)?;
                let uname = steel_to_symbol_or_str(&name)?;
                let texture = assets::with_texture(tex_handle.0, Clone::clone).ok_or_else(|| {
                    steel::SteelErr::new(
                        steel::rerrs::ErrorKind::Generic,
                        format!(
                            "material-set-texture!: invalid or unloaded texture #{}",
                            tex_handle.0
                        ),
                    )
                })?;
                assets::with_material(mat_handle.0, |m| m.set_texture(&uname, texture))
                    .ok_or_else(|| {
                        steel::SteelErr::new(
                            steel::rerrs::ErrorKind::Generic,
                            format!(
                                "material-set-texture!: invalid or unloaded material #{}",
                                mat_handle.0
                            ),
                        )
                    })
            },
        )
        .register_fn("use-material", |mat: SteelVal| -> Result<()> {
            let handle = MqMaterial::from_steelval(&mat)?;
            assets::with_material(handle.0, gl_use_material).ok_or_else(|| {
                steel::SteelErr::new(
                    steel::rerrs::ErrorKind::Generic,
                    format!("use-material: invalid or unloaded material #{}", handle.0),
                )
            })
        })
        .register_fn("use-default-material", || -> Result<()> {
            gl_use_default_material();
            Ok(())
        })
        .register_fn("unload-material!", |mat: SteelVal| -> Result<bool> {
            let handle = MqMaterial::from_steelval(&mat)?;
            Ok(assets::remove_material(handle.0))
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_uniform_and_pipeline_parsing_and_registration() {
        let specs = SteelVal::ListV(
            vec![
                SteelVal::ListV(
                    vec![
                        SteelVal::StringV("u_time".into()),
                        SteelVal::SymbolV("float1".into()),
                    ]
                    .into(),
                ),
                SteelVal::ListV(
                    vec![
                        SteelVal::StringV("u_res".into()),
                        SteelVal::SymbolV("vec2".into()),
                    ]
                    .into(),
                ),
            ]
            .into(),
        );
        assert_eq!(parse_uniform_list(&specs).unwrap().len(), 2);
        assert_eq!(
            parse_comparison(&SteelVal::SymbolV("less-or-equal".into())).unwrap(),
            Comparison::LessOrEqual
        );
        assert_eq!(
            parse_cull_face(&SteelVal::SymbolV("back".into())).unwrap(),
            CullFace::Back
        );
        assert!(parse_blend_mode(&SteelVal::SymbolV("additive".into()))
            .unwrap()
            .is_some());
        assert!(parse_blend_mode(&SteelVal::SymbolV("none".into()))
            .unwrap()
            .is_none());

        let mut module = BuiltInModule::new("macroquad");
        register(&mut module);
        let names = module.names();
        for expected in [
            "load-material",
            "load-material-ex",
            "make-lit-material",
            "lit-material-set-light!",
            "material-set-uniform-f32!",
            "material-set-uniform-vec2!",
            "material-set-uniform-vec3!",
            "material-set-uniform-vec4!",
            "material-set-texture!",
            "use-material",
            "use-default-material",
            "unload-material!",
        ] {
            assert!(
                names.contains(&expected.to_string()),
                "missing material fn: {expected}"
            );
        }
    }
}
