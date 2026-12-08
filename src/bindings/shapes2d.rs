use macroquad::math::Vec2;
use macroquad::shapes::{
    draw_arc, draw_circle, draw_circle_lines, draw_ellipse, draw_ellipse_lines, draw_hexagon,
    draw_line, draw_poly, draw_poly_lines, draw_rectangle, draw_rectangle_ex,
    draw_rectangle_lines, draw_rectangle_lines_ex, draw_triangle, draw_triangle_lines,
    DrawRectangleParams,
};
use macroquad::window::clear_background;
use steel::rvals::{Result, SteelVal};
use steel::steel_vm::builtin::BuiltInModule;
use steel::steel_vm::register_fn::RegisterFn;

use crate::types::{
    steel_to_bool, steel_to_color, steel_to_f32, steel_to_u8, steel_to_usize, steel_to_vec2,
    steel_to_vec2_list,
};

fn cross_2d(a: Vec2, b: Vec2, c: Vec2) -> f32 {
    (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x)
}

fn signed_area(points: &[Vec2]) -> f32 {
    let n = points.len();
    if n < 3 {
        return 0.0;
    }
    let mut sum = 0.0;
    for i in 0..n {
        let a = points[i];
        let b = points[(i + 1) % n];
        sum += a.x * b.y - b.x * a.y;
    }
    sum * 0.5
}

fn point_in_triangle_inclusive(p: Vec2, a: Vec2, b: Vec2, c: Vec2) -> bool {
    let c1 = cross_2d(a, b, p);
    let c2 = cross_2d(b, c, p);
    let c3 = cross_2d(c, a, p);
    let has_neg = (c1 < 0.0) || (c2 < 0.0) || (c3 < 0.0);
    let has_pos = (c1 > 0.0) || (c2 > 0.0) || (c3 > 0.0);
    !(has_neg && has_pos)
}

/// Ear-clipping triangulation for arbitrary simple 2D polygons (both convex and concave).
/// Returns triangle index triples referencing `points`.
pub fn triangulate_polygon(points: &[Vec2]) -> Vec<[usize; 3]> {
    let n = points.len();
    if n < 3 {
        return Vec::new();
    }
    if n == 3 {
        return vec![[0, 1, 2]];
    }

    let ccw = signed_area(points) >= 0.0;
    let mut indices: Vec<usize> = (0..n).collect();
    let mut triangles = Vec::with_capacity(n - 2);
    let mut guard = n * n;

    while indices.len() > 3 && guard > 0 {
        guard -= 1;
        let len = indices.len();
        let mut ear_found = false;

        for i in 0..len {
            let prev = indices[(i + len - 1) % len];
            let curr = indices[i];
            let next = indices[(i + 1) % len];

            let a = points[prev];
            let b = points[curr];
            let c = points[next];

            let winding = cross_2d(a, b, c);
            let is_convex = if ccw {
                winding > 1e-6
            } else {
                winding < -1e-6
            };
            if !is_convex {
                continue;
            }

            let mut contains_other = false;
            for &idx in &indices {
                if idx == prev || idx == curr || idx == next {
                    continue;
                }
                if point_in_triangle_inclusive(points[idx], a, b, c) {
                    contains_other = true;
                    break;
                }
            }

            if !contains_other {
                triangles.push([prev, curr, next]);
                indices.remove(i);
                ear_found = true;
                break;
            }
        }

        if !ear_found {
            // Degenerate/collinear fallback: fan the remaining vertices so we never hang
            for i in 1..(indices.len() - 1) {
                triangles.push([indices[0], indices[i], indices[i + 1]]);
            }
            return triangles;
        }
    }

    if indices.len() == 3 {
        triangles.push([indices[0], indices[1], indices[2]]);
    }

    triangles
}

