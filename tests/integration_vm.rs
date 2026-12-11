//! Headless integration tests for `scheme_3d`.
//!
//! Because Macroquad's rendering, input, and window functions require an active OpenGL context
//! created by `macroquad::Window`, these tests wrap [`scheme_3d::build_macroquad_module`] and
//! override only the GL-context-dependent calls with headless no-ops/mock values while keeping
//! all custom types (`MqVec2`, `MqVec3`, `MqColor`, `MqCamera2D`, `MqCamera3D`), math, color,
//! camera, `PersistStore`, `scheme3d/prelude`, and multi-file module resolution 100% real.

use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use macroquad::math::Vec2;
use scheme_3d::runtime::{PersistStore, ReloadStatus, RuntimeConfig, ScriptHost};
use scheme_3d::types::{
    steel_to_bool, steel_to_color, steel_to_f32, steel_to_i32, steel_to_optional_f32,
    steel_to_optional_rect, steel_to_optional_vec2, steel_to_symbol_or_str, steel_to_u32,
    steel_to_u8, steel_to_usize, steel_to_vec2, steel_to_vec2_list, steel_to_vec3,
    vec2_into_steelval, vec3_into_steelval, IntoSteelVal, MqCamera2D, MqCamera3D, MqMaterial,
    MqMesh, MqRenderTarget, MqTexture,
};
use scheme_3d::{build_macroquad_module, PRELUDE_SCM};
use steel::rvals::{AsRefSteelVal, Result as SteelResult, SteelVal};
use steel::steel_vm::builtin::BuiltInModule;
use steel::steel_vm::register_fn::RegisterFn;

static CLEAR_BG_COUNT: AtomicUsize = AtomicUsize::new(0);
static SHAPES_2D_COUNT: AtomicUsize = AtomicUsize::new(0);
static MODELS_3D_COUNT: AtomicUsize = AtomicUsize::new(0);
static CAMERA_OPS_COUNT: AtomicUsize = AtomicUsize::new(0);
static TEXT_OPS_COUNT: AtomicUsize = AtomicUsize::new(0);
static TEXTURE_OPS_COUNT: AtomicUsize = AtomicUsize::new(0);
static TRANSFORM_OPS_COUNT: AtomicUsize = AtomicUsize::new(0);

