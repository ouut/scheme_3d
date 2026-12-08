use macroquad::color::Color;
use macroquad::math::{Vec2, Vec3, Vec4};
use macroquad::models::{draw_mesh, Mesh, Vertex};
use macroquad::texture::Texture2D;
use steel::rvals::{FromSteelVal, IntoSteelVal, Result, SteelVal};
use steel::steel_vm::builtin::BuiltInModule;
use steel::steel_vm::register_fn::RegisterFn;
use steel::stop;

use crate::runtime::assets;
use crate::types::{
    sequence_elements, steel_to_color, steel_to_f32, steel_to_i64, steel_to_symbol_or_str,
    steel_to_usize, steel_to_vec2, steel_to_vec3, MqMesh, MqTexture,
};

fn color_to_u8_array(c: Color) -> [u8; 4] {
    [
        (c.r.clamp(0.0, 1.0) * 255.0).round() as u8,
        (c.g.clamp(0.0, 1.0) * 255.0).round() as u8,
        (c.b.clamp(0.0, 1.0) * 255.0).round() as u8,
        (c.a.clamp(0.0, 1.0) * 255.0).round() as u8,
    ]
}

fn resolve_optional_texture(val: &SteelVal) -> Result<Option<Texture2D>> {
    match val {
        SteelVal::BoolV(false) | SteelVal::Void => Ok(None),
        other => {
            let handle = MqTexture::from_steelval(other)?;
            let tex = assets::with_texture(handle.0, Clone::clone).ok_or_else(|| {
                steel::SteelErr::new(
                    steel::rerrs::ErrorKind::Generic,
                    format!("invalid or unloaded texture handle #{}", handle.0),
                )
            })?;
            Ok(Some(tex))
        }
    }
}

fn resolve_obj_index(idx: i64, len: usize) -> Option<usize> {
    if idx > 0 {
        let i = (idx - 1) as usize;
        (i < len).then_some(i)
    } else if idx < 0 {
        let i = len as i64 + idx;
        (i >= 0 && (i as usize) < len).then_some(i as usize)
    } else {
        None
    }
}

