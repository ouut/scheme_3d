use macroquad::math::Vec3;
use steel::rvals::{Result, SteelVal};
use steel::steel_vm::builtin::BuiltInModule;
use steel::steel_vm::register_fn::RegisterFn;

use crate::types::{steel_to_f32, steel_to_vec3, vec3_into_steelval};

pub fn point_in_aabb_3d(p: Vec3, min: Vec3, max: Vec3) -> bool {
    p.x >= min.x
        && p.x <= max.x
        && p.y >= min.y
        && p.y <= max.y
        && p.z >= min.z
        && p.z <= max.z
}

pub fn point_in_sphere_3d(p: Vec3, center: Vec3, radius: f32) -> bool {
    if radius < 0.0 {
        return false;
    }
    p.distance_squared(center) <= radius * radius
}

pub fn aabb_3d_overlaps(min1: Vec3, max1: Vec3, min2: Vec3, max2: Vec3) -> bool {
    min1.x <= max2.x
        && max1.x >= min2.x
        && min1.y <= max2.y
        && max1.y >= min2.y
        && min1.z <= max2.z
        && max1.z >= min2.z
}

pub fn sphere_3d_overlaps(c1: Vec3, r1: f32, c2: Vec3, r2: f32) -> bool {
    if r1 < 0.0 || r2 < 0.0 {
        return false;
    }
    let sum = r1 + r2;
    c1.distance_squared(c2) <= sum * sum
}

pub fn sphere_aabb_3d_overlaps(center: Vec3, radius: f32, min: Vec3, max: Vec3) -> bool {
    if radius < 0.0 {
        return false;
    }
    let closest = Vec3::new(
        center.x.clamp(min.x, max.x),
        center.y.clamp(min.y, max.y),
        center.z.clamp(min.z, max.z),
    );
    center.distance_squared(closest) <= radius * radius
}

/// 3D ray-sphere intersection. Returns `Some((t, hit_point, normal))` for `t >= 0`.
pub fn ray_sphere_hit(origin: Vec3, dir: Vec3, center: Vec3, radius: f32) -> Option<(f32, Vec3, Vec3)> {
    if radius < 0.0 || dir.length_squared() < 1e-10 {
        return None;
    }
    let d = dir.normalize();
    let oc = origin - center;
    let b = oc.dot(d);
    let c = oc.length_squared() - radius * radius;
    let disc = b * b - c;
    if disc < 0.0 {
        return None;
    }
    let sqrt_d = disc.sqrt();
    let t = if -b - sqrt_d >= 0.0 {
        -b - sqrt_d
    } else if -b + sqrt_d >= 0.0 {
        -b + sqrt_d
    } else {
        return None;
    };
    let hit = origin + d * t;
    let normal = (hit - center).normalize_or_zero();
    Some((t, hit, normal))
}

/// 3D ray-AABB slab intersection. Returns `Some((t, hit_point, normal))` for `t >= 0`.
pub fn ray_aabb_3d_hit(origin: Vec3, dir: Vec3, min: Vec3, max: Vec3) -> Option<(f32, Vec3, Vec3)> {
    if dir.length_squared() < 1e-10 {
        return None;
    }
    let d = dir.normalize();
    let mut tmin = f32::NEG_INFINITY;
    let mut tmax = f32::INFINITY;
    let mut normal = Vec3::ZERO;

    let axes = [
        (origin.x, d.x, min.x, max.x, Vec3::X),
        (origin.y, d.y, min.y, max.y, Vec3::Y),
        (origin.z, d.z, min.z, max.z, Vec3::Z),
    ];

    for (o, dir_c, lo, hi, axis_vec) in axes {
        if dir_c.abs() < 1e-8 {
            if o < lo || o > hi {
                return None;
            }
        } else {
            let inv = 1.0 / dir_c;
            let mut t1 = (lo - o) * inv;
            let mut t2 = (hi - o) * inv;
            let mut n = -axis_vec;
            if t1 > t2 {
                std::mem::swap(&mut t1, &mut t2);
                n = axis_vec;
            }
            if t1 > tmin {
                tmin = t1;
                normal = n;
            }
            tmax = tmax.min(t2);
            if tmin > tmax {
                return None;
            }
        }
    }

    let t = if tmin >= 0.0 {
        tmin
    } else if tmax >= 0.0 {
        normal = Vec3::ZERO;
        0.0
    } else {
        return None;
    };

    Some((t, origin + d * t, normal))
}