/// Builds the full `macroquad` module with real types/math/color/camera/persist bindings,
/// and replaces only the functions that touch Macroquad's thread-local OpenGL/window context
/// so that example scripts can execute `(init)`, `(update dt)`, and `(draw)` headlessly.
fn build_headless_test_module(persist: &PersistStore) -> BuiltInModule {
    let mut m = build_macroquad_module(persist);

    // --- 2D shapes (validate argument types & count draw calls) ---
    m.register_fn("clear-background", |color: SteelVal| -> SteelResult<()> {
        let _ = steel_to_color(&color)?;
        CLEAR_BG_COUNT.fetch_add(1, Ordering::Relaxed);
        Ok(())
    });
    m.register_fn(
        "draw-line",
        |x1: SteelVal,
         y1: SteelVal,
         x2: SteelVal,
         y2: SteelVal,
         thickness: SteelVal,
         color: SteelVal|
         -> SteelResult<()> {
            let _ = (
                steel_to_f32(&x1)?,
                steel_to_f32(&y1)?,
                steel_to_f32(&x2)?,
                steel_to_f32(&y2)?,
                steel_to_f32(&thickness)?,
                steel_to_color(&color)?,
            );
            SHAPES_2D_COUNT.fetch_add(1, Ordering::Relaxed);
            Ok(())
        },
    );
    m.register_fn(
        "draw-rectangle",
        |x: SteelVal, y: SteelVal, w: SteelVal, h: SteelVal, color: SteelVal| -> SteelResult<()> {
            let _ = (
                steel_to_f32(&x)?,
                steel_to_f32(&y)?,
                steel_to_f32(&w)?,
                steel_to_f32(&h)?,
                steel_to_color(&color)?,
            );
            SHAPES_2D_COUNT.fetch_add(1, Ordering::Relaxed);
            Ok(())
        },
    );
    m.register_fn(
        "draw-rectangle-lines",
        |x: SteelVal,
         y: SteelVal,
         w: SteelVal,
         h: SteelVal,
         thickness: SteelVal,
         color: SteelVal|
         -> SteelResult<()> {
            let _ = (
                steel_to_f32(&x)?,
                steel_to_f32(&y)?,
                steel_to_f32(&w)?,
                steel_to_f32(&h)?,
                steel_to_f32(&thickness)?,
                steel_to_color(&color)?,
            );
            SHAPES_2D_COUNT.fetch_add(1, Ordering::Relaxed);
            Ok(())
        },
    );
    m.register_fn(
        "draw-circle",
        |x: SteelVal, y: SteelVal, r: SteelVal, color: SteelVal| -> SteelResult<()> {
            let _ = (
                steel_to_f32(&x)?,
                steel_to_f32(&y)?,
                steel_to_f32(&r)?,
                steel_to_color(&color)?,
            );
            SHAPES_2D_COUNT.fetch_add(1, Ordering::Relaxed);
            Ok(())
        },
    );
    m.register_fn(
        "draw-circle-lines",
        |x: SteelVal,
         y: SteelVal,
         r: SteelVal,
         thickness: SteelVal,
         color: SteelVal|
         -> SteelResult<()> {
            let _ = (
                steel_to_f32(&x)?,
                steel_to_f32(&y)?,
                steel_to_f32(&r)?,
                steel_to_f32(&thickness)?,
                steel_to_color(&color)?,
            );
            SHAPES_2D_COUNT.fetch_add(1, Ordering::Relaxed);
            Ok(())
        },
    );
    m.register_fn(
        "draw-poly",
        |x: SteelVal,
         y: SteelVal,
         sides: SteelVal,
         radius: SteelVal,
         rotation: SteelVal,
         color: SteelVal|
         -> SteelResult<()> {
            let _ = (
                steel_to_f32(&x)?,
                steel_to_f32(&y)?,
                steel_to_f32(&sides)?,
                steel_to_f32(&radius)?,
                steel_to_f32(&rotation)?,
                steel_to_color(&color)?,
            );
            SHAPES_2D_COUNT.fetch_add(1, Ordering::Relaxed);
            Ok(())
        },
    );
    m.register_fn(
        "draw-poly-lines",
        |x: SteelVal,
         y: SteelVal,
         sides: SteelVal,
         radius: SteelVal,
         rotation: SteelVal,
         thickness: SteelVal,
         color: SteelVal|
         -> SteelResult<()> {
            let _ = (
                steel_to_f32(&x)?,
                steel_to_f32(&y)?,
                steel_to_f32(&sides)?,
                steel_to_f32(&radius)?,
                steel_to_f32(&rotation)?,
                steel_to_f32(&thickness)?,
                steel_to_color(&color)?,
            );
            SHAPES_2D_COUNT.fetch_add(1, Ordering::Relaxed);
            Ok(())
        },
    );

    // --- Camera state stack operations ---
    m.register_fn("set-camera-3d", |cam: SteelVal| -> SteelResult<()> {
        let _ = MqCamera3D::as_ref(&cam)?;
        CAMERA_OPS_COUNT.fetch_add(1, Ordering::Relaxed);
        Ok(())
    });
    m.register_fn("set-camera-2d", |cam: SteelVal| -> SteelResult<()> {
        let _ = MqCamera2D::as_ref(&cam)?;
        CAMERA_OPS_COUNT.fetch_add(1, Ordering::Relaxed);
        Ok(())
    });
    m.register_fn("set-default-camera", || -> SteelResult<()> {
        CAMERA_OPS_COUNT.fetch_add(1, Ordering::Relaxed);
        Ok(())
    });
    m.register_fn("push-camera-state", || -> SteelResult<()> {
        CAMERA_OPS_COUNT.fetch_add(1, Ordering::Relaxed);
        Ok(())
    });
    m.register_fn("pop-camera-state", || -> SteelResult<()> {
        CAMERA_OPS_COUNT.fetch_add(1, Ordering::Relaxed);
        Ok(())
    });

    // --- 3D models ---
    m.register_fn(
        "draw-cube",
        |pos: SteelVal, size: SteelVal, color: SteelVal| -> SteelResult<()> {
            let _ = (
                steel_to_vec3(&pos)?,
                steel_to_vec3(&size)?,
                steel_to_color(&color)?,
            );
            MODELS_3D_COUNT.fetch_add(1, Ordering::Relaxed);
            Ok(())
        },
    );
    m.register_fn(
        "draw-cube-wires",
        |pos: SteelVal, size: SteelVal, color: SteelVal| -> SteelResult<()> {
            let _ = (
                steel_to_vec3(&pos)?,
                steel_to_vec3(&size)?,
                steel_to_color(&color)?,
            );
            MODELS_3D_COUNT.fetch_add(1, Ordering::Relaxed);
            Ok(())
        },
    );
    m.register_fn(
        "draw-sphere",
        |center: SteelVal, radius: SteelVal, color: SteelVal| -> SteelResult<()> {
            let _ = (
                steel_to_vec3(&center)?,
                steel_to_f32(&radius)?,
                steel_to_color(&color)?,
            );
            MODELS_3D_COUNT.fetch_add(1, Ordering::Relaxed);
            Ok(())
        },
    );
    m.register_fn(
        "draw-sphere-wires",
        |center: SteelVal, radius: SteelVal, color: SteelVal| -> SteelResult<()> {
            let _ = (
                steel_to_vec3(&center)?,
                steel_to_f32(&radius)?,
                steel_to_color(&color)?,
            );
            MODELS_3D_COUNT.fetch_add(1, Ordering::Relaxed);
            Ok(())
        },
    );
    m.register_value(
        "draw-cylinder",
        SteelVal::FuncV(|args: &[SteelVal]| -> SteelResult<SteelVal> {
            let color_idx = if args.len() == 6 { 5 } else { 4 };
            let _ = (
                steel_to_vec3(&args[0])?,
                steel_to_f32(&args[1])?,
                steel_to_f32(&args[2])?,
                steel_to_f32(&args[3])?,
                steel_to_color(&args[color_idx])?,
            );
            MODELS_3D_COUNT.fetch_add(1, Ordering::Relaxed);
            Ok(SteelVal::Void)
        }),
    );
    m.register_value(
        "draw-cylinder-wires",
        SteelVal::FuncV(|args: &[SteelVal]| -> SteelResult<SteelVal> {
            let color_idx = if args.len() == 6 { 5 } else { 4 };
            let _ = (
                steel_to_vec3(&args[0])?,
                steel_to_f32(&args[1])?,
                steel_to_f32(&args[2])?,
                steel_to_f32(&args[3])?,
                steel_to_color(&args[color_idx])?,
            );
            MODELS_3D_COUNT.fetch_add(1, Ordering::Relaxed);
            Ok(SteelVal::Void)
        }),
    );
    m.register_fn(
        "draw-plane",
        |center: SteelVal, size: SteelVal, color: SteelVal| -> SteelResult<()> {
            let _ = (
                steel_to_vec3(&center)?,
                steel_to_vec2(&size)?,
                steel_to_color(&color)?,
            );
            MODELS_3D_COUNT.fetch_add(1, Ordering::Relaxed);
            Ok(())
        },
    );
    m.register_value(
        "draw-grid",
        SteelVal::FuncV(|_args: &[SteelVal]| -> SteelResult<SteelVal> {
            MODELS_3D_COUNT.fetch_add(1, Ordering::Relaxed);
            Ok(SteelVal::Void)
        }),
    );
    m.register_fn(
        "draw-line-3d",
        |start: SteelVal, end: SteelVal, color: SteelVal| -> SteelResult<()> {
            let _ = (
                steel_to_vec3(&start)?,
                steel_to_vec3(&end)?,
                steel_to_color(&color)?,
            );
            MODELS_3D_COUNT.fetch_add(1, Ordering::Relaxed);
            Ok(())
        },
    );

    // --- Input (headless mock values) ---
    m.register_fn("is-key-down?", |key: SteelVal| -> SteelResult<bool> {
        let _ = steel_to_symbol_or_str(&key)?;
        Ok(false)
    });
    m.register_fn("is-key-pressed?", |key: SteelVal| -> SteelResult<bool> {
        let _ = steel_to_symbol_or_str(&key)?;
        Ok(false)
    });
    m.register_fn("is-key-released?", |key: SteelVal| -> SteelResult<bool> {
        let _ = steel_to_symbol_or_str(&key)?;
        Ok(false)
    });
    m.register_fn("is-mouse-button-down?", |btn: SteelVal| -> SteelResult<bool> {
        let _ = steel_to_symbol_or_str(&btn)?;
        Ok(false)
    });
    m.register_fn(
        "is-mouse-button-pressed?",
        |btn: SteelVal| -> SteelResult<bool> {
            let _ = steel_to_symbol_or_str(&btn)?;
            Ok(false)
        },
    );
    m.register_fn("mouse-position", || -> SteelResult<SteelVal> {
        vec2_into_steelval(Vec2::new(640.0, 360.0))
    });
    m.register_fn("mouse-delta-position", || -> SteelResult<SteelVal> {
        vec2_into_steelval(Vec2::ZERO)
    });
    m.register_fn("mouse-wheel", || -> SteelResult<SteelVal> {
        vec2_into_steelval(Vec2::ZERO)
    });

    // --- Text & Window ---
    m.register_fn(
        "draw-text",
        |_text: String, x: SteelVal, y: SteelVal, size: SteelVal, color: SteelVal| -> SteelResult<()> {
            let _ = (
                steel_to_f32(&x)?,
                steel_to_f32(&y)?,
                steel_to_f32(&size)?,
                steel_to_color(&color)?,
            );
            TEXT_OPS_COUNT.fetch_add(1, Ordering::Relaxed);
            Ok(())
        },
    );
    m.register_fn(
        "measure-text",
        |text: String, font_size: SteelVal| -> SteelResult<SteelVal> {
            let sz = steel_to_f32(&font_size)?;
            vec2_into_steelval(Vec2::new(text.len() as f32 * sz * 0.5, sz))
        },
    );
    m.register_fn("draw-fps", || {
        TEXT_OPS_COUNT.fetch_add(1, Ordering::Relaxed);
    });
    m.register_fn("screen-width", || -> f64 { 1280.0 });
    m.register_fn("screen-height", || -> f64 { 720.0 });
    m.register_fn("get-fps", || -> i64 { 60 });
    m.register_fn("get-frame-time", || -> f64 { 0.016 });
    m.register_fn("get-time", || -> f64 { 1.25 });

    // --- Extended 2D shapes, transforms, and textures ---
    m.register_fn(
        "draw-rectangle-ex",
        |x: SteelVal,
         y: SteelVal,
         w: SteelVal,
         h: SteelVal,
         offset: SteelVal,
         rot: SteelVal,
         color: SteelVal|
         -> SteelResult<()> {
            let _ = (
                steel_to_f32(&x)?,
                steel_to_f32(&y)?,
                steel_to_f32(&w)?,
                steel_to_f32(&h)?,
                steel_to_vec2(&offset)?,
                steel_to_f32(&rot)?,
                steel_to_color(&color)?,
            );
            SHAPES_2D_COUNT.fetch_add(1, Ordering::Relaxed);
            Ok(())
        },
    );
    m.register_fn(
        "draw-rectangle-lines-ex",
        |x: SteelVal,
         y: SteelVal,
         w: SteelVal,
         h: SteelVal,
         t: SteelVal,
         offset: SteelVal,
         rot: SteelVal,
         color: SteelVal|
         -> SteelResult<()> {
            let _ = (
                steel_to_f32(&x)?,
                steel_to_f32(&y)?,
                steel_to_f32(&w)?,
                steel_to_f32(&h)?,
                steel_to_f32(&t)?,
                steel_to_vec2(&offset)?,
                steel_to_f32(&rot)?,
                steel_to_color(&color)?,
            );
            SHAPES_2D_COUNT.fetch_add(1, Ordering::Relaxed);
            Ok(())
        },
    );
    m.register_fn(
        "draw-hexagon",
        |x: SteelVal,
         y: SteelVal,
         s: SteelVal,
         b: SteelVal,
         v: SteelVal,
         bc: SteelVal,
         fc: SteelVal|
         -> SteelResult<()> {
            let _ = (
                steel_to_f32(&x)?,
                steel_to_f32(&y)?,
                steel_to_f32(&s)?,
                steel_to_f32(&b)?,
                steel_to_bool(&v)?,
                steel_to_color(&bc)?,
                steel_to_color(&fc)?,
            );
            SHAPES_2D_COUNT.fetch_add(1, Ordering::Relaxed);
            Ok(())
        },
    );
    m.register_fn(
        "draw-polygon",
        |pts: SteelVal, color: SteelVal| -> SteelResult<()> {
            let _ = (steel_to_vec2_list(&pts)?, steel_to_color(&color)?);
            SHAPES_2D_COUNT.fetch_add(1, Ordering::Relaxed);
            Ok(())
        },
    );
    m.register_fn(
        "draw-polygon-lines",
        |pts: SteelVal, t: SteelVal, color: SteelVal| -> SteelResult<()> {
            let _ = (
                steel_to_vec2_list(&pts)?,
                steel_to_f32(&t)?,
                steel_to_color(&color)?,
            );
            SHAPES_2D_COUNT.fetch_add(1, Ordering::Relaxed);
            Ok(())
        },
    );
    m.register_fn(
        "draw-rounded-rectangle",
        |x: SteelVal,
         y: SteelVal,
         w: SteelVal,
         h: SteelVal,
         r: SteelVal,
         segs: SteelVal,
         color: SteelVal|
         -> SteelResult<()> {
            let _ = (
                steel_to_f32(&x)?,
                steel_to_f32(&y)?,
                steel_to_f32(&w)?,
                steel_to_f32(&h)?,
                steel_to_f32(&r)?,
                steel_to_usize(&segs)?,
                steel_to_color(&color)?,
            );
            SHAPES_2D_COUNT.fetch_add(1, Ordering::Relaxed);
            Ok(())
        },
    );
    m.register_fn(
        "draw-rounded-rectangle-lines",
        |x: SteelVal,
         y: SteelVal,
         w: SteelVal,
         h: SteelVal,
         r: SteelVal,
         t: SteelVal,
         segs: SteelVal,
         color: SteelVal|
         -> SteelResult<()> {
            let _ = (
                steel_to_f32(&x)?,
                steel_to_f32(&y)?,
                steel_to_f32(&w)?,
                steel_to_f32(&h)?,
                steel_to_f32(&r)?,
                steel_to_f32(&t)?,
                steel_to_usize(&segs)?,
                steel_to_color(&color)?,
            );
            SHAPES_2D_COUNT.fetch_add(1, Ordering::Relaxed);
            Ok(())
        },
    );
    m.register_fn(
        "draw-sector",
        |x: SteelVal,
         y: SteelVal,
         r: SteelVal,
         s: SteelVal,
         e: SteelVal,
         segs: SteelVal,
         c: SteelVal|
         -> SteelResult<()> {
            let _ = (
                steel_to_f32(&x)?,
                steel_to_f32(&y)?,
                steel_to_f32(&r)?,
                steel_to_f32(&s)?,
                steel_to_f32(&e)?,
                steel_to_usize(&segs)?,
                steel_to_color(&c)?,
            );
            SHAPES_2D_COUNT.fetch_add(1, Ordering::Relaxed);
            Ok(())
        },
    );
    m.register_fn(
        "draw-ring",
        |x: SteelVal,
         y: SteelVal,
         ir: SteelVal,
         or: SteelVal,
         s: SteelVal,
         e: SteelVal,
         segs: SteelVal,
         c: SteelVal|
         -> SteelResult<()> {
            let _ = (
                steel_to_f32(&x)?,
                steel_to_f32(&y)?,
                steel_to_f32(&ir)?,
                steel_to_f32(&or)?,
                steel_to_f32(&s)?,
                steel_to_f32(&e)?,
                steel_to_usize(&segs)?,
                steel_to_color(&c)?,
            );
            SHAPES_2D_COUNT.fetch_add(1, Ordering::Relaxed);
            Ok(())
        },
    );
    m.register_fn(
        "draw-bezier-cubic",
        |p0: SteelVal,
         p1: SteelVal,
         p2: SteelVal,
         p3: SteelVal,
         segs: SteelVal,
         t: SteelVal,
         c: SteelVal|
         -> SteelResult<()> {
            let _ = (
                steel_to_vec2(&p0)?,
                steel_to_vec2(&p1)?,
                steel_to_vec2(&p2)?,
                steel_to_vec2(&p3)?,
                steel_to_usize(&segs)?,
                steel_to_f32(&t)?,
                steel_to_color(&c)?,
            );
            SHAPES_2D_COUNT.fetch_add(1, Ordering::Relaxed);
            Ok(())
        },
    );
    m.register_fn("push-transform", || {
        TRANSFORM_OPS_COUNT.fetch_add(1, Ordering::Relaxed);
    });
    m.register_fn("pop-transform", || {
        TRANSFORM_OPS_COUNT.fetch_add(1, Ordering::Relaxed);
    });
    m.register_fn("translate-2d", |x: SteelVal, y: SteelVal| -> SteelResult<()> {
        let _ = (steel_to_f32(&x)?, steel_to_f32(&y)?);
        TRANSFORM_OPS_COUNT.fetch_add(1, Ordering::Relaxed);
        Ok(())
    });
    m.register_fn("rotate-2d", |r: SteelVal| -> SteelResult<()> {
        let _ = steel_to_f32(&r)?;
        TRANSFORM_OPS_COUNT.fetch_add(1, Ordering::Relaxed);
        Ok(())
    });
    m.register_fn(
        "texture-from-rgba",
        |w: SteelVal, h: SteelVal, _rgba: SteelVal| -> SteelResult<SteelVal> {
            let _ = (steel_to_u32(&w)?, steel_to_u32(&h)?);
            TEXTURE_OPS_COUNT.fetch_add(1, Ordering::Relaxed);
            MqTexture(1).into_steelval()
        },
    );
    m.register_fn(
        "texture-set-filter!",
        |tex: SteelVal, mode: SteelVal| -> SteelResult<()> {
            let _ = (MqTexture::as_ref(&tex)?, steel_to_symbol_or_str(&mode)?);
            Ok(())
        },
    );
    m.register_fn(
        "draw-texture-ex",
        |tex: SteelVal,
         x: SteelVal,
         y: SteelVal,
         color: SteelVal,
         dest: SteelVal,
         src: SteelVal,
         rot: SteelVal,
         fx: SteelVal,
         fy: SteelVal,
         pivot: SteelVal|
         -> SteelResult<()> {
            let _ = (
                MqTexture::as_ref(&tex)?,
                steel_to_f32(&x)?,
                steel_to_f32(&y)?,
                steel_to_color(&color)?,
                steel_to_optional_vec2(&dest)?,
                steel_to_optional_rect(&src)?,
                steel_to_f32(&rot)?,
                steel_to_bool(&fx)?,
                steel_to_bool(&fy)?,
                steel_to_optional_vec2(&pivot)?,
            );
            TEXTURE_OPS_COUNT.fetch_add(1, Ordering::Relaxed);
            Ok(())
        },
    );
    m.register_fn(
        "draw-texture",
        |tex: SteelVal, x: SteelVal, y: SteelVal, color: SteelVal| -> SteelResult<()> {
            let _ = (
                MqTexture::as_ref(&tex)?,
                steel_to_f32(&x)?,
                steel_to_f32(&y)?,
                steel_to_color(&color)?,
            );
            TEXTURE_OPS_COUNT.fetch_add(1, Ordering::Relaxed);
            Ok(())
        },
    );
    m.register_fn("texture-width", |tex: SteelVal| -> SteelResult<f64> {
        let _ = MqTexture::as_ref(&tex)?;
        Ok(8.0)
    });
    m.register_fn("texture-height", |tex: SteelVal| -> SteelResult<f64> {
        let _ = MqTexture::as_ref(&tex)?;
        Ok(4.0)
    });
    m.register_fn("texture-size", |tex: SteelVal| -> SteelResult<SteelVal> {
        let _ = MqTexture::as_ref(&tex)?;
        vec2_into_steelval(Vec2::new(8.0, 4.0))
    });
    m.register_fn(
        "set-default-texture-filter!",
        |mode: SteelVal| -> SteelResult<()> {
            let _ = steel_to_symbol_or_str(&mode)?;
            Ok(())
        },
    );
    m.register_fn(
        "make-render-target",
        |w: SteelVal, h: SteelVal| -> SteelResult<SteelVal> {
            let _ = (steel_to_u32(&w)?, steel_to_u32(&h)?);
            MqRenderTarget(1).into_steelval()
        },
    );
    m.register_fn(
        "render-target-texture",
        |rt: SteelVal| -> SteelResult<SteelVal> {
            let _ = MqRenderTarget::as_ref(&rt)?;
            MqTexture(2).into_steelval()
        },
    );
    m.register_fn(
        "render-target-size",
        |rt: SteelVal| -> SteelResult<SteelVal> {
            let _ = MqRenderTarget::as_ref(&rt)?;
            vec2_into_steelval(Vec2::new(320.0, 200.0))
        },
    );
    m.register_fn(
        "draw-triangle",
        |v1: SteelVal, v2: SteelVal, v3: SteelVal, c: SteelVal| -> SteelResult<()> {
            let _ = (
                steel_to_vec2(&v1)?,
                steel_to_vec2(&v2)?,
                steel_to_vec2(&v3)?,
                steel_to_color(&c)?,
            );
            SHAPES_2D_COUNT.fetch_add(1, Ordering::Relaxed);
            Ok(())
        },
    );
    m.register_fn(
        "draw-triangle-lines",
        |v1: SteelVal, v2: SteelVal, v3: SteelVal, t: SteelVal, c: SteelVal| -> SteelResult<()> {
            let _ = (
                steel_to_vec2(&v1)?,
                steel_to_vec2(&v2)?,
                steel_to_vec2(&v3)?,
                steel_to_f32(&t)?,
                steel_to_color(&c)?,
            );
            SHAPES_2D_COUNT.fetch_add(1, Ordering::Relaxed);
            Ok(())
        },
    );
    m.register_fn(
        "draw-ellipse",
        |x: SteelVal, y: SteelVal, w: SteelVal, h: SteelVal, rot: SteelVal, c: SteelVal| -> SteelResult<()> {
            let _ = (
                steel_to_f32(&x)?,
                steel_to_f32(&y)?,
                steel_to_f32(&w)?,
                steel_to_f32(&h)?,
                steel_to_f32(&rot)?,
                steel_to_color(&c)?,
            );
            SHAPES_2D_COUNT.fetch_add(1, Ordering::Relaxed);
            Ok(())
        },
    );
    m.register_fn(
        "draw-ellipse-lines",
        |x: SteelVal,
         y: SteelVal,
         w: SteelVal,
         h: SteelVal,
         rot: SteelVal,
         t: SteelVal,
         c: SteelVal|
         -> SteelResult<()> {
            let _ = (
                steel_to_f32(&x)?,
                steel_to_f32(&y)?,
                steel_to_f32(&w)?,
                steel_to_f32(&h)?,
                steel_to_f32(&rot)?,
                steel_to_f32(&t)?,
                steel_to_color(&c)?,
            );
            SHAPES_2D_COUNT.fetch_add(1, Ordering::Relaxed);
            Ok(())
        },
    );
    m.register_fn(
        "draw-arc",
        |x: SteelVal,
         y: SteelVal,
         sides: SteelVal,
         r: SteelVal,
         rot: SteelVal,
         t: SteelVal,
         arc: SteelVal,
         c: SteelVal|
         -> SteelResult<()> {
            let _ = (
                steel_to_f32(&x)?,
                steel_to_f32(&y)?,
                steel_to_u8(&sides)?,
                steel_to_f32(&r)?,
                steel_to_f32(&rot)?,
                steel_to_f32(&t)?,
                steel_to_f32(&arc)?,
                steel_to_color(&c)?,
            );
            SHAPES_2D_COUNT.fetch_add(1, Ordering::Relaxed);
            Ok(())
        },
    );
    m.register_fn(
        "draw-polyline",
        |pts: SteelVal, t: SteelVal, c: SteelVal| -> SteelResult<()> {
            let _ = (
                steel_to_vec2_list(&pts)?,
                steel_to_f32(&t)?,
                steel_to_color(&c)?,
            );
            SHAPES_2D_COUNT.fetch_add(1, Ordering::Relaxed);
            Ok(())
        },
    );
    m.register_fn(
        "draw-bezier-quad",
        |p0: SteelVal,
         p1: SteelVal,
         p2: SteelVal,
         segs: SteelVal,
         t: SteelVal,
         c: SteelVal|
         -> SteelResult<()> {
            let _ = (
                steel_to_vec2(&p0)?,
                steel_to_vec2(&p1)?,
                steel_to_vec2(&p2)?,
                steel_to_usize(&segs)?,
                steel_to_f32(&t)?,
                steel_to_color(&c)?,
            );
            SHAPES_2D_COUNT.fetch_add(1, Ordering::Relaxed);
            Ok(())
        },
    );
    m.register_fn("scale-2d", |sx: SteelVal, sy: SteelVal| -> SteelResult<()> {
        let _ = (steel_to_f32(&sx)?, steel_to_f32(&sy)?);
        TRANSFORM_OPS_COUNT.fetch_add(1, Ordering::Relaxed);
        Ok(())
    });
    m.register_fn("reset-transform", || {
        TRANSFORM_OPS_COUNT.fetch_add(1, Ordering::Relaxed);
    });
    m.register_fn(
        "set-scissor-rect",
        |x: SteelVal, y: SteelVal, w: SteelVal, h: SteelVal| -> SteelResult<()> {
            let _ = (
                steel_to_i32(&x)?,
                steel_to_i32(&y)?,
                steel_to_i32(&w)?,
                steel_to_i32(&h)?,
            );
            Ok(())
        },
    );
    m.register_fn("clear-scissor-rect", || {});
    m.register_fn(
        "camera-2d-world->screen",
        |cam: SteelVal, pt: SteelVal| -> SteelResult<SteelVal> {
            let _ = MqCamera2D::as_ref(&cam)?;
            vec2_into_steelval(steel_to_vec2(&pt)?)
        },
    );
    m.register_fn(
        "camera-2d-screen->world",
        |cam: SteelVal, pt: SteelVal| -> SteelResult<SteelVal> {
            let _ = MqCamera2D::as_ref(&cam)?;
            vec2_into_steelval(steel_to_vec2(&pt)?)
        },
    );
    m.register_fn(
        "load-material",
        |_v: SteelVal, _f: SteelVal, _u: SteelVal, _t: SteelVal| -> SteelResult<SteelVal> {
            MqMaterial(1).into_steelval()
        },
    );
    m.register_fn(
        "material-set-uniform-f32!",
        |mat: SteelVal, name: SteelVal, v: SteelVal| -> SteelResult<()> {
            let _ = (
                MqMaterial::as_ref(&mat)?,
                steel_to_symbol_or_str(&name)?,
                steel_to_f32(&v)?,
            );
            Ok(())
        },
    );
    m.register_fn(
        "material-set-uniform-vec2!",
        |mat: SteelVal, name: SteelVal, v: SteelVal| -> SteelResult<()> {
            let _ = (
                MqMaterial::as_ref(&mat)?,
                steel_to_symbol_or_str(&name)?,
                steel_to_vec2(&v)?,
            );
            Ok(())
        },
    );
    m.register_fn(
        "material-set-uniform-vec3!",
        |mat: SteelVal, name: SteelVal, v: SteelVal| -> SteelResult<()> {
            let _ = (
                MqMaterial::as_ref(&mat)?,
                steel_to_symbol_or_str(&name)?,
                steel_to_vec3(&v)?,
            );
            Ok(())
        },
    );
    m.register_fn(
        "material-set-uniform-vec4!",
        |mat: SteelVal, name: SteelVal, v: SteelVal| -> SteelResult<()> {
            let _ = (
                MqMaterial::as_ref(&mat)?,
                steel_to_symbol_or_str(&name)?,
                steel_to_color(&v)?,
            );
            Ok(())
        },
    );
    m.register_fn(
        "material-set-texture!",
        |mat: SteelVal, name: SteelVal, tex: SteelVal| -> SteelResult<()> {
            let _ = (
                MqMaterial::as_ref(&mat)?,
                steel_to_symbol_or_str(&name)?,
                MqTexture::as_ref(&tex)?,
            );
            Ok(())
        },
    );
    m.register_fn("use-material", |mat: SteelVal| -> SteelResult<()> {
        let _ = MqMaterial::as_ref(&mat)?;
        Ok(())
    });
    m.register_fn("use-default-material", || {});
    m.register_fn(
        "draw-text-ex",
        |_txt: String,
         x: SteelVal,
         y: SteelVal,
         _font: SteelVal,
         sz: SteelVal,
         sc: SteelVal,
         rot: SteelVal,
         c: SteelVal|
         -> SteelResult<()> {
            let _ = (
                steel_to_f32(&x)?,
                steel_to_f32(&y)?,
                steel_to_f32(&sz)?,
                steel_to_f32(&sc)?,
                steel_to_f32(&rot)?,
                steel_to_color(&c)?,
            );
            TEXT_OPS_COUNT.fetch_add(1, Ordering::Relaxed);
            Ok(())
        },
    );
    m.register_fn(
        "draw-multiline-text",
        |_txt: String,
         x: SteelVal,
         y: SteelVal,
         sz: SteelVal,
         lf: SteelVal,
         c: SteelVal|
         -> SteelResult<()> {
            let _ = (
                steel_to_f32(&x)?,
                steel_to_f32(&y)?,
                steel_to_f32(&sz)?,
                steel_to_optional_f32(&lf)?,
                steel_to_color(&c)?,
            );
            TEXT_OPS_COUNT.fetch_add(1, Ordering::Relaxed);
            Ok(())
        },
    );
    m.register_fn(
        "draw-multiline-text-ex",
        |_txt: String,
         x: SteelVal,
         y: SteelVal,
         _font: SteelVal,
         sz: SteelVal,
         lf: SteelVal,
         c: SteelVal|
         -> SteelResult<()> {
            let _ = (
                steel_to_f32(&x)?,
                steel_to_f32(&y)?,
                steel_to_f32(&sz)?,
                steel_to_optional_f32(&lf)?,
                steel_to_color(&c)?,
            );
            TEXT_OPS_COUNT.fetch_add(1, Ordering::Relaxed);
            Ok(())
        },
    );
    m.register_fn(
        "measure-text",
        |text: String, font_size: SteelVal| -> SteelResult<SteelVal> {
            let sz = steel_to_f32(&font_size)?;
            Ok(SteelVal::ListV(
                vec![
                    SteelVal::NumV(text.len() as f64 * sz as f64 * 0.5),
                    SteelVal::NumV(sz as f64),
                    SteelVal::NumV(sz as f64 * 0.8),
                ]
                .into(),
            ))
        },
    );
    m.register_fn(
        "measure-text-ex",
        |text: String, _font: SteelVal, font_size: SteelVal, scale: SteelVal| -> SteelResult<SteelVal> {
            let sz = steel_to_f32(&font_size)? * steel_to_f32(&scale)?;
            Ok(SteelVal::ListV(
                vec![
                    SteelVal::NumV(text.len() as f64 * sz as f64 * 0.5),
                    SteelVal::NumV(sz as f64),
                    SteelVal::NumV(sz as f64 * 0.8),
                ]
                .into(),
            ))
        },
    );
    m.register_fn("screen-dpi-scale", || -> f64 { 1.0 });
    m.register_fn("is-quit-requested?", || -> bool { false });
    m.register_fn("set-fullscreen", |_fs: SteelVal| {});
    m.register_fn("show-mouse", |_show: SteelVal| {});
    m.register_fn("set-cursor-grab", |_grab: SteelVal| {});
    m.register_fn("is-any-key-down?", || -> bool { false });
    m.register_fn("get-last-key-pressed", || -> SteelVal {
        SteelVal::BoolV(false)
    });
    m.register_fn("get-char-pressed", || -> SteelVal { SteelVal::BoolV(false) });
    m.register_fn("is-key-released?", |_k: SteelVal| -> bool { false });
    m.register_fn("is-mouse-button-released?", |_b: SteelVal| -> bool { false });
    m.register_fn("mouse-position-local", || -> SteelResult<SteelVal> {
        vec2_into_steelval(Vec2::new(0.0, 0.0))
    });
    m.register_fn("console-log", |_val: SteelVal| {});
    m.register_fn(
        "text-input-open!",
        |placeholder: SteelVal, initial: SteelVal| -> SteelResult<()> {
            let ph = match &placeholder {
                SteelVal::BoolV(false) | SteelVal::Void => String::new(),
                SteelVal::StringV(s) => s.as_str().to_owned(),
                SteelVal::SymbolV(s) => s.as_str().to_owned(),
                other => other.to_string(),
            };
            let init = match &initial {
                SteelVal::BoolV(false) | SteelVal::Void => String::new(),
                SteelVal::StringV(s) => s.as_str().to_owned(),
                SteelVal::SymbolV(s) => s.as_str().to_owned(),
                other => other.to_string(),
            };
            scheme_3d::runtime::text_input::open(ph, init);
            Ok(())
        },
    );
    m.register_fn("text-input-close!", || {
        scheme_3d::runtime::text_input::close();
    });
    m.register_fn("text-input-active?", || -> bool {
        scheme_3d::runtime::text_input::is_active()
    });
    m.register_fn("text-input-value", || -> SteelVal {
        SteelVal::StringV(scheme_3d::runtime::text_input::current_text().into())
    });
    m.register_fn("poll-text-events", || -> SteelVal {
        let events = scheme_3d::runtime::text_input::drain_events();
        let list: Vec<SteelVal> = events
            .into_iter()
            .map(|ev| {
                SteelVal::ListV(
                    vec![
                        SteelVal::SymbolV(ev.kind.as_symbol().into()),
                        SteelVal::StringV(ev.text.into()),
                    ]
                    .into(),
                )
            })
            .collect();
        SteelVal::ListV(list.into())
    });

    // --- Extended 3D transforms, primitives, meshes, lighting, and ray projection ---
    m.register_fn("push-transform-3d", || {
        TRANSFORM_OPS_COUNT.fetch_add(1, Ordering::Relaxed);
    });
    m.register_fn("pop-transform-3d", || {
        TRANSFORM_OPS_COUNT.fetch_add(1, Ordering::Relaxed);
    });
    m.register_fn("reset-transform-3d", || {
        TRANSFORM_OPS_COUNT.fetch_add(1, Ordering::Relaxed);
    });
    m.register_fn(
        "translate-3d",
        |x: SteelVal, y: SteelVal, z: SteelVal| -> SteelResult<()> {
            let _ = (steel_to_f32(&x)?, steel_to_f32(&y)?, steel_to_f32(&z)?);
            Ok(())
        },
    );
    m.register_fn("rotate-x", |r: SteelVal| -> SteelResult<()> {
        let _ = steel_to_f32(&r)?;
        Ok(())
    });
    m.register_fn("rotate-y", |r: SteelVal| -> SteelResult<()> {
        let _ = steel_to_f32(&r)?;
        Ok(())
    });
    m.register_fn("rotate-z", |r: SteelVal| -> SteelResult<()> {
        let _ = steel_to_f32(&r)?;
        Ok(())
    });
    m.register_fn(
        "rotate-axis-angle",
        |a: SteelVal, r: SteelVal| -> SteelResult<()> {
            let _ = (steel_to_vec3(&a)?, steel_to_f32(&r)?);
            Ok(())
        },
    );
    m.register_fn(
        "scale-3d",
        |x: SteelVal, y: SteelVal, z: SteelVal| -> SteelResult<()> {
            let _ = (steel_to_f32(&x)?, steel_to_f32(&y)?, steel_to_f32(&z)?);
            Ok(())
        },
    );
    m.register_fn(
        "draw-cube-textured",
        |p: SteelVal, s: SteelVal, _t: SteelVal, c: SteelVal| -> SteelResult<()> {
            let _ = (steel_to_vec3(&p)?, steel_to_vec3(&s)?, steel_to_color(&c)?);
            MODELS_3D_COUNT.fetch_add(1, Ordering::Relaxed);
            Ok(())
        },
    );
    m.register_fn(
        "draw-sphere-textured",
        |p: SteelVal, r: SteelVal, _t: SteelVal, c: SteelVal| -> SteelResult<()> {
            let _ = (steel_to_vec3(&p)?, steel_to_f32(&r)?, steel_to_color(&c)?);
            MODELS_3D_COUNT.fetch_add(1, Ordering::Relaxed);
            Ok(())
        },
    );
    m.register_fn(
        "draw-cylinder-textured",
        |p: SteelVal, rt: SteelVal, rb: SteelVal, h: SteelVal, _t: SteelVal, c: SteelVal| -> SteelResult<()> {
            let _ = (
                steel_to_vec3(&p)?,
                steel_to_f32(&rt)?,
                steel_to_f32(&rb)?,
                steel_to_f32(&h)?,
                steel_to_color(&c)?,
            );
            MODELS_3D_COUNT.fetch_add(1, Ordering::Relaxed);
            Ok(())
        },
    );
    m.register_fn(
        "draw-plane-textured",
        |p: SteelVal, s: SteelVal, _t: SteelVal, c: SteelVal| -> SteelResult<()> {
            let _ = (steel_to_vec3(&p)?, steel_to_vec2(&s)?, steel_to_color(&c)?);
            MODELS_3D_COUNT.fetch_add(1, Ordering::Relaxed);
            Ok(())
        },
    );
    m.register_fn(
        "draw-cone",
        |p: SteelVal, r: SteelVal, h: SteelVal, sides: SteelVal, c: SteelVal| -> SteelResult<()> {
            let _ = (
                steel_to_vec3(&p)?,
                steel_to_f32(&r)?,
                steel_to_f32(&h)?,
                steel_to_usize(&sides)?,
                steel_to_color(&c)?,
            );
            MODELS_3D_COUNT.fetch_add(1, Ordering::Relaxed);
            Ok(())
        },
    );
    m.register_fn(
        "draw-cone-wires",
        |p: SteelVal, r: SteelVal, h: SteelVal, sides: SteelVal, c: SteelVal| -> SteelResult<()> {
            let _ = (
                steel_to_vec3(&p)?,
                steel_to_f32(&r)?,
                steel_to_f32(&h)?,
                steel_to_usize(&sides)?,
                steel_to_color(&c)?,
            );
            MODELS_3D_COUNT.fetch_add(1, Ordering::Relaxed);
            Ok(())
        },
    );
    m.register_fn(
        "draw-grid-ex",
        |s: SteelVal, sp: SteelVal, ac: SteelVal, oc: SteelVal, ctr: SteelVal, rot: SteelVal| -> SteelResult<()> {
            let _ = (
                steel_to_u32(&s)?,
                steel_to_f32(&sp)?,
                steel_to_color(&ac)?,
                steel_to_color(&oc)?,
                steel_to_vec3(&ctr)?,
                steel_to_vec3(&rot)?,
            );
            MODELS_3D_COUNT.fetch_add(1, Ordering::Relaxed);
            Ok(())
        },
    );
    m.register_fn(
        "draw-affine-parallelogram",
        |o: SteelVal, e1: SteelVal, e2: SteelVal, _t: SteelVal, c: SteelVal| -> SteelResult<()> {
            let _ = (
                steel_to_vec3(&o)?,
                steel_to_vec3(&e1)?,
                steel_to_vec3(&e2)?,
                steel_to_color(&c)?,
            );
            MODELS_3D_COUNT.fetch_add(1, Ordering::Relaxed);
            Ok(())
        },
    );
    m.register_fn(
        "draw-affine-parallelepiped",
        |o: SteelVal,
         e1: SteelVal,
         e2: SteelVal,
         e3: SteelVal,
         _t: SteelVal,
         c: SteelVal|
         -> SteelResult<()> {
            let _ = (
                steel_to_vec3(&o)?,
                steel_to_vec3(&e1)?,
                steel_to_vec3(&e2)?,
                steel_to_vec3(&e3)?,
                steel_to_color(&c)?,
            );
            MODELS_3D_COUNT.fetch_add(1, Ordering::Relaxed);
            Ok(())
        },
    );
    m.register_fn("draw-mesh", |mesh: SteelVal| -> SteelResult<()> {
        let _ = MqMesh::as_ref(&mesh)?;
        MODELS_3D_COUNT.fetch_add(1, Ordering::Relaxed);
        Ok(())
    });
    m.register_fn("make-lit-material", || -> SteelResult<SteelVal> {
        MqMaterial(2).into_steelval()
    });
    m.register_fn(
        "load-material-ex",
        |_v: SteelVal,
         _f: SteelVal,
         _u: SteelVal,
         _t: SteelVal,
         _dt: SteelVal,
         _dw: SteelVal,
         _cf: SteelVal,
         _bl: SteelVal|
         -> SteelResult<SteelVal> { MqMaterial(3).into_steelval() },
    );
    m.register_fn(
        "lit-material-set-light!",
        |mat: SteelVal,
         dir: SteelVal,
         _lc: SteelVal,
         _ac: SteelVal,
         cp: SteelVal,
         sh: SteelVal|
         -> SteelResult<()> {
            let _ = (
                MqMaterial::as_ref(&mat)?,
                steel_to_vec3(&dir)?,
                steel_to_vec3(&cp)?,
                steel_to_f32(&sh)?,
            );
            Ok(())
        },
    );
    m.register_fn(
        "camera-3d-world->screen",
        |cam: SteelVal, pt: SteelVal| -> SteelResult<SteelVal> {
            let c = MqCamera3D::as_ref(&cam)?;
            vec2_into_steelval(c.world_to_screen(steel_to_vec3(&pt)?, 1280.0, 720.0))
        },
    );
    m.register_fn(
        "draw-sphere-ex",
        |c: SteelVal,
         r: SteelVal,
         rings: SteelVal,
         slices: SteelVal,
         wires: SteelVal,
         col: SteelVal|
         -> SteelResult<()> {
            let _ = (
                steel_to_vec3(&c)?,
                steel_to_f32(&r)?,
                steel_to_usize(&rings)?,
                steel_to_usize(&slices)?,
                steel_to_bool(&wires)?,
                steel_to_color(&col)?,
            );
            MODELS_3D_COUNT.fetch_add(1, Ordering::Relaxed);
            Ok(())
        },
    );
    m.register_fn(
        "draw-cylinder-ex",
        |p: SteelVal,
         rt: SteelVal,
         rb: SteelVal,
         h: SteelVal,
         sides: SteelVal,
         wires: SteelVal,
         col: SteelVal|
         -> SteelResult<()> {
            let _ = (
                steel_to_vec3(&p)?,
                steel_to_f32(&rt)?,
                steel_to_f32(&rb)?,
                steel_to_f32(&h)?,
                steel_to_usize(&sides)?,
                steel_to_bool(&wires)?,
                steel_to_color(&col)?,
            );
            MODELS_3D_COUNT.fetch_add(1, Ordering::Relaxed);
            Ok(())
        },
    );
    m.register_fn(
        "camera-3d-screen->ray",
        |cam: SteelVal, pt: SteelVal| -> SteelResult<SteelVal> {
            let c = MqCamera3D::as_ref(&cam)?;
            let (origin, dir) = c.screen_to_ray(steel_to_vec2(&pt)?, 1280.0, 720.0);
            Ok(SteelVal::ListV(
                vec![vec3_into_steelval(origin)?, vec3_into_steelval(dir)?].into(),
            ))
        },
    );

    m
}

