pub mod bindings;
pub mod module;
pub mod runtime;
#[cfg(all(feature = "serve", not(target_arch = "wasm32")))]
pub mod serve;
pub mod types;

pub use macroquad;
pub use steel;

pub use module::{build_macroquad_module, PRELUDE_SCM};
pub use runtime::{
    run_web_hot_reload_loop, FrameErrorState, HostExtension, ModuleBuilder, PersistStore,
    PersistValue, ProjectSources, ReloadStatus, RuntimeConfig, ScriptHost, ScriptWatcher,
    TextInputEvent, TextInputEventKind, WebHotReloadBridge, WebReloadCommand,
};
pub use types::{
    MqCamera2D, MqCamera3D, MqColor, MqFont, MqMaterial, MqMesh, MqProjection, MqRect,
    MqRenderTarget, MqTexture, MqVec2, MqVec3,
};