/// Parses a Wavefront `.obj` string into a Macroquad `Mesh`.
/// Supports `v`, `vt`, `vn`, `f` (triangles and n-gon fan triangulation), negative indices,
/// and computes flat face normals automatically when `vn` is omitted.
pub fn parse_obj_mesh(
    obj_text: &str,
    texture: Option<Texture2D>,
    color: Color,
) -> std::result::Result<Mesh, String> {
    let mut positions: Vec<Vec3> = Vec::new();
    let mut uvs: Vec<Vec2> = Vec::new();
    let mut normals: Vec<Vec3> = Vec::new();
    let mut vertices: Vec<Vertex> = Vec::new();
    let mut indices: Vec<u16> = Vec::new();
    let col_bytes = color_to_u8_array(color);

    for (line_no, raw_line) in obj_text.lines().enumerate() {
        let line = raw_line.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        let mut parts = line.split_whitespace();
        let Some(tag) = parts.next() else {
            continue;
        };

        match tag {
            "v" => {
                let coords: Vec<f32> = parts.take(3).filter_map(|s| s.parse().ok()).collect();
                if coords.len() < 3 {
                    return Err(format!("OBJ line {}: invalid vertex position", line_no + 1));
                }
                positions.push(Vec3::new(coords[0], coords[1], coords[2]));
            }
            "vt" => {
                let coords: Vec<f32> = parts.take(2).filter_map(|s| s.parse().ok()).collect();
                if coords.len() >= 2 {
                    uvs.push(Vec2::new(coords[0], 1.0 - coords[1]));
                }
            }
            "vn" => {
                let coords: Vec<f32> = parts.take(3).filter_map(|s| s.parse().ok()).collect();
                if coords.len() >= 3 {
                    normals.push(Vec3::new(coords[0], coords[1], coords[2]).normalize_or_zero());
                }
            }
            "f" => {
                let mut face_verts: Vec<(Vec3, Vec2, Option<Vec3>)> = Vec::new();
                for token in parts {
                    let mut segs = token.split('/');
                    let v_idx: i64 = segs
                        .next()
                        .and_then(|s| s.parse().ok())
                        .ok_or_else(|| {
                            format!("OBJ line {}: invalid face vertex '{}'", line_no + 1, token)
                        })?;
                    let vt_idx: Option<i64> = segs.next().filter(|s| !s.is_empty()).and_then(|s| s.parse().ok());
                    let vn_idx: Option<i64> = segs.next().filter(|s| !s.is_empty()).and_then(|s| s.parse().ok());

                    let pos = resolve_obj_index(v_idx, positions.len())
                        .map(|i| positions[i])
                        .ok_or_else(|| {
                            format!("OBJ line {}: vertex index {} out of range", line_no + 1, v_idx)
                        })?;
                    let uv = vt_idx
                        .and_then(|i| resolve_obj_index(i, uvs.len()))
                        .map(|i| uvs[i])
                        .unwrap_or(Vec2::ZERO);
                    let norm = vn_idx
                        .and_then(|i| resolve_obj_index(i, normals.len()))
                        .map(|i| normals[i]);
                    face_verts.push((pos, uv, norm));
                }

                if face_verts.len() < 3 {
                    continue;
                }

                // Fan-triangulate polygon faces
                for i in 1..(face_verts.len() - 1) {
                    if vertices.len() + 3 > u16::MAX as usize {
                        return Err("OBJ mesh exceeds 65535 vertex limit for u16 indices".to_string());
                    }
                    let (p0, uv0, n0) = face_verts[0];
                    let (p1, uv1, n1) = face_verts[i];
                    let (p2, uv2, n2) = face_verts[i + 1];

                    let face_n = (p1 - p0).cross(p2 - p0).normalize_or_zero();
                    let base = vertices.len() as u16;
                    for (p, uv, n_opt) in [(p0, uv0, n0), (p1, uv1, n1), (p2, uv2, n2)] {
                        let n = n_opt.unwrap_or(face_n);
                        vertices.push(Vertex {
                            position: p,
                            uv,
                            color: col_bytes,
                            normal: Vec4::new(n.x, n.y, n.z, 0.0),
                        });
                    }
                    indices.push(base);
                    indices.push(base + 1);
                    indices.push(base + 2);
                }
            }
            _ => {}
        }
    }

    Ok(Mesh {
        vertices,
        indices,
        texture,
    })
}

/// Procedurally builds a smooth-shaded torus `Mesh` with UVs and normals.
pub fn build_torus_mesh(
    major_r: f32,
    minor_r: f32,
    major_segs: usize,
    minor_segs: usize,
    color: Color,
) -> Mesh {
    let maj = major_segs.max(3);
    let min = minor_segs.max(3);
    let col = color_to_u8_array(color);
    let mut vertices = Vec::with_capacity((maj + 1) * (min + 1));
    let mut indices = Vec::with_capacity(maj * min * 6);

    for i in 0..=maj {
        let u = i as f32 / maj as f32;
        let theta = u * std::f32::consts::TAU;
        let (sin_t, cos_t) = theta.sin_cos();

        for j in 0..=min {
            let v = j as f32 / min as f32;
            let phi = v * std::f32::consts::TAU;
            let (sin_p, cos_p) = phi.sin_cos();

            let r = major_r + minor_r * cos_p;
            let pos = Vec3::new(r * cos_t, minor_r * sin_p, r * sin_t);
            let n = Vec3::new(cos_p * cos_t, sin_p, cos_p * sin_t).normalize_or_zero();

            vertices.push(Vertex {
                position: pos,
                uv: Vec2::new(u, v),
                color: col,
                normal: Vec4::new(n.x, n.y, n.z, 0.0),
            });
        }
    }

    let stride = (min + 1) as u16;
    for i in 0..maj {
        for j in 0..min {
            let a = (i as u16) * stride + (j as u16);
            let b = ((i + 1) as u16) * stride + (j as u16);
            let c = ((i + 1) as u16) * stride + ((j + 1) as u16);
            let d = (i as u16) * stride + ((j + 1) as u16);
            indices.extend_from_slice(&[a, b, c, a, c, d]);
        }
    }

    Mesh {
        vertices,
        indices,
        texture: None,
    }
}

