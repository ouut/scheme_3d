use macroquad::math::Quat;
use macroquad::models::{
    draw_affine_parallelepiped, draw_affine_parallelogram, draw_cube, draw_cube_wires,
    draw_cylinder, draw_cylinder_ex, draw_cylinder_wires, draw_grid, draw_grid_ex, draw_line_3d,
    draw_plane, draw_sphere, draw_sphere_ex, draw_sphere_wires, DrawCylinderParams,
    DrawSphereParams,
};
use macroquad::prelude::DrawMode;
use steel::rvals::{FromSteelVal, Result, SteelVal};
use steel::steel_vm::builtin::{Arity, BuiltInModule};
use steel::steel_vm::register_fn::RegisterFn;
use steel::stop;

use crate::runtime::assets;
use crate::types::{
    steel_to_bool, steel_to_color, steel_to_f32, steel_to_u32, steel_to_usize, steel_to_vec2,
    steel_to_vec3, MqTexture,
};

fn steel_to_optional_texture_id(val: &SteelVal) -> Result<Option<u64>> {
    match val {
        SteelVal::BoolV(false) | SteelVal::Void => Ok(None),
        other => Ok(Some(MqTexture::from_steelval(other)?.0)),
    }
}

fn draw_cylinder_native(args: &[SteelVal]) -> Result<SteelVal> {
    match args.len() {
        5 => {
            draw_cylinder(
                steel_to_vec3(&args[0])?,
                steel_to_f32(&args[1])?,
                steel_to_f32(&args[2])?,
                steel_to_f32(&args[3])?,
                None,
                steel_to_color(&args[4])?,
            );
            Ok(SteelVal::Void)
        }
        6 => {
            draw_cylinder_ex(
                steel_to_vec3(&args[0])?,
                steel_to_f32(&args[1])?,
                steel_to_f32(&args[2])?,
                steel_to_f32(&args[3])?,
                None,
                steel_to_color(&args[5])?,
                DrawCylinderParams {
                    sides: steel_to_usize(&args[4])?,
                    draw_mode: DrawMode::Triangles,
                },
            );
            Ok(SteelVal::Void)
        }
        n => stop!(ArityMismatch => "draw-cylinder expected 5 or 6 arguments, got {}", n),
    }
}

fn draw_cylinder_wires_native(args: &[SteelVal]) -> Result<SteelVal> {
    match args.len() {
        5 => {
            draw_cylinder_wires(
                steel_to_vec3(&args[0])?,
                steel_to_f32(&args[1])?,
                steel_to_f32(&args[2])?,
                steel_to_f32(&args[3])?,
                None,
                steel_to_color(&args[4])?,
            );
            Ok(SteelVal::Void)
        }
        6 => {
            draw_cylinder_ex(
                steel_to_vec3(&args[0])?,
                steel_to_f32(&args[1])?,
                steel_to_f32(&args[2])?,
                steel_to_f32(&args[3])?,
                None,
                steel_to_color(&args[5])?,
                DrawCylinderParams {
                    sides: steel_to_usize(&args[4])?,
                    draw_mode: DrawMode::Lines,
                },
            );
            Ok(SteelVal::Void)
        }
        n => stop!(ArityMismatch => "draw-cylinder-wires expected 5 or 6 arguments, got {}", n),
    }
}