/// Generates perimeter vertices for a rounded rectangle.
pub fn rounded_rect_points(
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    radius: f32,
    segments: usize,
) -> Vec<Vec2> {
    if w <= 0.0 || h <= 0.0 {
        return Vec::new();
    }
    let r = radius.max(0.0).min(w * 0.5).min(h * 0.5);
    let segs = segments.max(1);

    if r <= 1e-4 {
        return vec![
            Vec2::new(x, y),
            Vec2::new(x + w, y),
            Vec2::new(x + w, y + h),
            Vec2::new(x, y + h),
        ];
    }

    let corners = [
        (Vec2::new(x + w - r, y + r), -std::f32::consts::FRAC_PI_2, 0.0),
        (
            Vec2::new(x + w - r, y + h - r),
            0.0,
            std::f32::consts::FRAC_PI_2,
        ),
        (
            Vec2::new(x + r, y + h - r),
            std::f32::consts::FRAC_PI_2,
            std::f32::consts::PI,
        ),
        (
            Vec2::new(x + r, y + r),
            std::f32::consts::PI,
            std::f32::consts::PI + std::f32::consts::FRAC_PI_2,
        ),
    ];

    let mut pts = Vec::with_capacity(corners.len() * (segs + 1));
    for (center, start, end) in corners {
        for i in 0..=segs {
            let t = i as f32 / segs as f32;
            let angle = start + (end - start) * t;
            pts.push(Vec2::new(
                center.x + r * angle.cos(),
                center.y + r * angle.sin(),
            ));
        }
    }
    pts
}

/// Evaluates points along a quadratic Bezier curve.
pub fn sample_bezier_quad(p0: Vec2, p1: Vec2, p2: Vec2, segments: usize) -> Vec<Vec2> {
    let segs = segments.max(1);
    let mut pts = Vec::with_capacity(segs + 1);
    for i in 0..=segs {
        let t = i as f32 / segs as f32;
        let u = 1.0 - t;
        let p = p0 * (u * u) + p1 * (2.0 * u * t) + p2 * (t * t);
        pts.push(p);
    }
    pts
}

/// Evaluates points along a cubic Bezier curve.
pub fn sample_bezier_cubic(p0: Vec2, p1: Vec2, p2: Vec2, p3: Vec2, segments: usize) -> Vec<Vec2> {
    let segs = segments.max(1);
    let mut pts = Vec::with_capacity(segs + 1);
    for i in 0..=segs {
        let t = i as f32 / segs as f32;
        let u = 1.0 - t;
        let p = p0 * (u * u * u)
            + p1 * (3.0 * u * u * t)
            + p2 * (3.0 * u * t * t)
            + p3 * (t * t * t);
        pts.push(p);
    }
    pts
}

fn draw_polyline_points(points: &[Vec2], thickness: f32, color: macroquad::color::Color, closed: bool) {
    if points.len() < 2 {
        return;
    }
    for pair in points.windows(2) {
        draw_line(pair[0].x, pair[0].y, pair[1].x, pair[1].y, thickness, color);
    }
    if closed && points.len() >= 3 {
        let first = points[0];
        let last = points[points.len() - 1];
        draw_line(last.x, last.y, first.x, first.y, thickness, color);
    }
}