#[test]
fn test_all_ten_3d_topic_examples_end_to_end() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    for rel in [
        "examples/3d_transforms_and_textures",
        "examples/3d_custom_mesh_and_obj",
        "examples/3d_lighting_and_pipeline",
        "examples/3d_picking_and_collision",
        "examples/3d_render_target_pip",
        "examples/3d_primitives_gallery",
        "examples/3d_camera_projections",
        "examples/3d_solar_system",
        "examples/3d_fps_camera_arena",
        "examples/3d_procedural_city",
    ] {
        let script_dir = manifest_dir.join(rel);
        let config = RuntimeConfig::new(script_dir).with_watch(false);
        let mut host = ScriptHost::load(config, PRELUDE_SCM, build_headless_test_module)
            .unwrap_or_else(|e| panic!("failed to load {rel}: {e}"));

        host.update(0.016)
            .unwrap_or_else(|e| panic!("{rel} update failed: {e}"));
        host.draw()
            .unwrap_or_else(|e| panic!("{rel} draw failed: {e}"));
        assert!(
            host.last_error().is_none(),
            "{rel} had error: {:?}",
            host.last_error()
        );

        match host.try_reload() {
            ReloadStatus::Reloaded => {}
            other => panic!("{rel} expected Reloaded, got {other:?}"),
        }
        host.update(0.016)
            .unwrap_or_else(|e| panic!("{rel} post-reload update failed: {e}"));
        host.draw()
            .unwrap_or_else(|e| panic!("{rel} post-reload draw failed: {e}"));
        assert!(host.last_error().is_none());
    }
}

