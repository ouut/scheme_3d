use macroquad::math::{Rect, Vec2};
use steel::rvals::{Result, SteelVal};
use steel::steel_vm::builtin::BuiltInModule;
use steel::steel_vm::register_fn::RegisterFn;

use crate::types::{
    rect_into_steelval, steel_to_f32, steel_to_rect, steel_to_vec2, steel_to_vec2_list,
    vec2_into_steelval,
};

pub fn point_in_rect(p: Vec2, r: Rect) -> bool {
    p.x >= r.x && p.x <= r.x + r.w && p.y >= r.y && p.y <= r.y + r.h
}

pub fn point_in_circle(p: Vec2, center: Vec2, radius: f32) -> bool {
    if radius < 0.0 {
        return false;
    }
    p.distance_squared(center) <= radius * radius
}

pub fn point_in_polygon(p: Vec2, poly: &[Vec2]) -> bool {
    let n = poly.len();
    if n < 3 {
        return false;
    }
    let mut inside = false;
    let mut j = n - 1;
    for i in 0..n {
        let pi = poly[i];
        let pj = poly[j];
        let intersects = ((pi.y > p.y) != (pj.y > p.y))
            && (p.x < (pj.x - pi.x) * (p.y - pi.y) / (pj.y - pi.y) + pi.x);
        if intersects {
            inside = !inside;
        }
        j = i;
    }
    inside
}

pub fn circle_rect_overlaps(center: Vec2, radius: f32, r: Rect) -> bool {
    if radius < 0.0 {
        return false;
    }
    let closest_x = center.x.clamp(r.x, r.x + r.w);
    let closest_y = center.y.clamp(r.y, r.y + r.h);
    let dx = center.x - closest_x;
    let dy = center.y - closest_y;
    dx * dx + dy * dy <= radius * radius
}

pub fn segment_intersection(a1: Vec2, a2: Vec2, b1: Vec2, b2: Vec2) -> Option<Vec2> {
    let r = a2 - a1;
    let s = b2 - b1;
    let denom = r.x * s.y - r.y * s.x;
    if denom.abs() < 1e-7 {
        return None;
    }
    let qp = b1 - a1;
    let t = (qp.x * s.y - qp.y * s.x) / denom;
    let u = (qp.x * r.y - qp.y * r.x) / denom;
    if (0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u) {
        Some(a1 + r * t)
    } else {
        None
    }
}

/// 2D ray-AABB intersection using the slab method.
/// Returns `Some((t, hit_point, normal))` for the nearest hit with `t >= 0.0`.
pub fn ray_rect_hit(origin: Vec2, dir: Vec2, r: Rect) -> Option<(f32, Vec2, Vec2)> {
    let mut tmin = f32::NEG_INFINITY;
    let mut tmax = f32::INFINITY;
    let mut normal = Vec2::ZERO;

    // X slab
    if dir.x.abs() < 1e-8 {
        if origin.x < r.x || origin.x > r.x + r.w {
            return None;
        }
    } else {
        let inv = 1.0 / dir.x;
        let mut t1 = (r.x - origin.x) * inv;
        let mut t2 = (r.x + r.w - origin.x) * inv;
        let mut nx = -1.0;
        if t1 > t2 {
            std::mem::swap(&mut t1, &mut t2);
            nx = 1.0;
        }
        if t1 > tmin {
            tmin = t1;
            normal = Vec2::new(nx, 0.0);
        }
        tmax = tmax.min(t2);
        if tmin > tmax {
            return None;
        }
    }

    // Y slab
    if dir.y.abs() < 1e-8 {
        if origin.y < r.y || origin.y > r.y + r.h {
            return None;
        }
    } else {
        let inv = 1.0 / dir.y;
        let mut t1 = (r.y - origin.y) * inv;
        let mut t2 = (r.y + r.h - origin.y) * inv;
        let mut ny = -1.0;
        if t1 > t2 {
            std::mem::swap(&mut t1, &mut t2);
            ny = 1.0;
        }
        if t1 > tmin {
            tmin = t1;
            normal = Vec2::new(0.0, ny);
        }
        tmax = tmax.min(t2);
        if tmin > tmax {
            return None;
        }
    }

    let t = if tmin >= 0.0 {
        tmin
    } else if tmax >= 0.0 {
        normal = Vec2::ZERO;
        0.0
    } else {
        return None;
    };

    Some((t, origin + dir * t, normal))
}

