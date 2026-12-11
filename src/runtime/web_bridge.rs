use std::cell::RefCell;
use std::collections::HashMap;
use std::path::PathBuf;

use macroquad::color::Color;
use macroquad::text::{draw_multiline_text, draw_text};
use macroquad::time::get_frame_time;
use macroquad::window::{clear_background, next_frame, screen_height, screen_width};

use crate::runtime::assets;
use crate::runtime::loader::ProjectSources;
use crate::runtime::{HostExtension, ModuleBuilder, ReloadStatus, ScriptHost};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WebReloadCommand {
    Reload,
    HardReset,
}

#[derive(Clone, Debug)]
struct WebProjectState {
    entry_file: String,
    scm_files: HashMap<String, String>,
    pending: Option<WebReloadCommand>,
}

impl Default for WebProjectState {
    fn default() -> Self {
        Self {
            entry_file: "main.scm".to_string(),
            scm_files: HashMap::new(),
            pending: None,
        }
    }
}

fn normalize_rel_path(raw: &str) -> String {
    let norm = raw.replace('\\', "/");
    norm.strip_prefix("./").unwrap_or(&norm).to_string()
}

impl WebProjectState {
    fn set_entry(&mut self, entry: &str) {
        let norm = normalize_rel_path(entry);
        if !norm.is_empty() {
            self.entry_file = norm;
        }
    }

    fn set_scm(&mut self, path: &str, source: String) {
        let norm = normalize_rel_path(path);
        if !norm.is_empty() {
            self.scm_files.insert(norm, source);
        }
    }

    fn remove_scm(&mut self, path: &str) {
        let norm = normalize_rel_path(path);
        self.scm_files.remove(&norm);
    }

    fn enqueue(&mut self, cmd: WebReloadCommand) {
        // HardReset takes priority over Reload if both arrive before the next frame.
        self.pending = match (self.pending, cmd) {
            (Some(WebReloadCommand::HardReset), WebReloadCommand::Reload) => {
                Some(WebReloadCommand::HardReset)
            }
            _ => Some(cmd),
        };
    }

    fn build_sources(&self) -> Result<ProjectSources, String> {
        let entry_source = self.scm_files.get(&self.entry_file).cloned().ok_or_else(|| {
            format!(
                "Entry script '{}' has not been synced from the dev server yet",
                self.entry_file
            )
        })?;

        let mut virtual_modules = HashMap::with_capacity(self.scm_files.len() * 2);
        for (rel_path, src) in &self.scm_files {
            virtual_modules.insert(rel_path.clone(), src.clone());
            if let Some(stem) = rel_path.strip_suffix(".scm") {
                virtual_modules.insert(stem.to_string(), src.clone());
            }
        }

        Ok(ProjectSources {
            root_dir: PathBuf::from("web-dev"),
            entry_path: PathBuf::from(&self.entry_file),
            entry_source,
            virtual_modules,
        })
    }
}

thread_local! {
    static WEB_STATE: RefCell<WebProjectState> = RefCell::new(WebProjectState::default());
}

/// Bridge between browser JavaScript (WebSocket / HTTP fetch) and the in-WASM `ScriptHost`.
pub struct WebHotReloadBridge;

impl WebHotReloadBridge {
    pub fn set_entry(entry: &str) {
        WEB_STATE.with(|s| s.borrow_mut().set_entry(entry));
    }

    pub fn set_scm(path: &str, source: impl Into<String>) {
        WEB_STATE.with(|s| s.borrow_mut().set_scm(path, source.into()));
    }

    pub fn remove_scm(path: &str) {
        WEB_STATE.with(|s| s.borrow_mut().remove_scm(path));
    }

    pub fn set_asset(path: &str, bytes: Vec<u8>) {
        assets::set_memory_asset(path, bytes);
    }

    pub fn remove_asset(path: &str) {
        let _ = assets::remove_memory_asset(path);
    }

    pub fn trigger_reload() {
        WEB_STATE.with(|s| s.borrow_mut().enqueue(WebReloadCommand::Reload));
    }

    pub fn trigger_reset() {
        WEB_STATE.with(|s| s.borrow_mut().enqueue(WebReloadCommand::HardReset));
    }

    pub fn poll_command() -> Option<(WebReloadCommand, Result<ProjectSources, String>)> {
        WEB_STATE.with(|s| {
            let mut state = s.borrow_mut();
            let cmd = state.pending.take()?;
            let sources = state.build_sources();
            Some((cmd, sources))
        })
    }

    pub fn report_status(ok: bool, message: &str) {
        #[cfg(target_arch = "wasm32")]
        unsafe {
            scheme3d_js_report_status(if ok { 1 } else { 0 }, message.as_ptr(), message.len());
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = (ok, message);
        }
    }

    pub fn console_log(message: &str) {
        #[cfg(target_arch = "wasm32")]
        unsafe {
            scheme3d_js_console_log(message.as_ptr(), message.len());
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            println!("{message}");
        }
    }
}

#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "env")]
extern "C" {
    fn scheme3d_js_report_status(ok: i32, ptr: *const u8, len: usize);
    fn scheme3d_js_console_log(ptr: *const u8, len: usize);
}