#[test]
fn test_all_ten_new_2d_examples_end_to_end() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    for rel in [
        "examples/2d_shapes_gallery",
        "examples/2d_transforms_and_scissor",
        "examples/2d_camera_world",
        "examples/2d_sprites_and_tilemap",
        "examples/2d_render_target_minimap",
        "examples/2d_collision_sandbox",
        "examples/2d_shader_effects",
        "examples/2d_particles_and_easing",
        "examples/2d_input_text_and_window",
        "examples/2d_arcade_breakout",
    ] {
        let script_dir = manifest_dir.join(rel);
        let config = RuntimeConfig::new(script_dir).with_watch(false);
        let mut host = ScriptHost::load(config, PRELUDE_SCM, build_headless_test_module)
            .unwrap_or_else(|e| panic!("failed to load {rel}: {e}"));

        host.update(0.016)
            .unwrap_or_else(|e| panic!("{rel} update failed: {e}"));
        host.draw()
            .unwrap_or_else(|e| panic!("{rel} draw failed: {e}"));
        assert!(
            host.last_error().is_none(),
            "{rel} had error: {:?}",
            host.last_error()
        );

        match host.try_reload() {
            ReloadStatus::Reloaded => {}
            other => panic!("{rel} expected Reloaded, got {other:?}"),
        }
        host.update(0.016)
            .unwrap_or_else(|e| panic!("{rel} post-reload update failed: {e}"));
        host.draw()
            .unwrap_or_else(|e| panic!("{rel} post-reload draw failed: {e}"));
        assert!(host.last_error().is_none());
    }
}