/// Procedurally builds a terrain heightmap `Mesh` centered at X=0, Z=0 with smooth normals.
pub fn build_heightmap_mesh(
    cols: usize,
    rows: usize,
    spacing: f32,
    heights: &[f32],
    color: Color,
) -> std::result::Result<Mesh, String> {
    if cols < 2 || rows < 2 {
        return Err("make-heightmap-mesh: cols and rows must be >= 2".to_string());
    }
    let expected = cols * rows;
    if heights.len() != expected {
        return Err(format!(
            "make-heightmap-mesh: expected {} height values for {}x{} grid, got {}",
            expected,
            cols,
            rows,
            heights.len()
        ));
    }

    let col = color_to_u8_array(color);
    let half_w = (cols - 1) as f32 * spacing * 0.5;
    let half_d = (rows - 1) as f32 * spacing * 0.5;

    let h_at = |x: usize, z: usize| heights[z * cols + x];
    let mut vertices = Vec::with_capacity(expected);
    for z in 0..rows {
        for x in 0..cols {
            let h = h_at(x, z);
            let hl = h_at(x.saturating_sub(1), z);
            let hr = h_at((x + 1).min(cols - 1), z);
            let hd = h_at(x, z.saturating_sub(1));
            let hu = h_at(x, (z + 1).min(rows - 1));
            let n = Vec3::new(hl - hr, 2.0 * spacing.max(1e-4), hd - hu).normalize_or_zero();

            vertices.push(Vertex {
                position: Vec3::new(x as f32 * spacing - half_w, h, z as f32 * spacing - half_d),
                uv: Vec2::new(
                    x as f32 / (cols - 1) as f32,
                    z as f32 / (rows - 1) as f32,
                ),
                color: col,
                normal: Vec4::new(n.x, n.y, n.z, 0.0),
            });
        }
    }

    let mut indices = Vec::with_capacity((cols - 1) * (rows - 1) * 6);
    for z in 0..(rows - 1) {
        for x in 0..(cols - 1) {
            let a = (z * cols + x) as u16;
            let b = (z * cols + x + 1) as u16;
            let c = ((z + 1) * cols + x + 1) as u16;
            let d = ((z + 1) * cols + x) as u16;
            indices.extend_from_slice(&[a, d, c, a, c, b]);
        }
    }

    Ok(Mesh {
        vertices,
        indices,
        texture: None,
    })
}