pub fn register(module: &mut BuiltInModule) {
    module
        .register_fn("clear-background", |color: SteelVal| -> Result<()> {
            clear_background(steel_to_color(&color)?);
            Ok(())
        })
        .register_fn(
            "draw-line",
            |x1: SteelVal,
             y1: SteelVal,
             x2: SteelVal,
             y2: SteelVal,
             thickness: SteelVal,
             color: SteelVal|
             -> Result<()> {
                draw_line(
                    steel_to_f32(&x1)?,
                    steel_to_f32(&y1)?,
                    steel_to_f32(&x2)?,
                    steel_to_f32(&y2)?,
                    steel_to_f32(&thickness)?,
                    steel_to_color(&color)?,
                );
                Ok(())
            },
        )
        .register_fn(
            "draw-rectangle",
            |x: SteelVal, y: SteelVal, w: SteelVal, h: SteelVal, color: SteelVal| -> Result<()> {
                draw_rectangle(
                    steel_to_f32(&x)?,
                    steel_to_f32(&y)?,
                    steel_to_f32(&w)?,
                    steel_to_f32(&h)?,
                    steel_to_color(&color)?,
                );
                Ok(())
            },
        )
        .register_fn(
            "draw-rectangle-ex",
            |x: SteelVal,
             y: SteelVal,
             w: SteelVal,
             h: SteelVal,
             offset: SteelVal,
             rotation: SteelVal,
             color: SteelVal|
             -> Result<()> {
                let params = DrawRectangleParams {
                    offset: steel_to_vec2(&offset)?,
                    rotation: steel_to_f32(&rotation)?,
                    color: steel_to_color(&color)?,
                };
                draw_rectangle_ex(
                    steel_to_f32(&x)?,
                    steel_to_f32(&y)?,
                    steel_to_f32(&w)?,
                    steel_to_f32(&h)?,
                    params,
                );
                Ok(())
            },
        )
        .register_fn(
            "draw-rectangle-lines",
            |x: SteelVal,
             y: SteelVal,
             w: SteelVal,
             h: SteelVal,
             thickness: SteelVal,
             color: SteelVal|
             -> Result<()> {
                draw_rectangle_lines(
                    steel_to_f32(&x)?,
                    steel_to_f32(&y)?,
                    steel_to_f32(&w)?,
                    steel_to_f32(&h)?,
                    steel_to_f32(&thickness)?,
                    steel_to_color(&color)?,
                );
                Ok(())
            },
        )
        .register_fn(
            "draw-rectangle-lines-ex",
            |x: SteelVal,
             y: SteelVal,
             w: SteelVal,
             h: SteelVal,
             thickness: SteelVal,
             offset: SteelVal,
             rotation: SteelVal,
             color: SteelVal|
             -> Result<()> {
                let params = DrawRectangleParams {
                    offset: steel_to_vec2(&offset)?,
                    rotation: steel_to_f32(&rotation)?,
                    color: steel_to_color(&color)?,
                };
                draw_rectangle_lines_ex(
                    steel_to_f32(&x)?,
                    steel_to_f32(&y)?,
                    steel_to_f32(&w)?,
                    steel_to_f32(&h)?,
                    steel_to_f32(&thickness)?,
                    params,
                );
                Ok(())
            },
        )
        .register_fn(
            "draw-hexagon",
            |x: SteelVal,
             y: SteelVal,
             size: SteelVal,
             border: SteelVal,
             vertical: SteelVal,
             border_color: SteelVal,
             fill_color: SteelVal|
             -> Result<()> {
                draw_hexagon(
                    steel_to_f32(&x)?,
                    steel_to_f32(&y)?,
                    steel_to_f32(&size)?,
                    steel_to_f32(&border)?,
                    steel_to_bool(&vertical)?,
                    steel_to_color(&border_color)?,
                    steel_to_color(&fill_color)?,
                );
                Ok(())
            },
        )
        .register_fn(
            "draw-circle",
            |x: SteelVal, y: SteelVal, r: SteelVal, color: SteelVal| -> Result<()> {
                draw_circle(
                    steel_to_f32(&x)?,
                    steel_to_f32(&y)?,
                    steel_to_f32(&r)?,
                    steel_to_color(&color)?,
                );
                Ok(())
            },
        )
        .register_fn(
            "draw-circle-lines",
            |x: SteelVal,
             y: SteelVal,
             r: SteelVal,
             thickness: SteelVal,
             color: SteelVal|
             -> Result<()> {
                draw_circle_lines(
                    steel_to_f32(&x)?,
                    steel_to_f32(&y)?,
                    steel_to_f32(&r)?,
                    steel_to_f32(&thickness)?,
                    steel_to_color(&color)?,
                );
                Ok(())
            },
        )
        .register_fn(
            "draw-triangle",
            |v1: SteelVal, v2: SteelVal, v3: SteelVal, color: SteelVal| -> Result<()> {
                draw_triangle(
                    steel_to_vec2(&v1)?,
                    steel_to_vec2(&v2)?,
                    steel_to_vec2(&v3)?,
                    steel_to_color(&color)?,
                );
                Ok(())
            },
        )
        .register_fn(
            "draw-triangle-lines",
            |v1: SteelVal,
             v2: SteelVal,
             v3: SteelVal,
             thickness: SteelVal,
             color: SteelVal|
             -> Result<()> {
                draw_triangle_lines(
                    steel_to_vec2(&v1)?,
                    steel_to_vec2(&v2)?,
                    steel_to_vec2(&v3)?,
                    steel_to_f32(&thickness)?,
                    steel_to_color(&color)?,
                );
                Ok(())
            },
        )
        .register_fn(
            "draw-poly",
            |x: SteelVal,
             y: SteelVal,
             sides: SteelVal,
             radius: SteelVal,
             rotation: SteelVal,
             color: SteelVal|
             -> Result<()> {
                draw_poly(
                    steel_to_f32(&x)?,
                    steel_to_f32(&y)?,
                    steel_to_u8(&sides)?,
                    steel_to_f32(&radius)?,
                    steel_to_f32(&rotation)?,
                    steel_to_color(&color)?,
                );
                Ok(())
            },
        )
        .register_fn(
            "draw-poly-lines",
            |x: SteelVal,
             y: SteelVal,
             sides: SteelVal,
             radius: SteelVal,
             rotation: SteelVal,
             thickness: SteelVal,
             color: SteelVal|
             -> Result<()> {
                draw_poly_lines(
                    steel_to_f32(&x)?,
                    steel_to_f32(&y)?,
                    steel_to_u8(&sides)?,
                    steel_to_f32(&radius)?,
                    steel_to_f32(&rotation)?,
                    steel_to_f32(&thickness)?,
                    steel_to_color(&color)?,
                );
                Ok(())
            },
        )
        .register_fn(
            "draw-ellipse",
            |x: SteelVal,
             y: SteelVal,
             w: SteelVal,
             h: SteelVal,
             rotation: SteelVal,
             color: SteelVal|
             -> Result<()> {
                draw_ellipse(
                    steel_to_f32(&x)?,
                    steel_to_f32(&y)?,
                    steel_to_f32(&w)?,
                    steel_to_f32(&h)?,
                    steel_to_f32(&rotation)?,
                    steel_to_color(&color)?,
                );
                Ok(())
            },
        )
        .register_fn(
            "draw-ellipse-lines",
            |x: SteelVal,
             y: SteelVal,
             w: SteelVal,
             h: SteelVal,
             rotation: SteelVal,
             thickness: SteelVal,
             color: SteelVal|
             -> Result<()> {
                draw_ellipse_lines(
                    steel_to_f32(&x)?,
                    steel_to_f32(&y)?,
                    steel_to_f32(&w)?,
                    steel_to_f32(&h)?,
                    steel_to_f32(&rotation)?,
                    steel_to_f32(&thickness)?,
                    steel_to_color(&color)?,
                );
                Ok(())
            },
        )
        .register_fn(
            "draw-arc",
            |x: SteelVal,
             y: SteelVal,
             sides: SteelVal,
             radius: SteelVal,
             rotation: SteelVal,
             thickness: SteelVal,
             arc: SteelVal,
             color: SteelVal|
             -> Result<()> {
                draw_arc(
                    steel_to_f32(&x)?,
                    steel_to_f32(&y)?,
                    steel_to_u8(&sides)?,
                    steel_to_f32(&radius)?,
                    steel_to_f32(&rotation)?,
                    steel_to_f32(&thickness)?,
                    steel_to_f32(&arc)?,
                    steel_to_color(&color)?,
                );
                Ok(())
            },
        )
        .register_fn(
            "draw-polyline",
            |points: SteelVal, thickness: SteelVal, color: SteelVal| -> Result<()> {
                let pts = steel_to_vec2_list(&points)?;
                let t = steel_to_f32(&thickness)?;
                let c = steel_to_color(&color)?;
                draw_polyline_points(&pts, t, c, false);
                Ok(())
            },
        )
        .register_fn(
            "draw-polygon-lines",
            |points: SteelVal, thickness: SteelVal, color: SteelVal| -> Result<()> {
                let pts = steel_to_vec2_list(&points)?;
                let t = steel_to_f32(&thickness)?;
                let c = steel_to_color(&color)?;
                draw_polyline_points(&pts, t, c, true);
                Ok(())
            },
        )
        .register_fn(
            "draw-polygon",
            |points: SteelVal, color: SteelVal| -> Result<()> {
                let pts = steel_to_vec2_list(&points)?;
                let c = steel_to_color(&color)?;
                for [i0, i1, i2] in triangulate_polygon(&pts) {
                    draw_triangle(pts[i0], pts[i1], pts[i2], c);
                }
                Ok(())
            },
        )
        .register_fn(
            "draw-rounded-rectangle",
            |x: SteelVal,
             y: SteelVal,
             w: SteelVal,
             h: SteelVal,
             radius: SteelVal,
             segments: SteelVal,
             color: SteelVal|
             -> Result<()> {
                let x = steel_to_f32(&x)?;
                let y = steel_to_f32(&y)?;
                let w = steel_to_f32(&w)?;
                let h = steel_to_f32(&h)?;
                let r = steel_to_f32(&radius)?;
                let segs = steel_to_usize(&segments)?;
                let c = steel_to_color(&color)?;
                let pts = rounded_rect_points(x, y, w, h, r, segs);
                if pts.len() >= 3 {
                    let center = Vec2::new(x + w * 0.5, y + h * 0.5);
                    for i in 0..pts.len() {
                        let next = (i + 1) % pts.len();
                        draw_triangle(center, pts[i], pts[next], c);
                    }
                }
                Ok(())
            },
        )
        .register_fn(
            "draw-rounded-rectangle-lines",
            |x: SteelVal,
             y: SteelVal,
             w: SteelVal,
             h: SteelVal,
             radius: SteelVal,
             thickness: SteelVal,
             segments: SteelVal,
             color: SteelVal|
             -> Result<()> {
                let pts = rounded_rect_points(
                    steel_to_f32(&x)?,
                    steel_to_f32(&y)?,
                    steel_to_f32(&w)?,
                    steel_to_f32(&h)?,
                    steel_to_f32(&radius)?,
                    steel_to_usize(&segments)?,
                );
                let t = steel_to_f32(&thickness)?;
                let c = steel_to_color(&color)?;
                draw_polyline_points(&pts, t, c, true);
                Ok(())
            },
        )
        .register_fn(
            "draw-sector",
            |x: SteelVal,
             y: SteelVal,
             radius: SteelVal,
             start_deg: SteelVal,
             end_deg: SteelVal,
             segments: SteelVal,
             color: SteelVal|
             -> Result<()> {
                let cx = steel_to_f32(&x)?;
                let cy = steel_to_f32(&y)?;
                let r = steel_to_f32(&radius)?;
                let start = steel_to_f32(&start_deg)?.to_radians();
                let end = steel_to_f32(&end_deg)?.to_radians();
                let segs = steel_to_usize(&segments)?.max(1);
                let c = steel_to_color(&color)?;

                let center = Vec2::new(cx, cy);
                for i in 0..segs {
                    let t0 = i as f32 / segs as f32;
                    let t1 = (i + 1) as f32 / segs as f32;
                    let a0 = start + (end - start) * t0;
                    let a1 = start + (end - start) * t1;
                    let p0 = Vec2::new(cx + r * a0.cos(), cy + r * a0.sin());
                    let p1 = Vec2::new(cx + r * a1.cos(), cy + r * a1.sin());
                    draw_triangle(center, p0, p1, c);
                }
                Ok(())
            },
        )
        .register_fn(
            "draw-ring",
            |x: SteelVal,
             y: SteelVal,
             inner_r: SteelVal,
             outer_r: SteelVal,
             start_deg: SteelVal,
             end_deg: SteelVal,
             segments: SteelVal,
             color: SteelVal|
             -> Result<()> {
                let cx = steel_to_f32(&x)?;
                let cy = steel_to_f32(&y)?;
                let ir = steel_to_f32(&inner_r)?.max(0.0);
                let or = steel_to_f32(&outer_r)?.max(ir);
                let start = steel_to_f32(&start_deg)?.to_radians();
                let end = steel_to_f32(&end_deg)?.to_radians();
                let segs = steel_to_usize(&segments)?.max(1);
                let c = steel_to_color(&color)?;

                for i in 0..segs {
                    let t0 = i as f32 / segs as f32;
                    let t1 = (i + 1) as f32 / segs as f32;
                    let a0 = start + (end - start) * t0;
                    let a1 = start + (end - start) * t1;
                    let in0 = Vec2::new(cx + ir * a0.cos(), cy + ir * a0.sin());
                    let out0 = Vec2::new(cx + or * a0.cos(), cy + or * a0.sin());
                    let in1 = Vec2::new(cx + ir * a1.cos(), cy + ir * a1.sin());
                    let out1 = Vec2::new(cx + or * a1.cos(), cy + or * a1.sin());
                    draw_triangle(in0, out0, out1, c);
                    draw_triangle(in0, out1, in1, c);
                }
                Ok(())
            },
        )
        .register_fn(
            "draw-bezier-quad",
            |p0: SteelVal,
             p1: SteelVal,
             p2: SteelVal,
             segments: SteelVal,
             thickness: SteelVal,
             color: SteelVal|
             -> Result<()> {
                let pts = sample_bezier_quad(
                    steel_to_vec2(&p0)?,
                    steel_to_vec2(&p1)?,
                    steel_to_vec2(&p2)?,
                    steel_to_usize(&segments)?,
                );
                draw_polyline_points(&pts, steel_to_f32(&thickness)?, steel_to_color(&color)?, false);
                Ok(())
            },
        )
        .register_fn(
            "draw-bezier-cubic",
            |p0: SteelVal,
             p1: SteelVal,
             p2: SteelVal,
             p3: SteelVal,
             segments: SteelVal,
             thickness: SteelVal,
             color: SteelVal|
             -> Result<()> {
                let pts = sample_bezier_cubic(
                    steel_to_vec2(&p0)?,
                    steel_to_vec2(&p1)?,
                    steel_to_vec2(&p2)?,
                    steel_to_vec2(&p3)?,
                    steel_to_usize(&segments)?,
                );
                draw_polyline_points(&pts, steel_to_f32(&thickness)?, steel_to_color(&color)?, false);
                Ok(())
            },
        );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_shapes2d_registration() {
        let mut module = BuiltInModule::new("macroquad");
        register(&mut module);
        let names = module.names();
        for expected in [
            "clear-background",
            "draw-line",
            "draw-rectangle",
            "draw-rectangle-ex",
            "draw-rectangle-lines",
            "draw-rectangle-lines-ex",
            "draw-hexagon",
            "draw-circle",
            "draw-circle-lines",
            "draw-triangle",
            "draw-triangle-lines",
            "draw-poly",
            "draw-poly-lines",
            "draw-ellipse",
            "draw-ellipse-lines",
            "draw-arc",
            "draw-polyline",
            "draw-polygon",
            "draw-polygon-lines",
            "draw-rounded-rectangle",
            "draw-rounded-rectangle-lines",
            "draw-sector",
            "draw-ring",
            "draw-bezier-quad",
            "draw-bezier-cubic",
        ] {
            assert!(
                names.contains(&expected.to_string()),
                "missing 2D shape fn: {expected}"
            );
        }
    }

    #[test]
    fn test_triangulate_convex_and_concave_polygons() {
        // Square (4 vertices -> 2 triangles)
        let sq = vec![
            Vec2::new(0.0, 0.0),
            Vec2::new(10.0, 0.0),
            Vec2::new(10.0, 10.0),
            Vec2::new(0.0, 10.0),
        ];
        let tris = triangulate_polygon(&sq);
        assert_eq!(tris.len(), 2);

        // Concave arrow polygon (4 vertices -> 2 triangles, area = 25.0)
        let arrow = vec![
            Vec2::new(0.0, 0.0),
            Vec2::new(10.0, 5.0),
            Vec2::new(0.0, 10.0),
            Vec2::new(5.0, 5.0),
        ];
        let tris = triangulate_polygon(&arrow);
        assert_eq!(tris.len(), 2);
        let total_area: f32 = tris
            .iter()
            .map(|&[a, b, c]| cross_2d(arrow[a], arrow[b], arrow[c]).abs() * 0.5)
            .sum();
        assert!((total_area - 25.0).abs() < 1e-3);
    }

    #[test]
    fn test_rounded_rect_and_beziers() {
        let pts = rounded_rect_points(0.0, 0.0, 100.0, 60.0, 10.0, 4);
        assert_eq!(pts.len(), 4 * 5);

        let quad = sample_bezier_quad(
            Vec2::new(0.0, 0.0),
            Vec2::new(50.0, 100.0),
            Vec2::new(100.0, 0.0),
            8,
        );
        assert_eq!(quad.len(), 9);
        assert!((quad[0] - Vec2::new(0.0, 0.0)).length() < 1e-5);
        assert!((quad[8] - Vec2::new(100.0, 0.0)).length() < 1e-5);
        assert!((quad[4] - Vec2::new(50.0, 50.0)).length() < 1e-5);

        let cubic = sample_bezier_cubic(
            Vec2::new(0.0, 0.0),
            Vec2::new(0.0, 100.0),
            Vec2::new(100.0, 100.0),
            Vec2::new(100.0, 0.0),
            10,
        );
        assert_eq!(cubic.len(), 11);
        assert!((cubic[0] - Vec2::new(0.0, 0.0)).length() < 1e-5);
        assert!((cubic[10] - Vec2::new(100.0, 0.0)).length() < 1e-5);
    }
}