pub fn register(module: &mut BuiltInModule) {
    module
        .register_fn(
            "draw-cube",
            |pos: SteelVal, size: SteelVal, color: SteelVal| -> Result<()> {
                draw_cube(
                    steel_to_vec3(&pos)?,
                    steel_to_vec3(&size)?,
                    None,
                    steel_to_color(&color)?,
                );
                Ok(())
            },
        )
        .register_fn(
            "draw-cube-wires",
            |pos: SteelVal, size: SteelVal, color: SteelVal| -> Result<()> {
                draw_cube_wires(
                    steel_to_vec3(&pos)?,
                    steel_to_vec3(&size)?,
                    steel_to_color(&color)?,
                );
                Ok(())
            },
        )
        .register_fn(
            "draw-sphere",
            |center: SteelVal, radius: SteelVal, color: SteelVal| -> Result<()> {
                draw_sphere(
                    steel_to_vec3(&center)?,
                    steel_to_f32(&radius)?,
                    None,
                    steel_to_color(&color)?,
                );
                Ok(())
            },
        )
        .register_fn(
            "draw-sphere-wires",
            |center: SteelVal, radius: SteelVal, color: SteelVal| -> Result<()> {
                draw_sphere_wires(
                    steel_to_vec3(&center)?,
                    steel_to_f32(&radius)?,
                    None,
                    steel_to_color(&color)?,
                );
                Ok(())
            },
        )
        .register_fn(
            "draw-sphere-ex",
            |center: SteelVal,
             radius: SteelVal,
             rings: SteelVal,
             slices: SteelVal,
             wires: SteelVal,
             color: SteelVal|
             -> Result<()> {
                let draw_mode = if steel_to_bool(&wires)? {
                    DrawMode::Lines
                } else {
                    DrawMode::Triangles
                };
                draw_sphere_ex(
                    steel_to_vec3(&center)?,
                    steel_to_f32(&radius)?,
                    None,
                    steel_to_color(&color)?,
                    DrawSphereParams {
                        rings: steel_to_usize(&rings)?,
                        slices: steel_to_usize(&slices)?,
                        draw_mode,
                    },
                );
                Ok(())
            },
        )
        .register_native_fn("draw-cylinder", draw_cylinder_native, Arity::Range(5, 6))
        .register_native_fn(
            "draw-cylinder-wires",
            draw_cylinder_wires_native,
            Arity::Range(5, 6),
        )
        .register_fn(
            "draw-cylinder-ex",
            |pos: SteelVal,
             radius_top: SteelVal,
             radius_bottom: SteelVal,
             height: SteelVal,
             sides: SteelVal,
             wires: SteelVal,
             color: SteelVal|
             -> Result<()> {
                let draw_mode = if steel_to_bool(&wires)? {
                    DrawMode::Lines
                } else {
                    DrawMode::Triangles
                };
                draw_cylinder_ex(
                    steel_to_vec3(&pos)?,
                    steel_to_f32(&radius_top)?,
                    steel_to_f32(&radius_bottom)?,
                    steel_to_f32(&height)?,
                    None,
                    steel_to_color(&color)?,
                    DrawCylinderParams {
                        sides: steel_to_usize(&sides)?,
                        draw_mode,
                    },
                );
                Ok(())
            },
        )
        .register_fn(
            "draw-plane",
            |center: SteelVal, size: SteelVal, color: SteelVal| -> Result<()> {
                draw_plane(
                    steel_to_vec3(&center)?,
                    steel_to_vec2(&size)?,
                    None,
                    steel_to_color(&color)?,
                );
                Ok(())
            },
        )
        .register_fn(
            "draw-grid",
            |slices: SteelVal,
             spacing: SteelVal,
             axes_color: SteelVal,
             other_color: SteelVal|
             -> Result<()> {
                draw_grid(
                    steel_to_u32(&slices)?,
                    steel_to_f32(&spacing)?,
                    steel_to_color(&axes_color)?,
                    steel_to_color(&other_color)?,
                );
                Ok(())
            },
        )
        .register_fn(
            "draw-line-3d",
            |start: SteelVal, end: SteelVal, color: SteelVal| -> Result<()> {
                draw_line_3d(
                    steel_to_vec3(&start)?,
                    steel_to_vec3(&end)?,
                    steel_to_color(&color)?,
                );
                Ok(())
            },
        )
        .register_fn(
            "draw-cube-textured",
            |pos: SteelVal, size: SteelVal, tex: SteelVal, color: SteelVal| -> Result<()> {
                let p = steel_to_vec3(&pos)?;
                let s = steel_to_vec3(&size)?;
                let c = steel_to_color(&color)?;
                if let Some(id) = steel_to_optional_texture_id(&tex)? {
                    assets::with_texture(id, |t| draw_cube(p, s, Some(t), c)).ok_or_else(|| {
                        steel::SteelErr::new(
                            steel::rerrs::ErrorKind::Generic,
                            format!("draw-cube-textured: invalid texture handle #{id}"),
                        )
                    })?;
                } else {
                    draw_cube(p, s, None, c);
                }
                Ok(())
            },
        )
        .register_fn(
            "draw-sphere-textured",
            |center: SteelVal, radius: SteelVal, tex: SteelVal, color: SteelVal| -> Result<()> {
                let p = steel_to_vec3(&center)?;
                let r = steel_to_f32(&radius)?;
                let c = steel_to_color(&color)?;
                if let Some(id) = steel_to_optional_texture_id(&tex)? {
                    assets::with_texture(id, |t| draw_sphere(p, r, Some(t), c)).ok_or_else(
                        || {
                            steel::SteelErr::new(
                                steel::rerrs::ErrorKind::Generic,
                                format!("draw-sphere-textured: invalid texture handle #{id}"),
                            )
                        },
                    )?;
                } else {
                    draw_sphere(p, r, None, c);
                }
                Ok(())
            },
        )
        .register_fn(
            "draw-cylinder-textured",
            |pos: SteelVal,
             r_top: SteelVal,
             r_bot: SteelVal,
             height: SteelVal,
             tex: SteelVal,
             color: SteelVal|
             -> Result<()> {
                let p = steel_to_vec3(&pos)?;
                let rt = steel_to_f32(&r_top)?;
                let rb = steel_to_f32(&r_bot)?;
                let h = steel_to_f32(&height)?;
                let c = steel_to_color(&color)?;
                if let Some(id) = steel_to_optional_texture_id(&tex)? {
                    assets::with_texture(id, |t| draw_cylinder(p, rt, rb, h, Some(t), c))
                        .ok_or_else(|| {
                            steel::SteelErr::new(
                                steel::rerrs::ErrorKind::Generic,
                                format!("draw-cylinder-textured: invalid texture handle #{id}"),
                            )
                        })?;
                } else {
                    draw_cylinder(p, rt, rb, h, None, c);
                }
                Ok(())
            },
        )
        .register_fn(
            "draw-plane-textured",
            |center: SteelVal, size: SteelVal, tex: SteelVal, color: SteelVal| -> Result<()> {
                let p = steel_to_vec3(&center)?;
                let s = steel_to_vec2(&size)?;
                let c = steel_to_color(&color)?;
                if let Some(id) = steel_to_optional_texture_id(&tex)? {
                    assets::with_texture(id, |t| draw_plane(p, s, Some(t), c)).ok_or_else(
                        || {
                            steel::SteelErr::new(
                                steel::rerrs::ErrorKind::Generic,
                                format!("draw-plane-textured: invalid texture handle #{id}"),
                            )
                        },
                    )?;
                } else {
                    draw_plane(p, s, None, c);
                }
                Ok(())
            },
        )
        .register_fn(
            "draw-cone",
            |pos: SteelVal,
             radius: SteelVal,
             height: SteelVal,
             sides: SteelVal,
             color: SteelVal|
             -> Result<()> {
                draw_cylinder_ex(
                    steel_to_vec3(&pos)?,
                    0.0,
                    steel_to_f32(&radius)?,
                    steel_to_f32(&height)?,
                    None,
                    steel_to_color(&color)?,
                    DrawCylinderParams {
                        sides: steel_to_usize(&sides)?.max(3),
                        draw_mode: DrawMode::Triangles,
                    },
                );
                Ok(())
            },
        )
        .register_fn(
            "draw-cone-wires",
            |pos: SteelVal,
             radius: SteelVal,
             height: SteelVal,
             sides: SteelVal,
             color: SteelVal|
             -> Result<()> {
                draw_cylinder_ex(
                    steel_to_vec3(&pos)?,
                    0.0,
                    steel_to_f32(&radius)?,
                    steel_to_f32(&height)?,
                    None,
                    steel_to_color(&color)?,
                    DrawCylinderParams {
                        sides: steel_to_usize(&sides)?.max(3),
                        draw_mode: DrawMode::Lines,
                    },
                );
                Ok(())
            },
        )
        .register_fn(
            "draw-grid-ex",
            |slices: SteelVal,
             spacing: SteelVal,
             axes_color: SteelVal,
             other_color: SteelVal,
             center: SteelVal,
             euler_rad: SteelVal|
             -> Result<()> {
                let e = steel_to_vec3(&euler_rad)?;
                let rot = Quat::from_euler(macroquad::math::EulerRot::XYZ, e.x, e.y, e.z);
                draw_grid_ex(
                    steel_to_u32(&slices)?,
                    steel_to_f32(&spacing)?,
                    steel_to_color(&axes_color)?,
                    steel_to_color(&other_color)?,
                    steel_to_vec3(&center)?,
                    rot,
                );
                Ok(())
            },
        )
        .register_fn(
            "draw-affine-parallelogram",
            |offset: SteelVal,
             e1: SteelVal,
             e2: SteelVal,
             tex: SteelVal,
             color: SteelVal|
             -> Result<()> {
                let o = steel_to_vec3(&offset)?;
                let a = steel_to_vec3(&e1)?;
                let b = steel_to_vec3(&e2)?;
                let c = steel_to_color(&color)?;
                if let Some(id) = steel_to_optional_texture_id(&tex)? {
                    assets::with_texture(id, |t| draw_affine_parallelogram(o, a, b, Some(t), c))
                        .ok_or_else(|| {
                            steel::SteelErr::new(
                                steel::rerrs::ErrorKind::Generic,
                                format!("draw-affine-parallelogram: invalid texture handle #{id}"),
                            )
                        })?;
                } else {
                    draw_affine_parallelogram(o, a, b, None, c);
                }
                Ok(())
            },
        )
        .register_fn(
            "draw-affine-parallelepiped",
            |offset: SteelVal,
             e1: SteelVal,
             e2: SteelVal,
             e3: SteelVal,
             tex: SteelVal,
             color: SteelVal|
             -> Result<()> {
                let o = steel_to_vec3(&offset)?;
                let a = steel_to_vec3(&e1)?;
                let b = steel_to_vec3(&e2)?;
                let d = steel_to_vec3(&e3)?;
                let c = steel_to_color(&color)?;
                if let Some(id) = steel_to_optional_texture_id(&tex)? {
                    assets::with_texture(id, |t| {
                        draw_affine_parallelepiped(o, a, b, d, Some(t), c)
                    })
                    .ok_or_else(|| {
                        steel::SteelErr::new(
                            steel::rerrs::ErrorKind::Generic,
                            format!("draw-affine-parallelepiped: invalid texture handle #{id}"),
                        )
                    })?;
                } else {
                    draw_affine_parallelepiped(o, a, b, d, None, c);
                }
                Ok(())
            },
        );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_models3d_registration() {
        let mut module = BuiltInModule::new("macroquad");
        register(&mut module);
        let names = module.names();
        for expected in [
            "draw-cube",
            "draw-cube-wires",
            "draw-cube-textured",
            "draw-sphere",
            "draw-sphere-wires",
            "draw-sphere-ex",
            "draw-sphere-textured",
            "draw-cylinder",
            "draw-cylinder-wires",
            "draw-cylinder-ex",
            "draw-cylinder-textured",
            "draw-cone",
            "draw-cone-wires",
            "draw-plane",
            "draw-plane-textured",
            "draw-grid",
            "draw-grid-ex",
            "draw-affine-parallelogram",
            "draw-affine-parallelepiped",
            "draw-line-3d",
        ] {
            assert!(
                names.contains(&expected.to_string()),
                "missing 3D primitive fn: {expected}"
            );
        }
    }
}
