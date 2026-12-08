use macroquad::text::{
    draw_multiline_text, draw_multiline_text_ex, draw_text, draw_text_ex,
    load_ttf_font_from_bytes, measure_text, TextParams,
};
use steel::rvals::{FromSteelVal, IntoSteelVal, Result, SteelVal};
use steel::steel_vm::builtin::BuiltInModule;
use steel::steel_vm::register_fn::RegisterFn;
use steel::stop;

use crate::runtime::assets;
use crate::types::{
    steel_to_color, steel_to_f32, steel_to_optional_f32, steel_to_symbol_or_str, MqFont,
};

fn steel_to_text(val: &SteelVal) -> Result<String> {
    match val {
        SteelVal::StringV(s) => Ok(s.as_str().to_owned()),
        SteelVal::SymbolV(s) => Ok(s.as_str().to_owned()),
        _ => stop!(TypeMismatch => "expected string for text argument, found: {}", val),
    }
}

fn validate_font_size_u16(val: &SteelVal) -> Result<u16> {
    let size = steel_to_f32(val)?;
    if !size.is_finite() || size < 0.0 || size > u16::MAX as f32 {
        stop!(
            ConversionError => "font-size out of valid range (0..=65535), found: {}",
            size
        );
    }
    Ok(size.round() as u16)
}

fn steel_to_optional_font_id(val: &SteelVal) -> Result<Option<u64>> {
    match val {
        SteelVal::BoolV(false) | SteelVal::Void => Ok(None),
        other => Ok(Some(MqFont::from_steelval(other)?.0)),
    }
}