#[test]
fn test_example_2d_hello_end_to_end() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let script_dir = manifest_dir.join("examples/2d_hello");

    let before_clear = CLEAR_BG_COUNT.load(Ordering::Relaxed);
    let before_shapes = SHAPES_2D_COUNT.load(Ordering::Relaxed);
    let before_text = TEXT_OPS_COUNT.load(Ordering::Relaxed);

    let config = RuntimeConfig::new(script_dir).with_watch(false);
    let mut host = ScriptHost::load(config, PRELUDE_SCM, build_headless_test_module)
        .expect("failed to load examples/2d_hello");

    host.update(0.016).expect("2d_hello update failed");
    host.draw().expect("2d_hello draw failed");

    assert!(host.last_error().is_none());
    assert!(CLEAR_BG_COUNT.load(Ordering::Relaxed) > before_clear);
    assert!(SHAPES_2D_COUNT.load(Ordering::Relaxed) >= before_shapes + 5);
    assert!(TEXT_OPS_COUNT.load(Ordering::Relaxed) >= before_text + 3);
}

#[test]
fn test_example_2d_engine_end_to_end_and_hot_reload() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let script_dir = manifest_dir.join("examples/2d_engine");

    let before_shapes = SHAPES_2D_COUNT.load(Ordering::Relaxed);
    let before_textures = TEXTURE_OPS_COUNT.load(Ordering::Relaxed);
    let before_transforms = TRANSFORM_OPS_COUNT.load(Ordering::Relaxed);

    let config = RuntimeConfig::new(script_dir).with_watch(false);
    let mut host = ScriptHost::load(config, PRELUDE_SCM, build_headless_test_module)
        .expect("failed to load examples/2d_engine");

    assert!(host.persist_store().contains("sprite"));
    assert!(host.persist_store().contains("player"));

    host.update(0.016).expect("2d_engine update failed");
    host.draw().expect("2d_engine draw failed");

    assert!(host.last_error().is_none());
    assert!(SHAPES_2D_COUNT.load(Ordering::Relaxed) >= before_shapes + 12);
    assert!(TEXTURE_OPS_COUNT.load(Ordering::Relaxed) >= before_textures + 2);
    assert!(TRANSFORM_OPS_COUNT.load(Ordering::Relaxed) >= before_transforms + 4);

    match host.try_reload() {
        ReloadStatus::Reloaded => {}
        other => panic!("expected Reloaded on examples/2d_engine, got {other:?}"),
    }
    host.update(0.016)
        .expect("2d_engine post-reload update failed");
    host.draw().expect("2d_engine post-reload draw failed");
    assert!(host.last_error().is_none());
}