/// 3D ray-plane intersection. Returns `Some((t, hit_point, normal))` for `t >= 0`.
pub fn ray_plane_hit(
    origin: Vec3,
    dir: Vec3,
    plane_point: Vec3,
    plane_normal: Vec3,
) -> Option<(f32, Vec3, Vec3)> {
    if dir.length_squared() < 1e-10 || plane_normal.length_squared() < 1e-10 {
        return None;
    }
    let d = dir.normalize();
    let n = plane_normal.normalize();
    let denom = d.dot(n);
    if denom.abs() < 1e-6 {
        return None;
    }
    let t = (plane_point - origin).dot(n) / denom;
    if t < 0.0 {
        return None;
    }
    let facing_n = if denom < 0.0 { n } else { -n };
    Some((t, origin + d * t, facing_n))
}

fn hit_to_steelval(hit: Option<(f32, Vec3, Vec3)>) -> Result<SteelVal> {
    match hit {
        Some((t, pt, normal)) => Ok(SteelVal::ListV(
            vec![
                SteelVal::NumV(t as f64),
                vec3_into_steelval(pt)?,
                vec3_into_steelval(normal)?,
            ]
            .into(),
        )),
        None => Ok(SteelVal::BoolV(false)),
    }
}

pub fn register(module: &mut BuiltInModule) {
    module
        .register_fn(
            "point-in-aabb-3d?",
            |pt: SteelVal, min: SteelVal, max: SteelVal| -> Result<bool> {
                Ok(point_in_aabb_3d(
                    steel_to_vec3(&pt)?,
                    steel_to_vec3(&min)?,
                    steel_to_vec3(&max)?,
                ))
            },
        )
        .register_fn(
            "point-in-sphere-3d?",
            |pt: SteelVal, center: SteelVal, radius: SteelVal| -> Result<bool> {
                Ok(point_in_sphere_3d(
                    steel_to_vec3(&pt)?,
                    steel_to_vec3(&center)?,
                    steel_to_f32(&radius)?,
                ))
            },
        )
        .register_fn(
            "aabb-3d-overlaps?",
            |min1: SteelVal, max1: SteelVal, min2: SteelVal, max2: SteelVal| -> Result<bool> {
                Ok(aabb_3d_overlaps(
                    steel_to_vec3(&min1)?,
                    steel_to_vec3(&max1)?,
                    steel_to_vec3(&min2)?,
                    steel_to_vec3(&max2)?,
                ))
            },
        )
        .register_fn(
            "sphere-3d-overlaps?",
            |c1: SteelVal, r1: SteelVal, c2: SteelVal, r2: SteelVal| -> Result<bool> {
                Ok(sphere_3d_overlaps(
                    steel_to_vec3(&c1)?,
                    steel_to_f32(&r1)?,
                    steel_to_vec3(&c2)?,
                    steel_to_f32(&r2)?,
                ))
            },
        )
        .register_fn(
            "sphere-aabb-3d-overlaps?",
            |center: SteelVal, radius: SteelVal, min: SteelVal, max: SteelVal| -> Result<bool> {
                Ok(sphere_aabb_3d_overlaps(
                    steel_to_vec3(&center)?,
                    steel_to_f32(&radius)?,
                    steel_to_vec3(&min)?,
                    steel_to_vec3(&max)?,
                ))
            },
        )
        .register_fn(
            "ray-sphere-hit",
            |origin: SteelVal, dir: SteelVal, center: SteelVal, radius: SteelVal| -> Result<SteelVal> {
                hit_to_steelval(ray_sphere_hit(
                    steel_to_vec3(&origin)?,
                    steel_to_vec3(&dir)?,
                    steel_to_vec3(&center)?,
                    steel_to_f32(&radius)?,
                ))
            },
        )
        .register_fn(
            "ray-aabb-3d-hit",
            |origin: SteelVal, dir: SteelVal, min: SteelVal, max: SteelVal| -> Result<SteelVal> {
                hit_to_steelval(ray_aabb_3d_hit(
                    steel_to_vec3(&origin)?,
                    steel_to_vec3(&dir)?,
                    steel_to_vec3(&min)?,
                    steel_to_vec3(&max)?,
                ))
            },
        )
        .register_fn(
            "ray-plane-hit",
            |origin: SteelVal,
             dir: SteelVal,
             plane_pt: SteelVal,
             plane_n: SteelVal|
             -> Result<SteelVal> {
                hit_to_steelval(ray_plane_hit(
                    steel_to_vec3(&origin)?,
                    steel_to_vec3(&dir)?,
                    steel_to_vec3(&plane_pt)?,
                    steel_to_vec3(&plane_n)?,
                ))
            },
        );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bindings::math;
    use crate::types::register_types;
    use steel::steel_vm::engine::Engine;

    #[test]
    fn test_3d_collisions_and_raycasts() {
        let (t, pt, n) =
            ray_sphere_hit(Vec3::new(0.0, 0.0, 5.0), Vec3::new(0.0, 0.0, -1.0), Vec3::ZERO, 1.0)
                .unwrap();
        assert!((t - 4.0).abs() < 1e-4);
        assert!((pt - Vec3::new(0.0, 0.0, 1.0)).length() < 1e-4);
        assert!((n - Vec3::new(0.0, 0.0, 1.0)).length() < 1e-4);

        let (t2, pt2, n2) = ray_aabb_3d_hit(
            Vec3::new(-5.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(-1.0, -1.0, -1.0),
            Vec3::new(1.0, 1.0, 1.0),
        )
        .unwrap();
        assert!((t2 - 4.0).abs() < 1e-4);
        assert!((pt2 - Vec3::new(-1.0, 0.0, 0.0)).length() < 1e-4);
        assert_eq!(n2, Vec3::new(-1.0, 0.0, 0.0));

        let (t3, pt3, _) =
            ray_plane_hit(Vec3::new(0.0, 3.0, 0.0), Vec3::new(0.0, -1.0, 0.0), Vec3::ZERO, Vec3::Y)
                .unwrap();
        assert!((t3 - 3.0).abs() < 1e-4);
        assert!((pt3 - Vec3::ZERO).length() < 1e-4);

        let mut vm = Engine::new();
        let mut m = BuiltInModule::new("macroquad");
        register_types(&mut m);
        math::register(&mut m);
        register(&mut m);
        vm.register_module(m);
        vm.run("(require-builtin macroquad)").unwrap();
        let res = vm
            .run(
                r#"
                (list
                  (point-in-aabb-3d? (vec3 0 0 0) (vec3 -1 -1 -1) (vec3 1 1 1))
                  (point-in-sphere-3d? (vec3 0 1 0) (vec3 0 0 0) 2.0)
                  (aabb-3d-overlaps? (vec3 0 0 0) (vec3 2 2 2) (vec3 1 1 1) (vec3 3 3 3))
                  (sphere-3d-overlaps? (vec3 0 0 0) 1.0 (vec3 1.5 0 0) 1.0)
                  (sphere-aabb-3d-overlaps? (vec3 2.5 0 0) 1.0 (vec3 0 0 0) (vec3 2 2 2)))
                "#,
            )
            .unwrap();
        assert_eq!(
            res.last().unwrap(),
            &SteelVal::ListV(vec![SteelVal::BoolV(true); 5].into())
        );
    }
}
