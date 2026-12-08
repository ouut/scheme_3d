use macroquad::math::Vec2;
use macroquad::texture::{
    draw_texture, draw_texture_ex, render_target, set_default_filter_mode, DrawTextureParams,
    FilterMode, Image, Texture2D,
};
use steel::rvals::{FromSteelVal, IntoSteelVal, Result, SteelVal};
use steel::steel_vm::builtin::BuiltInModule;
use steel::steel_vm::register_fn::RegisterFn;
use steel::stop;

use crate::runtime::assets;
use crate::types::{
    sequence_elements, steel_to_bool, steel_to_color, steel_to_f32, steel_to_optional_rect,
    steel_to_optional_vec2, steel_to_symbol_or_str, steel_to_u32, steel_to_u8, vec2_into_steelval,
    MqRenderTarget, MqTexture,
};

fn parse_filter_mode(val: &SteelVal) -> Result<FilterMode> {
    let s = steel_to_symbol_or_str(val)?.to_ascii_lowercase();
    match s.as_str() {
        "nearest" | "pixel" | "point" => Ok(FilterMode::Nearest),
        "linear" | "smooth" | "bilinear" => Ok(FilterMode::Linear),
        other => stop!(
            Generic => "expected filter mode 'nearest or 'linear, got: {}",
            other
        ),
    }
}

fn steel_to_rgba_bytes(val: &SteelVal, width: u16, height: u16) -> Result<Vec<u8>> {
    let expected = (width as usize) * (height as usize) * 4;
    let elems = sequence_elements(val).ok_or_else(|| {
        steel::SteelErr::new(
            steel::rerrs::ErrorKind::TypeMismatch,
            format!("expected list or vector of RGBA bytes, found: {val}"),
        )
    })?;
    if elems.len() != expected {
        stop!(
            ConversionError => "texture-from-rgba: expected {} bytes for {}x{} RGBA image, got {}",
            expected,
            width,
            height,
            elems.len()
        );
    }
    let mut bytes = Vec::with_capacity(expected);
    for item in &elems {
        bytes.push(steel_to_u8(item)?);
    }
    Ok(bytes)
}

