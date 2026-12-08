use std::cell::RefCell;

use macroquad::math::{Mat4, Vec2, Vec3};
use macroquad::window::get_internal_gl;
use steel::rvals::{Result, SteelVal};
use steel::steel_vm::builtin::BuiltInModule;
use steel::steel_vm::register_fn::RegisterFn;

use crate::types::{steel_to_f32, steel_to_i32, steel_to_vec2, vec2_into_steelval};

/// Pure CPU-side 2D transform stack (backed by `Mat4`) so matrix composition can be
/// unit-tested headlessly and synchronized cleanly with Macroquad's `quad_gl` stack.
#[derive(Debug, Default)]
pub struct Transform2DStack {
    stack: Vec<Mat4>,
}

impl Transform2DStack {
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

    /// Applies `delta` on top of the current transform.
    /// Returns `(pushed_new_layer, updated_matrix)`.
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

    pub fn transform_point(&self, p: Vec2) -> Vec2 {
        let v = self.current().transform_point3(Vec3::new(p.x, p.y, 0.0));
        Vec2::new(v.x, v.y)
    }
}

thread_local! {
    static TRANSFORM_STACK: RefCell<Transform2DStack> = RefCell::new(Transform2DStack::new());
}

fn apply_delta_gl(delta: Mat4) {
    let (pushed_new, mat) = TRANSFORM_STACK.with(|s| s.borrow_mut().apply(delta));
    let gl = unsafe { get_internal_gl() };
    if !pushed_new {
        gl.quad_gl.pop_model_matrix();
    }
    gl.quad_gl.push_model_matrix(mat);
}

pub fn register(module: &mut BuiltInModule) {
    module
        .register_fn("push-transform", || -> Result<()> {
            let mat = TRANSFORM_STACK.with(|s| s.borrow_mut().push());
            let gl = unsafe { get_internal_gl() };
            gl.quad_gl.push_model_matrix(mat);
            Ok(())
        })
        .register_fn("pop-transform", || -> Result<()> {
            let popped = TRANSFORM_STACK.with(|s| s.borrow_mut().pop());
            if popped {
                let gl = unsafe { get_internal_gl() };
                gl.quad_gl.pop_model_matrix();
            }
            Ok(())
        })
        .register_fn("reset-transform", || -> Result<()> {
            let count = TRANSFORM_STACK.with(|s| s.borrow_mut().reset());
            if count > 0 {
                let gl = unsafe { get_internal_gl() };
                for _ in 0..count {
                    gl.quad_gl.pop_model_matrix();
                }
            }
            Ok(())
        })
        .register_fn("translate-2d", |x: SteelVal, y: SteelVal| -> Result<()> {
            let tx = steel_to_f32(&x)?;
            let ty = steel_to_f32(&y)?;
            apply_delta_gl(Mat4::from_translation(Vec3::new(tx, ty, 0.0)));
            Ok(())
        })
        .register_fn("rotate-2d", |radians: SteelVal| -> Result<()> {
            let r = steel_to_f32(&radians)?;
            apply_delta_gl(Mat4::from_rotation_z(r));
            Ok(())
        })
        .register_fn("scale-2d", |sx: SteelVal, sy: SteelVal| -> Result<()> {
            let x = steel_to_f32(&sx)?;
            let y = steel_to_f32(&sy)?;
            apply_delta_gl(Mat4::from_scale(Vec3::new(x, y, 1.0)));
            Ok(())
        })
        .register_fn("transform-point-2d", |pt: SteelVal| -> Result<SteelVal> {
            let p = steel_to_vec2(&pt)?;
            let out = TRANSFORM_STACK.with(|s| s.borrow().transform_point(p));
            vec2_into_steelval(out)
        })
        .register_fn(
            "set-scissor-rect",
            |x: SteelVal, y: SteelVal, w: SteelVal, h: SteelVal| -> Result<()> {
                let x = steel_to_i32(&x)?;
                let y = steel_to_i32(&y)?;
                let w = steel_to_i32(&w)?.max(0);
                let h = steel_to_i32(&h)?.max(0);
                let gl = unsafe { get_internal_gl() };
                gl.quad_gl.scissor(Some((x, y, w, h)));
                Ok(())
            },
        )
        .register_fn("clear-scissor-rect", || -> Result<()> {
            let gl = unsafe { get_internal_gl() };
            gl.quad_gl.scissor(None);
            Ok(())
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_transform2d_stack_math() {
        let mut stack = Transform2DStack::new();
        assert_eq!(stack.depth(), 0);
        assert_eq!(stack.transform_point(Vec2::new(3.0, 4.0)), Vec2::new(3.0, 4.0));

        stack.push();
        assert_eq!(stack.depth(), 1);
        let (pushed, _) = stack.apply(Mat4::from_translation(Vec3::new(10.0, 20.0, 0.0)));
        assert!(!pushed);
        assert!((stack.transform_point(Vec2::new(1.0, 2.0)) - Vec2::new(11.0, 22.0)).length() < 1e-5);

        stack.push();
        assert_eq!(stack.depth(), 2);
        stack.apply(Mat4::from_rotation_z(std::f32::consts::FRAC_PI_2));
        stack.apply(Mat4::from_scale(Vec3::new(2.0, 2.0, 1.0)));
        // (1, 0) -> scale (2, 0) -> rotate +90deg (0, 2) -> translate (10, 22)
        let p = stack.transform_point(Vec2::new(1.0, 0.0));
        assert!((p - Vec2::new(10.0, 22.0)).length() < 1e-4, "got {p:?}");

        assert!(stack.pop());
        assert_eq!(stack.depth(), 1);
        assert!((stack.transform_point(Vec2::new(1.0, 2.0)) - Vec2::new(11.0, 22.0)).length() < 1e-5);

        assert_eq!(stack.reset(), 1);
        assert_eq!(stack.depth(), 0);
    }

    #[test]
    fn test_transform2d_registration() {
        let mut module = BuiltInModule::new("macroquad");
        register(&mut module);
        let names = module.names();
        for expected in [
            "push-transform",
            "pop-transform",
            "reset-transform",
            "translate-2d",
            "rotate-2d",
            "scale-2d",
            "transform-point-2d",
            "set-scissor-rect",
            "clear-scissor-rect",
        ] {
            assert!(
                names.contains(&expected.to_string()),
                "missing transform2d fn: {expected}"
            );
        }
    }
}