pub fn register(module: &mut BuiltInModule) {
    module
        .register_fn("load-ttf-font", |path: SteelVal| -> Result<SteelVal> {
            let raw_path = steel_to_symbol_or_str(&path)?;
            let resolved = assets::resolve_asset_path(&raw_path);
            let canonical = std::fs::canonicalize(&resolved).unwrap_or_else(|_| resolved.clone());

            if let Some(id) = assets::cached_font_id(&canonical) {
                return MqFont(id).into_steelval();
            }

            let bytes = std::fs::read(&resolved).map_err(|e| {
                steel::SteelErr::new(
                    steel::rerrs::ErrorKind::Io,
                    format!("load-ttf-font: failed to read {:?}: {}", resolved, e),
                )
            })?;
            let font = load_ttf_font_from_bytes(&bytes).map_err(|e| {
                steel::SteelErr::new(
                    steel::rerrs::ErrorKind::Generic,
                    format!("load-ttf-font: failed to parse {:?}: {}", resolved, e),
                )
            })?;
            let id = assets::insert_font(font, Some(canonical));
            MqFont(id).into_steelval()
        })
        .register_fn("unload-font!", |font: SteelVal| -> Result<bool> {
            let handle = MqFont::from_steelval(&font)?;
            Ok(assets::remove_font(handle.0))
        })
        .register_fn(
            "draw-text",
            |text: SteelVal,
             x: SteelVal,
             y: SteelVal,
             font_size: SteelVal,
             color: SteelVal|
             -> Result<()> {
                let s = steel_to_text(&text)?;
                draw_text(
                    &s,
                    steel_to_f32(&x)?,
                    steel_to_f32(&y)?,
                    steel_to_f32(&font_size)?,
                    steel_to_color(&color)?,
                );
                Ok(())
            },
        )
        .register_fn(
            "draw-text-ex",
            |text: SteelVal,
             x: SteelVal,
             y: SteelVal,
             font: SteelVal,
             font_size: SteelVal,
             font_scale: SteelVal,
             rotation: SteelVal,
             color: SteelVal|
             -> Result<()> {
                let s = steel_to_text(&text)?;
                let x = steel_to_f32(&x)?;
                let y = steel_to_f32(&y)?;
                let font_id = steel_to_optional_font_id(&font)?;
                let sz = validate_font_size_u16(&font_size)?;
                let scale = steel_to_f32(&font_scale)?;
                let rot = steel_to_f32(&rotation)?;
                let c = steel_to_color(&color)?;

                if let Some(id) = font_id {
                    assets::with_font(id, |f| {
                        draw_text_ex(
                            &s,
                            x,
                            y,
                            TextParams {
                                font: Some(f),
                                font_size: sz,
                                font_scale: scale,
                                rotation: rot,
                                color: c,
                                ..Default::default()
                            },
                        );
                    })
                    .ok_or_else(|| {
                        steel::SteelErr::new(
                            steel::rerrs::ErrorKind::Generic,
                            format!("draw-text-ex: invalid or unloaded font handle #{id}"),
                        )
                    })?;
                } else {
                    draw_text_ex(
                        &s,
                        x,
                        y,
                        TextParams {
                            font: None,
                            font_size: sz,
                            font_scale: scale,
                            rotation: rot,
                            color: c,
                            ..Default::default()
                        },
                    );
                }
                Ok(())
            },
        )
        .register_fn(
            "draw-multiline-text",
            |text: SteelVal,
             x: SteelVal,
             y: SteelVal,
             font_size: SteelVal,
             line_factor: SteelVal,
             color: SteelVal|
             -> Result<()> {
                let s = steel_to_text(&text)?;
                draw_multiline_text(
                    &s,
                    steel_to_f32(&x)?,
                    steel_to_f32(&y)?,
                    steel_to_f32(&font_size)?,
                    steel_to_optional_f32(&line_factor)?,
                    steel_to_color(&color)?,
                );
                Ok(())
            },
        )
        .register_fn(
            "draw-multiline-text-ex",
            |text: SteelVal,
             x: SteelVal,
             y: SteelVal,
             font: SteelVal,
             font_size: SteelVal,
             line_factor: SteelVal,
             color: SteelVal|
             -> Result<()> {
                let s = steel_to_text(&text)?;
                let x = steel_to_f32(&x)?;
                let y = steel_to_f32(&y)?;
                let font_id = steel_to_optional_font_id(&font)?;
                let sz = validate_font_size_u16(&font_size)?;
                let lf = steel_to_optional_f32(&line_factor)?;
                let c = steel_to_color(&color)?;

                if let Some(id) = font_id {
                    assets::with_font(id, |f| {
                        draw_multiline_text_ex(
                            &s,
                            x,
                            y,
                            lf,
                            TextParams {
                                font: Some(f),
                                font_size: sz,
                                color: c,
                                ..Default::default()
                            },
                        );
                    })
                    .ok_or_else(|| {
                        steel::SteelErr::new(
                            steel::rerrs::ErrorKind::Generic,
                            format!(
                                "draw-multiline-text-ex: invalid or unloaded font handle #{id}"
                            ),
                        )
                    })?;
                } else {
                    draw_multiline_text_ex(
                        &s,
                        x,
                        y,
                        lf,
                        TextParams {
                            font: None,
                            font_size: sz,
                            color: c,
                            ..Default::default()
                        },
                    );
                }
                Ok(())
            },
        )
        .register_fn(
            "measure-text",
            |text: SteelVal, font_size: SteelVal| -> Result<SteelVal> {
                let s = steel_to_text(&text)?;
                let sz = validate_font_size_u16(&font_size)?;
                let dims = measure_text(&s, None, sz, 1.0);
                Ok(SteelVal::ListV(
                    vec![
                        SteelVal::NumV(dims.width as f64),
                        SteelVal::NumV(dims.height as f64),
                        SteelVal::NumV(dims.offset_y as f64),
                    ]
                    .into(),
                ))
            },
        )
        .register_fn(
            "measure-text-ex",
            |text: SteelVal,
             font: SteelVal,
             font_size: SteelVal,
             font_scale: SteelVal|
             -> Result<SteelVal> {
                let s = steel_to_text(&text)?;
                let font_id = steel_to_optional_font_id(&font)?;
                let sz = validate_font_size_u16(&font_size)?;
                let scale = steel_to_f32(&font_scale)?;
                let dims = if let Some(id) = font_id {
                    assets::with_font(id, |f| measure_text(&s, Some(f), sz, scale)).ok_or_else(
                        || {
                            steel::SteelErr::new(
                                steel::rerrs::ErrorKind::Generic,
                                format!("measure-text-ex: invalid or unloaded font handle #{id}"),
                            )
                        },
                    )?
                } else {
                    measure_text(&s, None, sz, scale)
                };
                Ok(SteelVal::ListV(
                    vec![
                        SteelVal::NumV(dims.width as f64),
                        SteelVal::NumV(dims.height as f64),
                        SteelVal::NumV(dims.offset_y as f64),
                    ]
                    .into(),
                ))
            },
        );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_text_helpers_and_registration() {
        assert_eq!(validate_font_size_u16(&SteelVal::IntV(24)).unwrap(), 24);
        assert_eq!(validate_font_size_u16(&SteelVal::NumV(18.4)).unwrap(), 18);
        assert!(validate_font_size_u16(&SteelVal::IntV(-1)).is_err());
        assert_eq!(
            steel_to_optional_font_id(&SteelVal::BoolV(false)).unwrap(),
            None
        );

        let mut module = BuiltInModule::new("macroquad");
        register(&mut module);
        let names = module.names();
        for expected in [
            "load-ttf-font",
            "unload-font!",
            "draw-text",
            "draw-text-ex",
            "draw-multiline-text",
            "draw-multiline-text-ex",
            "measure-text",
            "measure-text-ex",
        ] {
            assert!(
                names.contains(&expected.to_string()),
                "missing text/font fn: {expected}"
            );
        }
    }
}