pub fn register(module: &mut BuiltInModule) {
    module
        .register_fn("load-texture", |path: SteelVal| -> Result<SteelVal> {
            let raw_path = steel_to_symbol_or_str(&path)?;
            let resolved = assets::resolve_asset_path(&raw_path);
            let canonical = std::fs::canonicalize(&resolved).unwrap_or_else(|_| resolved.clone());

            if let Some(id) = assets::cached_texture_id(&canonical) {
                return MqTexture(id).into_steelval();
            }

            let bytes = std::fs::read(&resolved).map_err(|e| {
                steel::SteelErr::new(
                    steel::rerrs::ErrorKind::Io,
                    format!("load-texture: failed to read {:?}: {}", resolved, e),
                )
            })?;
            let img = Image::from_file_with_format(&bytes, None).map_err(|e| {
                steel::SteelErr::new(
                    steel::rerrs::ErrorKind::Generic,
                    format!("load-texture: failed to decode {:?}: {}", resolved, e),
                )
            })?;
            let tex = Texture2D::from_image(&img);
            let id = assets::insert_texture(tex, Some(canonical));
            MqTexture(id).into_steelval()
        })
        .register_fn(
            "texture-from-rgba",
            |width: SteelVal, height: SteelVal, rgba: SteelVal| -> Result<SteelVal> {
                let w = steel_to_u32(&width)?;
                let h = steel_to_u32(&height)?;
                let w16 = u16::try_from(w).map_err(|_| {
                    steel::SteelErr::new(
                        steel::rerrs::ErrorKind::ConversionError,
                        format!("texture-from-rgba: width out of u16 range: {w}"),
                    )
                })?;
                let h16 = u16::try_from(h).map_err(|_| {
                    steel::SteelErr::new(
                        steel::rerrs::ErrorKind::ConversionError,
                        format!("texture-from-rgba: height out of u16 range: {h}"),
                    )
                })?;
                let bytes = steel_to_rgba_bytes(&rgba, w16, h16)?;
                let tex = Texture2D::from_rgba8(w16, h16, &bytes);
                let id = assets::insert_texture(tex, None);
                MqTexture(id).into_steelval()
            },
        )
        .register_fn("texture-width", |tex: SteelVal| -> Result<f64> {
            let handle = MqTexture::from_steelval(&tex)?;
            assets::with_texture(handle.0, |t| t.width() as f64).ok_or_else(|| {
                steel::SteelErr::new(
                    steel::rerrs::ErrorKind::Generic,
                    format!("texture-width: invalid or unloaded texture handle #{}", handle.0),
                )
            })
        })
        .register_fn("texture-height", |tex: SteelVal| -> Result<f64> {
            let handle = MqTexture::from_steelval(&tex)?;
            assets::with_texture(handle.0, |t| t.height() as f64).ok_or_else(|| {
                steel::SteelErr::new(
                    steel::rerrs::ErrorKind::Generic,
                    format!("texture-height: invalid or unloaded texture handle #{}", handle.0),
                )
            })
        })
        .register_fn("texture-size", |tex: SteelVal| -> Result<SteelVal> {
            let handle = MqTexture::from_steelval(&tex)?;
            let sz = assets::with_texture(handle.0, |t| Vec2::new(t.width(), t.height()))
                .ok_or_else(|| {
                    steel::SteelErr::new(
                        steel::rerrs::ErrorKind::Generic,
                        format!("texture-size: invalid or unloaded texture handle #{}", handle.0),
                    )
                })?;
            vec2_into_steelval(sz)
        })
        .register_fn(
            "texture-set-filter!",
            |tex: SteelVal, mode: SteelVal| -> Result<()> {
                let handle = MqTexture::from_steelval(&tex)?;
                let filter = parse_filter_mode(&mode)?;
                assets::with_texture(handle.0, |t| t.set_filter(filter)).ok_or_else(|| {
                    steel::SteelErr::new(
                        steel::rerrs::ErrorKind::Generic,
                        format!(
                            "texture-set-filter!: invalid or unloaded texture handle #{}",
                            handle.0
                        ),
                    )
                })
            },
        )
        .register_fn(
            "set-default-texture-filter!",
            |mode: SteelVal| -> Result<()> {
                let filter = parse_filter_mode(&mode)?;
                set_default_filter_mode(filter);
                Ok(())
            },
        )
        .register_fn("unload-texture!", |tex: SteelVal| -> Result<bool> {
            let handle = MqTexture::from_steelval(&tex)?;
            Ok(assets::remove_texture(handle.0))
        })
        .register_fn(
            "draw-texture",
            |tex: SteelVal, x: SteelVal, y: SteelVal, color: SteelVal| -> Result<()> {
                let handle = MqTexture::from_steelval(&tex)?;
                let x = steel_to_f32(&x)?;
                let y = steel_to_f32(&y)?;
                let c = steel_to_color(&color)?;
                assets::with_texture(handle.0, |t| draw_texture(t, x, y, c)).ok_or_else(|| {
                    steel::SteelErr::new(
                        steel::rerrs::ErrorKind::Generic,
                        format!("draw-texture: invalid or unloaded texture handle #{}", handle.0),
                    )
                })
            },
        )
        .register_fn(
            "draw-texture-ex",
            |tex: SteelVal,
             x: SteelVal,
             y: SteelVal,
             color: SteelVal,
             dest_size: SteelVal,
             source: SteelVal,
             rotation: SteelVal,
             flip_x: SteelVal,
             flip_y: SteelVal,
             pivot: SteelVal|
             -> Result<()> {
                let handle = MqTexture::from_steelval(&tex)?;
                let x = steel_to_f32(&x)?;
                let y = steel_to_f32(&y)?;
                let c = steel_to_color(&color)?;
                let params = DrawTextureParams {
                    dest_size: steel_to_optional_vec2(&dest_size)?,
                    source: steel_to_optional_rect(&source)?,
                    rotation: steel_to_f32(&rotation)?,
                    flip_x: steel_to_bool(&flip_x)?,
                    flip_y: steel_to_bool(&flip_y)?,
                    pivot: steel_to_optional_vec2(&pivot)?,
                };
                assets::with_texture(handle.0, |t| draw_texture_ex(t, x, y, c, params)).ok_or_else(
                    || {
                        steel::SteelErr::new(
                            steel::rerrs::ErrorKind::Generic,
                            format!(
                                "draw-texture-ex: invalid or unloaded texture handle #{}",
                                handle.0
                            ),
                        )
                    },
                )
            },
        )
        .register_fn(
            "make-render-target",
            |width: SteelVal, height: SteelVal| -> Result<SteelVal> {
                let w = steel_to_u32(&width)?.max(1);
                let h = steel_to_u32(&height)?.max(1);
                let rt = render_target(w, h);
                let id = assets::insert_render_target(rt);
                MqRenderTarget(id).into_steelval()
            },
        )
        .register_fn("render-target-texture", |rt: SteelVal| -> Result<SteelVal> {
            let handle = MqRenderTarget::from_steelval(&rt)?;
            let tex_id = assets::get_render_target_texture_id(handle.0).ok_or_else(|| {
                steel::SteelErr::new(
                    steel::rerrs::ErrorKind::Generic,
                    format!(
                        "render-target-texture: invalid or unloaded render-target handle #{}",
                        handle.0
                    ),
                )
            })?;
            MqTexture(tex_id).into_steelval()
        })
        .register_fn("render-target-size", |rt: SteelVal| -> Result<SteelVal> {
            let handle = MqRenderTarget::from_steelval(&rt)?;
            let tex_id = assets::get_render_target_texture_id(handle.0).ok_or_else(|| {
                steel::SteelErr::new(
                    steel::rerrs::ErrorKind::Generic,
                    format!(
                        "render-target-size: invalid or unloaded render-target handle #{}",
                        handle.0
                    ),
                )
            })?;
            let sz = assets::with_texture(tex_id, |t| Vec2::new(t.width(), t.height()))
                .ok_or_else(|| {
                    steel::SteelErr::new(
                        steel::rerrs::ErrorKind::Generic,
                        format!("render-target-size: missing backing texture for #{}", handle.0),
                    )
                })?;
            vec2_into_steelval(sz)
        })
        .register_fn("unload-render-target!", |rt: SteelVal| -> Result<bool> {
            let handle = MqRenderTarget::from_steelval(&rt)?;
            Ok(assets::remove_render_target(handle.0))
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_filter_mode_and_rgba_validation() {
        assert_eq!(
            parse_filter_mode(&SteelVal::SymbolV("nearest".into())).unwrap(),
            FilterMode::Nearest
        );
        assert_eq!(
            parse_filter_mode(&SteelVal::SymbolV("linear".into())).unwrap(),
            FilterMode::Linear
        );
        assert!(parse_filter_mode(&SteelVal::SymbolV("unknown".into())).is_err());

        let valid = SteelVal::ListV(
            vec![
                SteelVal::IntV(255),
                SteelVal::IntV(0),
                SteelVal::IntV(128),
                SteelVal::IntV(255),
            ]
            .into(),
        );
        assert_eq!(steel_to_rgba_bytes(&valid, 1, 1).unwrap(), vec![255, 0, 128, 255]);
        assert!(steel_to_rgba_bytes(&valid, 2, 2).is_err());
    }

    #[test]
    fn test_texture_registration() {
        let mut module = BuiltInModule::new("macroquad");
        register(&mut module);
        let names = module.names();
        for expected in [
            "load-texture",
            "texture-from-rgba",
            "texture-width",
            "texture-height",
            "texture-size",
            "texture-set-filter!",
            "set-default-texture-filter!",
            "unload-texture!",
            "draw-texture",
            "draw-texture-ex",
            "make-render-target",
            "render-target-texture",
            "render-target-size",
            "unload-render-target!",
        ] {
            assert!(
                names.contains(&expected.to_string()),
                "missing texture/render-target fn: {expected}"
            );
        }
    }
}