pub fn register(module: &mut BuiltInModule) {
    module
        .register_fn(
            "make-mesh",
            |verts_val: SteelVal, indices_val: SteelVal, tex_val: SteelVal| -> Result<SteelVal> {
                let raw_verts = sequence_elements(&verts_val).ok_or_else(|| {
                    steel::SteelErr::new(
                        steel::rerrs::ErrorKind::TypeMismatch,
                        "make-mesh: expected list/vector of (pos uv normal color) vertices"
                            .to_string(),
                    )
                })?;
                let mut vertices = Vec::with_capacity(raw_verts.len());
                for item in &raw_verts {
                    let fields = sequence_elements(item).ok_or_else(|| {
                        steel::SteelErr::new(
                            steel::rerrs::ErrorKind::TypeMismatch,
                            format!("make-mesh: expected vertex tuple (pos uv normal color), found: {item}"),
                        )
                    })?;
                    if fields.len() != 4 {
                        stop!(
                            ConversionError => "make-mesh: vertex must have 4 elements (pos uv normal color), got {}",
                            fields.len()
                        );
                    }
                    let pos = steel_to_vec3(&fields[0])?;
                    let uv = steel_to_vec2(&fields[1])?;
                    let n = steel_to_vec3(&fields[2])?;
                    let c = steel_to_color(&fields[3])?;
                    vertices.push(Vertex {
                        position: pos,
                        uv,
                        color: color_to_u8_array(c),
                        normal: Vec4::new(n.x, n.y, n.z, 0.0),
                    });
                }

                let raw_indices = sequence_elements(&indices_val).ok_or_else(|| {
                    steel::SteelErr::new(
                        steel::rerrs::ErrorKind::TypeMismatch,
                        "make-mesh: expected list/vector of u16 indices".to_string(),
                    )
                })?;
                let mut indices = Vec::with_capacity(raw_indices.len());
                for idx in &raw_indices {
                    let n = steel_to_i64(idx)?;
                    let i = u16::try_from(n).map_err(|_| {
                        steel::SteelErr::new(
                            steel::rerrs::ErrorKind::ConversionError,
                            format!("make-mesh: index out of u16 range: {n}"),
                        )
                    })?;
                    indices.push(i);
                }

                let texture = resolve_optional_texture(&tex_val)?;
                let id = assets::insert_mesh(Mesh {
                    vertices,
                    indices,
                    texture,
                });
                MqMesh(id).into_steelval()
            },
        )
        .register_fn(
            "parse-obj-string",
            |obj_src: SteelVal, tex_val: SteelVal, color_val: SteelVal| -> Result<SteelVal> {
                let text = steel_to_symbol_or_str(&obj_src)?;
                let texture = resolve_optional_texture(&tex_val)?;
                let color = steel_to_color(&color_val)?;
                let mesh = parse_obj_mesh(&text, texture, color).map_err(|e| {
                    steel::SteelErr::new(steel::rerrs::ErrorKind::Generic, e)
                })?;
                let id = assets::insert_mesh(mesh);
                MqMesh(id).into_steelval()
            },
        )
        .register_fn(
            "load-obj",
            |path: SteelVal, tex_val: SteelVal, color_val: SteelVal| -> Result<SteelVal> {
                let raw = steel_to_symbol_or_str(&path)?;
                let (bytes, _) = assets::read_asset_bytes(&raw).map_err(|e| {
                    steel::SteelErr::new(steel::rerrs::ErrorKind::Io, format!("load-obj: {e}"))
                })?;
                let text = String::from_utf8(bytes).map_err(|e| {
                    steel::SteelErr::new(
                        steel::rerrs::ErrorKind::Generic,
                        format!("load-obj: invalid UTF-8 in {:?}: {e}", raw),
                    )
                })?;
                let texture = resolve_optional_texture(&tex_val)?;
                let color = steel_to_color(&color_val)?;
                let mesh = parse_obj_mesh(&text, texture, color).map_err(|e| {
                    steel::SteelErr::new(steel::rerrs::ErrorKind::Generic, e)
                })?;
                let id = assets::insert_mesh(mesh);
                MqMesh(id).into_steelval()
            },
        )
        .register_fn(
            "make-torus-mesh",
            |major_r: SteelVal,
             minor_r: SteelVal,
             major_segs: SteelVal,
             minor_segs: SteelVal,
             color_val: SteelVal|
             -> Result<SteelVal> {
                let mesh = build_torus_mesh(
                    steel_to_f32(&major_r)?,
                    steel_to_f32(&minor_r)?,
                    steel_to_usize(&major_segs)?,
                    steel_to_usize(&minor_segs)?,
                    steel_to_color(&color_val)?,
                );
                let id = assets::insert_mesh(mesh);
                MqMesh(id).into_steelval()
            },
        )
        .register_fn(
            "make-heightmap-mesh",
            |cols: SteelVal,
             rows: SteelVal,
             spacing: SteelVal,
             heights_val: SteelVal,
             color_val: SteelVal|
             -> Result<SteelVal> {
                let c = steel_to_usize(&cols)?;
                let r = steel_to_usize(&rows)?;
                let sp = steel_to_f32(&spacing)?;
                let elems = sequence_elements(&heights_val).ok_or_else(|| {
                    steel::SteelErr::new(
                        steel::rerrs::ErrorKind::TypeMismatch,
                        "make-heightmap-mesh: expected list/vector of height numbers".to_string(),
                    )
                })?;
                let mut heights = Vec::with_capacity(elems.len());
                for item in &elems {
                    heights.push(steel_to_f32(item)?);
                }
                let mesh = build_heightmap_mesh(c, r, sp, &heights, steel_to_color(&color_val)?)
                    .map_err(|e| steel::SteelErr::new(steel::rerrs::ErrorKind::Generic, e))?;
                let id = assets::insert_mesh(mesh);
                MqMesh(id).into_steelval()
            },
        )
        .register_fn("draw-mesh", |mesh_val: SteelVal| -> Result<()> {
            let handle = MqMesh::from_steelval(&mesh_val)?;
            assets::with_mesh(handle.0, draw_mesh).ok_or_else(|| {
                steel::SteelErr::new(
                    steel::rerrs::ErrorKind::Generic,
                    format!("draw-mesh: invalid or unloaded mesh handle #{}", handle.0),
                )
            })
        })
        .register_fn("mesh-vertex-count", |mesh_val: SteelVal| -> Result<isize> {
            let handle = MqMesh::from_steelval(&mesh_val)?;
            assets::with_mesh(handle.0, |m| m.vertices.len() as isize).ok_or_else(|| {
                steel::SteelErr::new(
                    steel::rerrs::ErrorKind::Generic,
                    format!("mesh-vertex-count: invalid mesh handle #{}", handle.0),
                )
            })
        })
        .register_fn("mesh-index-count", |mesh_val: SteelVal| -> Result<isize> {
            let handle = MqMesh::from_steelval(&mesh_val)?;
            assets::with_mesh(handle.0, |m| m.indices.len() as isize).ok_or_else(|| {
                steel::SteelErr::new(
                    steel::rerrs::ErrorKind::Generic,
                    format!("mesh-index-count: invalid mesh handle #{}", handle.0),
                )
            })
        })
        .register_fn("unload-mesh!", |mesh_val: SteelVal| -> Result<bool> {
            let handle = MqMesh::from_steelval(&mesh_val)?;
            Ok(assets::remove_mesh(handle.0))
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    use macroquad::color::WHITE;

    #[test]
    fn test_parse_obj_quad_and_auto_normals() {
        let obj = r#"
            # Simple quad face
            v 0 0 0
            v 1 0 0
            v 1 1 0
            v 0 1 0
            vt 0 0
            vt 1 0
            vt 1 1
            vt 0 1
            f 1/1 2/2 3/3 4/4
        "#;
        let mesh = parse_obj_mesh(obj, None, WHITE).unwrap();
        assert_eq!(mesh.indices.len(), 6); // 1 quad -> 2 triangles
        assert_eq!(mesh.vertices.len(), 6);
        assert!((mesh.vertices[0].normal.z - 1.0).abs() < 1e-4);
    }

    #[test]
    fn test_procedural_torus_and_heightmap() {
        let torus = build_torus_mesh(2.0, 0.5, 16, 12, WHITE);
        assert_eq!(torus.indices.len(), 16 * 12 * 6);

        let heights = vec![0.0, 0.5, 0.0, 0.5, 1.0, 0.5, 0.0, 0.5, 0.0];
        let terrain = build_heightmap_mesh(3, 3, 1.0, &heights, WHITE).unwrap();
        assert_eq!(terrain.vertices.len(), 9);
        assert_eq!(terrain.indices.len(), 2 * 2 * 6);
    }

    #[test]
    fn test_mesh3d_registration() {
        let mut module = BuiltInModule::new("macroquad");
        register(&mut module);
        let names = module.names();
        for expected in [
            "make-mesh",
            "parse-obj-string",
            "load-obj",
            "make-torus-mesh",
            "make-heightmap-mesh",
            "draw-mesh",
            "mesh-vertex-count",
            "mesh-index-count",
            "unload-mesh!",
        ] {
            assert!(
                names.contains(&expected.to_string()),
                "missing mesh3d fn: {expected}"
            );
        }
    }
}