pub fn register(module: &mut BuiltInModule) {
    module
        .register_fn(
            "rect",
            |x: SteelVal, y: SteelVal, w: SteelVal, h: SteelVal| -> Result<SteelVal> {
                rect_into_steelval(Rect::new(
                    steel_to_f32(&x)?,
                    steel_to_f32(&y)?,
                    steel_to_f32(&w)?,
                    steel_to_f32(&h)?,
                ))
            },
        )
        .register_fn("rect-x", |r: SteelVal| -> Result<f64> {
            Ok(steel_to_rect(&r)?.x as f64)
        })
        .register_fn("rect-y", |r: SteelVal| -> Result<f64> {
            Ok(steel_to_rect(&r)?.y as f64)
        })
        .register_fn("rect-w", |r: SteelVal| -> Result<f64> {
            Ok(steel_to_rect(&r)?.w as f64)
        })
        .register_fn("rect-h", |r: SteelVal| -> Result<f64> {
            Ok(steel_to_rect(&r)?.h as f64)
        })
        .register_fn("rect-left", |r: SteelVal| -> Result<f64> {
            Ok(steel_to_rect(&r)?.left() as f64)
        })
        .register_fn("rect-right", |r: SteelVal| -> Result<f64> {
            Ok(steel_to_rect(&r)?.right() as f64)
        })
        .register_fn("rect-top", |r: SteelVal| -> Result<f64> {
            Ok(steel_to_rect(&r)?.top() as f64)
        })
        .register_fn("rect-bottom", |r: SteelVal| -> Result<f64> {
            Ok(steel_to_rect(&r)?.bottom() as f64)
        })
        .register_fn("rect-center", |r: SteelVal| -> Result<SteelVal> {
            vec2_into_steelval(steel_to_rect(&r)?.center())
        })
        .register_fn(
            "point-in-rect?",
            |pt: SteelVal, r: SteelVal| -> Result<bool> {
                Ok(point_in_rect(steel_to_vec2(&pt)?, steel_to_rect(&r)?))
            },
        )
        .register_fn(
            "point-in-circle?",
            |pt: SteelVal, center: SteelVal, radius: SteelVal| -> Result<bool> {
                Ok(point_in_circle(
                    steel_to_vec2(&pt)?,
                    steel_to_vec2(&center)?,
                    steel_to_f32(&radius)?,
                ))
            },
        )
        .register_fn(
            "point-in-polygon?",
            |pt: SteelVal, points: SteelVal| -> Result<bool> {
                let p = steel_to_vec2(&pt)?;
                let poly = steel_to_vec2_list(&points)?;
                Ok(point_in_polygon(p, &poly))
            },
        )
        .register_fn(
            "rect-overlaps?",
            |a: SteelVal, b: SteelVal| -> Result<bool> {
                Ok(steel_to_rect(&a)?.overlaps(&steel_to_rect(&b)?))
            },
        )
        .register_fn(
            "rect-intersection",
            |a: SteelVal, b: SteelVal| -> Result<SteelVal> {
                match steel_to_rect(&a)?.intersect(steel_to_rect(&b)?) {
                    Some(inter) => rect_into_steelval(inter),
                    None => Ok(SteelVal::BoolV(false)),
                }
            },
        )
        .register_fn(
            "circle-overlaps?",
            |c1: SteelVal, r1: SteelVal, c2: SteelVal, r2: SteelVal| -> Result<bool> {
                let p1 = steel_to_vec2(&c1)?;
                let rad1 = steel_to_f32(&r1)?;
                let p2 = steel_to_vec2(&c2)?;
                let rad2 = steel_to_f32(&r2)?;
                if rad1 < 0.0 || rad2 < 0.0 {
                    return Ok(false);
                }
                let sum = rad1 + rad2;
                Ok(p1.distance_squared(p2) <= sum * sum)
            },
        )
        .register_fn(
            "circle-rect-overlaps?",
            |center: SteelVal, radius: SteelVal, r: SteelVal| -> Result<bool> {
                Ok(circle_rect_overlaps(
                    steel_to_vec2(&center)?,
                    steel_to_f32(&radius)?,
                    steel_to_rect(&r)?,
                ))
            },
        )
        .register_fn(
            "segment-intersects?",
            |a1: SteelVal, a2: SteelVal, b1: SteelVal, b2: SteelVal| -> Result<SteelVal> {
                match segment_intersection(
                    steel_to_vec2(&a1)?,
                    steel_to_vec2(&a2)?,
                    steel_to_vec2(&b1)?,
                    steel_to_vec2(&b2)?,
                ) {
                    Some(hit) => vec2_into_steelval(hit),
                    None => Ok(SteelVal::BoolV(false)),
                }
            },
        )
        .register_fn(
            "ray-rect-hit",
            |origin: SteelVal, dir: SteelVal, r: SteelVal| -> Result<SteelVal> {
                match ray_rect_hit(
                    steel_to_vec2(&origin)?,
                    steel_to_vec2(&dir)?,
                    steel_to_rect(&r)?,
                ) {
                    Some((t, pt, normal)) => Ok(SteelVal::ListV(
                        vec![
                            SteelVal::NumV(t as f64),
                            vec2_into_steelval(pt)?,
                            vec2_into_steelval(normal)?,
                        ]
                        .into(),
                    )),
                    None => Ok(SteelVal::BoolV(false)),
                }
            },
        );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bindings::math;
    use crate::types::register_types;
    use steel::steel_vm::engine::Engine;

    fn test_engine() -> Engine {
        let mut vm = Engine::new();
        let mut m = BuiltInModule::new("macroquad");
        register_types(&mut m);
        math::register(&mut m);
        register(&mut m);
        vm.register_module(m);
        vm.run("(require-builtin macroquad)").unwrap();
        vm
    }

    #[test]
    fn test_2d_collisions_via_scheme() {
        let mut vm = test_engine();
        let res = vm
            .run(
                r#"
                (define r1 (rect 0 0 100 50))
                (define r2 (rect 50 25 100 50))
                (define inter (rect-intersection r1 r2))
                (list
                  (rect? r1)
                  (point-in-rect? (vec2 10 10) r1)
                  (point-in-rect? (vec2 120 10) r1)
                  (rect-overlaps? r1 r2)
                  (rect-w inter)
                  (rect-h inter)
                  (circle-overlaps? (vec2 0 0) 10 (vec2 15 0) 10)
                  (circle-rect-overlaps? (vec2 105 25) 6 r1)
                  (point-in-polygon? (vec2 5 5) '((0 0) (10 0) (10 10) (0 10))))
                "#,
            )
            .unwrap();
        let expected = SteelVal::ListV(
            vec![
                SteelVal::BoolV(true),
                SteelVal::BoolV(true),
                SteelVal::BoolV(false),
                SteelVal::BoolV(true),
                SteelVal::NumV(50.0),
                SteelVal::NumV(25.0),
                SteelVal::BoolV(true),
                SteelVal::BoolV(true),
                SteelVal::BoolV(true),
            ]
            .into(),
        );
        assert_eq!(res.last().unwrap(), &expected);
    }

    #[test]
    fn test_segment_and_ray_hit() {
        let hit = segment_intersection(
            Vec2::new(0.0, 0.0),
            Vec2::new(10.0, 10.0),
            Vec2::new(0.0, 10.0),
            Vec2::new(10.0, 0.0),
        )
        .unwrap();
        assert!((hit - Vec2::new(5.0, 5.0)).length() < 1e-5);

        let (t, pt, normal) = ray_rect_hit(
            Vec2::new(-10.0, 5.0),
            Vec2::new(1.0, 0.0),
            Rect::new(0.0, 0.0, 10.0, 10.0),
        )
        .unwrap();
        assert!((t - 10.0).abs() < 1e-5);
        assert!((pt - Vec2::new(0.0, 5.0)).length() < 1e-5);
        assert_eq!(normal, Vec2::new(-1.0, 0.0));
    }
}
