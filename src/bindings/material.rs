use macroquad::material::{
    gl_use_default_material, gl_use_material, load_material, MaterialParams,
};
use macroquad::math::Vec4;
use macroquad::miniquad::{ShaderSource, UniformDesc, UniformType};
use steel::rvals::{FromSteelVal, IntoSteelVal, Result, SteelVal};
use steel::steel_vm::builtin::BuiltInModule;
use steel::steel_vm::register_fn::RegisterFn;
use steel::stop;

use crate::runtime::assets;
use crate::types::{
    sequence_elements, steel_to_f32, steel_to_symbol_or_str, steel_to_vec2, steel_to_vec3,
    MqColor, MqMaterial, MqTexture,
};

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
    fn test_uniform_spec_parsing_and_registration() {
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
        let parsed = parse_uniform_list(&specs).unwrap();
        assert_eq!(parsed.len(), 2);

        let mut module = BuiltInModule::new("macroquad");
        register(&mut module);
        let names = module.names();
        for expected in [
            "load-material",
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