#[test]
fn test_example_3d_basic_multi_module_and_camera_scope() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let script_dir = manifest_dir.join("examples/3d_basic");

    let before_clear = CLEAR_BG_COUNT.load(Ordering::Relaxed);
    let before_cam = CAMERA_OPS_COUNT.load(Ordering::Relaxed);
    let before_models = MODELS_3D_COUNT.load(Ordering::Relaxed);
    let before_text = TEXT_OPS_COUNT.load(Ordering::Relaxed);

    let config = RuntimeConfig::new(script_dir).with_watch(false);
    let mut host = ScriptHost::load(config, PRELUDE_SCM, build_headless_test_module)
        .expect("failed to load examples/3d_basic");

    // Verify init populated PersistStore
    assert!(host.persist_store().contains("cam-yaw"));
    assert!(host.persist_store().contains("cam-pitch"));
    assert!(host.persist_store().contains("cam-dist"));

    // Simulate two frames of update + draw
    host.update(0.05).expect("3d_basic frame 1 update failed");
    host.draw().expect("3d_basic frame 1 draw failed");
    host.update(0.05).expect("3d_basic frame 2 update failed");
    host.draw().expect("3d_basic frame 2 draw failed");

    assert!(host.last_error().is_none());
    assert!(CLEAR_BG_COUNT.load(Ordering::Relaxed) >= before_clear + 2);
    // with-camera-3d calls push-camera-state, set-camera-3d, pop-camera-state each frame
    assert!(CAMERA_OPS_COUNT.load(Ordering::Relaxed) >= before_cam + 6);
    assert!(MODELS_3D_COUNT.load(Ordering::Relaxed) >= before_models + 16);
    assert!(TEXT_OPS_COUNT.load(Ordering::Relaxed) >= before_text + 10);

    // Force a hot reload and verify state is preserved across Engine rebuilds
    match host.try_reload() {
        ReloadStatus::Reloaded => {}
        other => panic!("expected Reloaded on examples/3d_basic, got {other:?}"),
    }
    host.update(0.05).expect("3d_basic post-reload update failed");
    host.draw().expect("3d_basic post-reload draw failed");
    assert!(host.last_error().is_none());
}