#[cfg(target_arch = "wasm32")]
unsafe fn read_wasm_bytes(ptr: *const u8, len: usize) -> Vec<u8> {
    if ptr.is_null() || len == 0 {
        return Vec::new();
    }
    std::slice::from_raw_parts(ptr, len).to_vec()
}

#[cfg(target_arch = "wasm32")]
unsafe fn read_wasm_str(ptr: *const u8, len: usize) -> String {
    String::from_utf8_lossy(&read_wasm_bytes(ptr, len)).into_owned()
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn scheme3d_alloc(len: usize) -> *mut u8 {
    let mut buf = Vec::<u8>::with_capacity(len.max(1));
    let ptr = buf.as_mut_ptr();
    std::mem::forget(buf);
    ptr
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub unsafe extern "C" fn scheme3d_dealloc(ptr: *mut u8, len: usize) {
    if !ptr.is_null() {
        let _ = Vec::from_raw_parts(ptr, 0, len.max(1));
    }
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub unsafe extern "C" fn scheme3d_web_set_entry(ptr: *const u8, len: usize) {
    let entry = read_wasm_str(ptr, len);
    WebHotReloadBridge::set_entry(&entry);
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub unsafe extern "C" fn scheme3d_web_set_scm(
    path_ptr: *const u8,
    path_len: usize,
    src_ptr: *const u8,
    src_len: usize,
) {
    let path = read_wasm_str(path_ptr, path_len);
    let src = read_wasm_str(src_ptr, src_len);
    WebHotReloadBridge::set_scm(&path, src);
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub unsafe extern "C" fn scheme3d_web_remove_scm(path_ptr: *const u8, path_len: usize) {
    let path = read_wasm_str(path_ptr, path_len);
    WebHotReloadBridge::remove_scm(&path);
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub unsafe extern "C" fn scheme3d_web_set_asset(
    path_ptr: *const u8,
    path_len: usize,
    data_ptr: *const u8,
    data_len: usize,
) {
    let path = read_wasm_str(path_ptr, path_len);
    let bytes = read_wasm_bytes(data_ptr, data_len);
    WebHotReloadBridge::set_asset(&path, bytes);
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub unsafe extern "C" fn scheme3d_web_remove_asset(path_ptr: *const u8, path_len: usize) {
    let path = read_wasm_str(path_ptr, path_len);
    WebHotReloadBridge::remove_asset(&path);
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn scheme3d_web_trigger_reload() {
    WebHotReloadBridge::trigger_reload();
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub extern "C" fn scheme3d_web_trigger_reset() {
    WebHotReloadBridge::trigger_reset();
}

#[cfg(target_arch = "wasm32")]
#[no_mangle]
pub unsafe extern "C" fn scheme3d_web_text_input_event(kind: i32, ptr: *const u8, len: usize) {
    if let Some(ev_kind) = crate::runtime::text_input::TextInputEventKind::from_code(kind) {
        let text = read_wasm_str(ptr, len);
        crate::runtime::text_input::push_event(ev_kind, text);
    }
}

fn sanitize_overlay_text(raw: &str) -> String {
    raw.chars()
        .map(|c| match c {
            '┌' | '└' | '├' | '┬' | '┴' | '┼' => '+',
            '│' | '┃' => '|',
            '─' | '━' => '-',
            '·' => '.',
            c if c.is_ascii() => c,
            _ => '?',
        })
        .collect()
}

fn draw_web_error_overlay(err: &str) {
    let lines: Vec<String> = err
        .lines()
        .take(12)
        .map(sanitize_overlay_text)
        .collect();
    let banner_h = ((lines.len() as f32 + 2.0) * 22.0).clamp(140.0, screen_height());
    macroquad::shapes::draw_rectangle(
        0.0,
        0.0,
        screen_width(),
        banner_h,
        Color::new(0.18, 0.03, 0.05, 0.90),
    );
    let snippet = lines.join("\n");
    draw_multiline_text(
        format!("[scheme_3d Web Error - save .scm to hot-reload]\n{snippet}"),
        14.0,
        24.0,
        18.0,
        Some(1.15),
        Color::new(1.0, 0.78, 0.78, 1.0),
    );
}

/// Reusable Macroquad async frame loop for browser WASM hot-reload hosts.
/// Downstream crates (such as `scheme_engine`) can call this directly with their own
/// `HostExtension` list (e.g., `scheme_net`) without re-implementing the WebSocket bridge.
pub async fn run_web_hot_reload_loop(
    prelude_scm: impl Into<String>,
    module_builder: ModuleBuilder,
    extensions: Vec<Box<dyn HostExtension>>,
) {
    let prelude_scm = prelude_scm.into();
    let mut extensions = Some(extensions);
    let mut host: Option<ScriptHost> = None;
    let mut boot_error: Option<String> = None;

    loop {
        if let Some((cmd, sources_res)) = WebHotReloadBridge::poll_command() {
            match sources_res {
                Ok(sources) => match host.as_mut() {
                    None => {
                        let exts = extensions.take().unwrap_or_default();
                        match ScriptHost::load_from_sources_with_extensions_recoverable(
                            sources,
                            prelude_scm.clone(),
                            module_builder,
                            exts,
                        ) {
                            Ok(h) => {
                                boot_error = None;
                                WebHotReloadBridge::report_status(true, "Loaded initial bundle");
                                host = Some(h);
                            }
                            Err((err, returned_exts)) => {
                                extensions = Some(returned_exts);
                                boot_error = Some(err.clone());
                                WebHotReloadBridge::report_status(false, &err);
                            }
                        }
                    }
                    Some(h) => {
                        let status = match cmd {
                            WebReloadCommand::Reload => h.reload_from_sources(sources),
                            WebReloadCommand::HardReset => h.reset_from_sources(sources),
                        };
                        match status {
                            ReloadStatus::Reloaded => {
                                let label = match cmd {
                                    WebReloadCommand::Reload => {
                                        format!("Hot-reloaded (#{})", h.reload_count())
                                    }
                                    WebReloadCommand::HardReset => {
                                        format!("Hard-reset (#{})", h.reload_count())
                                    }
                                };
                                WebHotReloadBridge::report_status(true, &label);
                            }
                            ReloadStatus::Failed(err) => {
                                WebHotReloadBridge::report_status(false, &err);
                            }
                            ReloadStatus::None => {}
                        }
                    }
                },
                Err(err) => {
                    boot_error = Some(err.clone());
                    WebHotReloadBridge::report_status(false, &err);
                }
            }
        }

        if let Some(h) = host.as_mut() {
            let dt = get_frame_time();
            let _ = h.update(dt);
            let _ = h.draw();
            if let Some(err) = h.last_error() {
                draw_web_error_overlay(err);
            }
        } else {
            clear_background(Color::new(0.06, 0.08, 0.12, 1.0));
            draw_text(
                "scheme_3d Web Dev — waiting for scripts from server...",
                24.0,
                40.0,
                22.0,
                Color::new(0.78, 0.85, 0.95, 1.0),
            );
            if let Some(err) = boot_error.as_deref() {
                draw_web_error_overlay(err);
            }
        }

        next_frame().await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::module::build_macroquad_module;
    use crate::runtime::PersistValue;

    #[test]
    fn test_web_bridge_hot_reload_and_hard_reset_with_memory_assets() {
        WebHotReloadBridge::set_entry("./main.scm");
        WebHotReloadBridge::set_scm(
            "helper.scm",
            "(provide magic)\n(define (magic) 10)".to_string(),
        );
        WebHotReloadBridge::set_scm(
            "main.scm",
            r#"
            (require "helper")
            (define (init) (state-set! 'score (magic)))
            (define (on-reload) (state-set! 'score (+ (state-get 'score 0) (magic))))
            "#,
        );
        WebHotReloadBridge::set_asset("./assets/data.txt", b"v1".to_vec());
        WebHotReloadBridge::trigger_reload();

        let (cmd, sources_res) = WebHotReloadBridge::poll_command().unwrap();
        assert_eq!(cmd, WebReloadCommand::Reload);
        let sources = sources_res.unwrap();
        assert!(WebHotReloadBridge::poll_command().is_none());

        let (bytes, key) = assets::read_asset_bytes("assets/data.txt").unwrap();
        assert_eq!(bytes, b"v1");
        assert_eq!(key, PathBuf::from("memory://assets/data.txt"));

        let mut host = ScriptHost::load_from_sources(
            sources,
            include_str!("../../scheme/prelude.scm"),
            build_macroquad_module,
        )
        .unwrap();
        assert_eq!(host.persist_store().get("score"), Some(PersistValue::Int(10)));

        // Hot-reload preserves PersistStore and picks up updated helper module + asset
        WebHotReloadBridge::set_scm(
            "helper.scm",
            "(provide magic)\n(define (magic) 5)".to_string(),
        );
        WebHotReloadBridge::set_asset("assets/data.txt", b"v2".to_vec());
        WebHotReloadBridge::trigger_reload();
        let (_, sources2) = WebHotReloadBridge::poll_command().unwrap();
        assert_eq!(host.reload_from_sources(sources2.unwrap()), ReloadStatus::Reloaded);
        assert_eq!(host.persist_store().get("score"), Some(PersistValue::Int(15)));
        assert_eq!(assets::read_asset_bytes("assets/data.txt").unwrap().0, b"v2");

        // HardReset takes priority over Reload and clears PersistStore before running (init)
        WebHotReloadBridge::trigger_reset();
        WebHotReloadBridge::trigger_reload();
        let (cmd3, sources3) = WebHotReloadBridge::poll_command().unwrap();
        assert_eq!(cmd3, WebReloadCommand::HardReset);
        assert_eq!(host.reset_from_sources(sources3.unwrap()), ReloadStatus::Reloaded);
        assert_eq!(host.persist_store().get("score"), Some(PersistValue::Int(5)));

        WebHotReloadBridge::remove_asset("assets/data.txt");
        assert!(assets::read_asset_bytes("assets/data.txt").is_err());
    }
}
