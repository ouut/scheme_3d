use std::cell::RefCell;

use macroquad::math::{Mat4, Quat, Vec3};
use macroquad::window::get_internal_gl;
use steel::rvals::{Result, SteelVal};
use steel::steel_vm::builtin::BuiltInModule;
use steel::steel_vm::register_fn::RegisterFn;

use crate::types::{steel_to_f32, steel_to_vec3, vec3_into_steelval};

/// Pure CPU-side 3D transform stack backed by `Mat4` so hierarchical 3D transforms
/// can be unit-tested headlessly and synchronized cleanly with Macroquad's `quad_gl`.
#[derive(Debug, Default)]
pub struct Transform3DStack {
    stack: Vec<Mat4>,
}

impl Transform3DStack {
    pub fn new() -> Self {
        Self { stack: Vec::new() }
    }

    pub fn current(&self) -> Mat4 {
        self.stack.last().copied().unwrap_or(Mat4::IDENTITY)
    }

    pub fn depth(&self) -> usize {
        self.stack.len()
    }

    pub fn push(&mut self) -> Mat4 {
        let top = self.current();
        self.stack.push(top);
        top
    }

    pub fn pop(&mut self) -> bool {
        self.stack.pop().is_some()
    }

    pub fn apply(&mut self, delta: Mat4) -> (bool, Mat4) {
        if let Some(top) = self.stack.last_mut() {
            *top *= delta;
            (false, *top)
        } else {
            let m = Mat4::IDENTITY * delta;
            self.stack.push(m);
            (true, m)
        }
    }

    pub fn reset(&mut self) -> usize {
        let count = self.stack.len();
        self.stack.clear();
        count
    }

    pub fn transform_point(&self, p: Vec3) -> Vec3 {
        self.current().transform_point3(p)
    }
}

thread_local! {
    static TRANSFORM_3D_STACK: RefCell<Transform3DStack> = RefCell::new(Transform3DStack::new());
}

fn apply_delta_gl(delta: Mat4) {
    let (pushed_new, mat) = TRANSFORM_3D_STACK.with(|s| s.borrow_mut().apply(delta));
    let gl = unsafe { get_internal_gl() };
    if !pushed_new {
        gl.quad_gl.pop_model_matrix();
    }
    gl.quad_gl.push_model_matrix(mat);
}

pub fn register(module: &mut BuiltInModule) {
    module
        .register_fn("push-transform-3d", || -> Result<()> {
            let mat = TRANSFORM_3D_STACK.with(|s| s.borrow_mut().push());
            let gl = unsafe { get_internal_gl() };
            gl.quad_gl.push_model_matrix(mat);
            Ok(())
        })
        .register_fn("pop-transform-3d", || -> Result<()> {
            let popped = TRANSFORM_3D_STACK.with(|s| s.borrow_mut().pop());
            if popped {
                let gl = unsafe { get_internal_gl() };
                gl.quad_gl.pop_model_matrix();
            }
            Ok(())
        })
        .register_fn("reset-transform-3d", || -> Result<()> {
            let count = TRANSFORM_3D_STACK.with(|s| s.borrow_mut().reset());
            if count > 0 {
                let gl = unsafe { get_internal_gl() };
                for _ in 0..count {
                    gl.quad_gl.pop_model_matrix();
                }
            }
            Ok(())
        })
        .register_fn(
            "translate-3d",
            |x: SteelVal, y: SteelVal, z: SteelVal| -> Result<()> {
                let v = Vec3::new(steel_to_f32(&x)?, steel_to_f32(&y)?, steel_to_f32(&z)?);
                apply_delta_gl(Mat4::from_translation(v));
                Ok(())
            },
        )
        .register_fn("rotate-x", |radians: SteelVal| -> Result<()> {
            apply_delta_gl(Mat4::from_rotation_x(steel_to_f32(&radians)?));
            Ok(())
        })
        .register_fn("rotate-y", |radians: SteelVal| -> Result<()> {
            apply_delta_gl(Mat4::from_rotation_y(steel_to_f32(&radians)?));
            Ok(())
        })
        .register_fn("rotate-z", |radians: SteelVal| -> Result<()> {
            apply_delta_gl(Mat4::from_rotation_z(steel_to_f32(&radians)?));
            Ok(())
        })
        .register_fn(
            "rotate-axis-angle",
            |axis: SteelVal, radians: SteelVal| -> Result<()> {
                let ax = steel_to_vec3(&axis)?.normalize_or_zero();
                if ax.length_squared() > 0.0 {
                    let q = Quat::from_axis_angle(ax, steel_to_f32(&radians)?);
                    apply_delta_gl(Mat4::from_quat(q));
                }
                Ok(())
            },
        )
        .register_fn(
            "scale-3d",
            |sx: SteelVal, sy: SteelVal, sz: SteelVal| -> Result<()> {
                let s = Vec3::new(steel_to_f32(&sx)?, steel_to_f32(&sy)?, steel_to_f32(&sz)?);
                apply_delta_gl(Mat4::from_scale(s));
                Ok(())
            },
        )
        .register_fn("transform-point-3d", |pt: SteelVal| -> Result<SteelVal> {
            let p = steel_to_vec3(&pt)?;
            let out = TRANSFORM_3D_STACK.with(|s| s.borrow().transform_point(p));
            vec3_into_steelval(out)
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_transform3d_stack_math() {
        let mut stack = Transform3DStack::new();
        stack.push();
        stack.apply(Mat4::from_translation(Vec3::new(0.0, 5.0, 0.0)));
        stack.push();
        stack.apply(Mat4::from_rotation_y(std::f32::consts::FRAC_PI_2));
        stack.apply(Mat4::from_scale(Vec3::new(2.0, 2.0, 2.0)));

        // (1, 0, 0) -> scale (2, 0, 0) -> rotY +90deg (0, 0, -2) -> translate (0, 5, -2)
        let p = stack.transform_point(Vec3::new(1.0, 0.0, 0.0));
        assert!((p - Vec3::new(0.0, 5.0, -2.0)).length() < 1e-4, "got {p:?}");

        assert!(stack.pop());
        let p2 = stack.transform_point(Vec3::new(1.0, 0.0, 0.0));
        assert!((p2 - Vec3::new(1.0, 5.0, 0.0)).length() < 1e-4);
        assert_eq!(stack.reset(), 1);
    }

    #[test]
    fn test_transform3d_registration() {
        let mut module = BuiltInModule::new("macroquad");
        register(&mut module);
        let names = module.names();
        for expected in [
            "push-transform-3d",
            "pop-transform-3d",
            "reset-transform-3d",
            "translate-3d",
            "rotate-x",
            "rotate-y",
            "rotate-z",
            "rotate-axis-angle",
            "scale-3d",
            "transform-point-3d",
        ] {
            assert!(
                names.contains(&expected.to_string()),
                "missing transform3d fn: {expected}"
            );
        }
    }
}