#[test]
fn test_all_four_new_text_input_examples_end_to_end() {
    use scheme_3d::runtime::text_input::{self, TextInputEventKind};

    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

    // 1. 2d_text_chat_and_commands (on-text-input callback + slash commands)
    {
        text_input::reset();
        let config =
            RuntimeConfig::new(manifest_dir.join("examples/2d_text_chat_and_commands")).with_watch(false);
        let mut host = ScriptHost::load(config, PRELUDE_SCM, build_headless_test_module)
            .expect("failed to load examples/2d_text_chat_and_commands");
        text_input::open("cmd", "");
        text_input::push_event(TextInputEventKind::Submit, "/color gold".to_string());
        text_input::push_event(TextInputEventKind::Submit, "你好 scheme_3d".to_string());
        host.update(0.016).expect("chat update failed");
        host.draw().expect("chat draw failed");
        assert!(host.last_error().is_none());
        assert_eq!(host.try_reload(), ReloadStatus::Reloaded);
        host.draw().expect("chat post-reload draw failed");
    }

    // 2. 2d_text_input_polling_form (poll-text-events polling mode)
    {
        text_input::reset();
        let config =
            RuntimeConfig::new(manifest_dir.join("examples/2d_text_input_polling_form")).with_watch(false);
        let mut host = ScriptHost::load(config, PRELUDE_SCM, build_headless_test_module)
            .expect("failed to load examples/2d_text_input_polling_form");
        host.eval_snippet("(start-edit! 'name \"Player Name\")").unwrap();
        text_input::push_event(TextInputEventKind::Submit, "Alice".to_string());
        host.update(0.016).expect("polling form update failed");
        host.draw().expect("polling form draw failed");
        assert!(host.last_error().is_none());
        assert_eq!(
            host.persist_store().get("name"),
            Some(scheme_3d::PersistValue::String("Alice".to_string()))
        );
    }

    // 3. 2d_live_notepad_canvas (click-to-place sticky notes + PersistStore)
    {
        text_input::reset();
        let config =
            RuntimeConfig::new(manifest_dir.join("examples/2d_live_notepad_canvas")).with_watch(false);
        let mut host = ScriptHost::load(config, PRELUDE_SCM, build_headless_test_module)
            .expect("failed to load examples/2d_live_notepad_canvas");
        host.eval_snippet("(state-set! 'pending-pos '(300.0 300.0))").unwrap();
        text_input::open("note", "");
        text_input::push_event(TextInputEventKind::Submit, "买牛奶".to_string());
        host.update(0.016).expect("notepad update failed");
        host.draw().expect("notepad draw failed");
        assert!(host.last_error().is_none());
        assert_eq!(host.try_reload(), ReloadStatus::Reloaded);
        host.draw().expect("notepad post-reload draw failed");
    }

    // 4. 3d_command_sandbox (3D scene controlled via on-text-input)
    {
        text_input::reset();
        let config =
            RuntimeConfig::new(manifest_dir.join("examples/3d_command_sandbox")).with_watch(false);
        let mut host = ScriptHost::load(config, PRELUDE_SCM, build_headless_test_module)
            .expect("failed to load examples/3d_command_sandbox");
        text_input::open("cmd", "");
        text_input::push_event(TextInputEventKind::Submit, "torus".to_string());
        text_input::push_event(TextInputEventKind::Submit, "cam top".to_string());
        host.update(0.016).expect("3d command update failed");
        host.draw().expect("3d command draw failed");
        assert!(host.last_error().is_none());
        assert_eq!(host.try_reload(), ReloadStatus::Reloaded);
        host.draw().expect("3d command post-reload draw failed");
    }
}
