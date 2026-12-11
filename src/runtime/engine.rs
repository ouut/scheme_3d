use steel::steel_vm::engine::Engine;
use steel::{SteelErr, SteelVal};

use crate::runtime::loader::{load_project_sources, MapSourceModuleResolver, ProjectSources};
use crate::runtime::{
    FrameErrorState, HostExtension, ModuleBuilder, PersistStore, ReloadStatus, RuntimeConfig,
    ScriptWatcher,
};

pub struct ScriptHost {
    config: RuntimeConfig,
    persist: PersistStore,
    prelude_scm: String,
    module_builder: ModuleBuilder,
    extensions: Vec<Box<dyn HostExtension>>,
    engine: Engine,
    error_state: FrameErrorState,
    last_reload_error: Option<String>,
    reload_count: u64,
}

fn format_engine_error(engine: &Engine, err: SteelErr) -> String {
    let fallback = err.to_string();
    engine.raise_error_to_string(err).unwrap_or(fallback)
}

impl ScriptHost {
    pub fn load(
        config: RuntimeConfig,
        prelude_scm: impl Into<String>,
        module_builder: ModuleBuilder,
    ) -> Result<Self, String> {
        Self::load_with_extensions(config, prelude_scm, module_builder, Vec::new())
    }

    pub fn load_with_extensions(
        config: RuntimeConfig,
        prelude_scm: impl Into<String>,
        module_builder: ModuleBuilder,
        extensions: Vec<Box<dyn HostExtension>>,
    ) -> Result<Self, String> {
        let sources = load_project_sources(&config.script_dir, &config.entry_file)?;
        Self::load_from_sources_with_config(
            config,
            sources,
            prelude_scm,
            module_builder,
            extensions,
        )
    }

    pub fn load_from_sources(
        sources: ProjectSources,
        prelude_scm: impl Into<String>,
        module_builder: ModuleBuilder,
    ) -> Result<Self, String> {
        Self::load_from_sources_with_extensions(sources, prelude_scm, module_builder, Vec::new())
    }

    pub fn load_from_sources_with_extensions(
        sources: ProjectSources,
        prelude_scm: impl Into<String>,
        module_builder: ModuleBuilder,
        extensions: Vec<Box<dyn HostExtension>>,
    ) -> Result<Self, String> {
        let entry_file = sources
            .entry_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("main.scm")
            .to_string();
        let config = RuntimeConfig::new(sources.root_dir.clone())
            .with_entry_file(entry_file)
            .with_watch(false);
        Self::load_from_sources_with_config(
            config,
            sources,
            prelude_scm,
            module_builder,
            extensions,
        )
    }

    pub(crate) fn load_from_sources_with_extensions_recoverable(
        sources: ProjectSources,
        prelude_scm: impl Into<String>,
        module_builder: ModuleBuilder,
        extensions: Vec<Box<dyn HostExtension>>,
    ) -> Result<Self, (String, Vec<Box<dyn HostExtension>>)> {
        let entry_file = sources
            .entry_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("main.scm")
            .to_string();
        let config = RuntimeConfig::new(sources.root_dir.clone())
            .with_entry_file(entry_file)
            .with_watch(false);
        let prelude_scm = prelude_scm.into();
        let persist = PersistStore::new();
        match Self::build_candidate_engine_from_sources(
            sources,
            &persist,
            &prelude_scm,
            module_builder,
            &extensions,
            false,
        ) {
            Ok(engine) => Ok(Self {
                config,
                persist,
                prelude_scm,
                module_builder,
                extensions,
                engine,
                error_state: FrameErrorState::default(),
                last_reload_error: None,
                reload_count: 0,
            }),
            Err(err) => Err((err, extensions)),
        }
    }

    fn load_from_sources_with_config(
        config: RuntimeConfig,
        sources: ProjectSources,
        prelude_scm: impl Into<String>,
        module_builder: ModuleBuilder,
        extensions: Vec<Box<dyn HostExtension>>,
    ) -> Result<Self, String> {
        let prelude_scm = prelude_scm.into();
        let persist = PersistStore::new();
        let engine = Self::build_candidate_engine_from_sources(
            sources,
            &persist,
            &prelude_scm,
            module_builder,
            &extensions,
            false,
        )?;
        Ok(Self {
            config,
            persist,
            prelude_scm,
            module_builder,
            extensions,
            engine,
            error_state: FrameErrorState::default(),
            last_reload_error: None,
            reload_count: 0,
        })
    }

    fn build_candidate_engine_from_sources(
        sources: ProjectSources,
        persist: &PersistStore,
        prelude_scm: &str,
        module_builder: ModuleBuilder,
        extensions: &[Box<dyn HostExtension>],
        is_reload: bool,
    ) -> Result<Engine, String> {
        crate::runtime::assets::set_asset_base_dir(Some(sources.root_dir.clone()));
        let mut engine = Engine::new();

        #[cfg(not(target_arch = "wasm32"))]
        if sources.root_dir.is_dir() {
            engine.add_search_directory(sources.root_dir.clone());
        }

        if !sources.virtual_modules.is_empty() {
            for (name, src) in &sources.virtual_modules {
                engine.register_steel_module(name.clone(), src.clone());
            }
            engine.register_source_module_resolver(MapSourceModuleResolver::new(
                sources.virtual_modules.clone(),
            ));
        }

        let builtin = (module_builder)(persist);
        engine.register_module(builtin);

        let has_prelude = !prelude_scm.trim().is_empty();
        if has_prelude {
            engine.register_steel_module("scheme3d/prelude".to_string(), prelude_scm.to_owned());
        }

        let mut bootstrap = if has_prelude {
            "(require-builtin macroquad)\n(require \"scheme3d/prelude\")".to_string()
        } else {
            "(require-builtin macroquad)".to_string()
        };

        for ext in extensions {
            ext.register(&mut engine, persist)?;
            if let Some(code) = ext.bootstrap_code() {
                if !code.trim().is_empty() {
                    bootstrap.push('\n');
                    bootstrap.push_str(&code);
                }
            }
        }

        engine
            .compile_and_run_raw_program(bootstrap)
            .map_err(|e| format_engine_error(&engine, e))?;

        let run_result = if sources.entry_path.is_file() {
            engine.compile_and_run_raw_program_with_path(sources.entry_source, sources.entry_path)
        } else {
            engine.compile_and_run_raw_program(sources.entry_source)
        };
        run_result.map_err(|e| format_engine_error(&engine, e))?;

        if is_reload {
            if engine.global_exists("on-reload") {
                engine
                    .call_function_by_name_with_args("on-reload", vec![])
                    .map_err(|e| format_engine_error(&engine, e))?;
            }
        } else if engine.global_exists("init") {
            engine
                .call_function_by_name_with_args("init", vec![])
                .map_err(|e| format_engine_error(&engine, e))?;
        }

        Ok(engine)
    }

    pub fn reload_from_sources(&mut self, sources: ProjectSources) -> ReloadStatus {
        let entry_display = sources.entry_path.clone();
        match Self::build_candidate_engine_from_sources(
            sources,
            &self.persist,
            &self.prelude_scm,
            self.module_builder,
            &self.extensions,
            true,
        ) {
            Ok(new_engine) => {
                self.engine = new_engine;
                self.error_state.clear();
                self.last_reload_error = None;
                self.reload_count += 1;
                eprintln!(
                    "[scheme_3d] Hot-reloaded {:?} (#{})",
                    entry_display, self.reload_count
                );
                ReloadStatus::Reloaded
            }
            Err(err_msg) => {
                eprintln!(
                    "[scheme_3d] Hot-reload failed (keeping previous engine running):\n{}",
                    err_msg
                );
                self.last_reload_error = Some(err_msg.clone());
                ReloadStatus::Failed(err_msg)
            }
        }
    }

    /// Performs a full hard reset: clears `PersistStore`, cached GPU assets, and text input state,
    /// rebuilds the VM from `sources`, and runs `(init)` instead of `(on-reload)`.
    pub fn reset_from_sources(&mut self, sources: ProjectSources) -> ReloadStatus {
        let entry_display = sources.entry_path.clone();
        let fresh_persist = PersistStore::new();
        crate::runtime::assets::clear_all_caches();
        crate::runtime::text_input::reset();
        match Self::build_candidate_engine_from_sources(
            sources,
            &fresh_persist,
            &self.prelude_scm,
            self.module_builder,
            &self.extensions,
            false,
        ) {
            Ok(new_engine) => {
                self.persist = fresh_persist;
                self.engine = new_engine;
                self.error_state.clear();
                self.last_reload_error = None;
                self.reload_count += 1;
                eprintln!(
                    "[scheme_3d] Hard-reset {:?} (#{})",
                    entry_display, self.reload_count
                );
                ReloadStatus::Reloaded
            }
            Err(err_msg) => {
                eprintln!(
                    "[scheme_3d] Hard-reset failed (keeping previous engine running):\n{}",
                    err_msg
                );
                self.last_reload_error = Some(err_msg.clone());
                ReloadStatus::Failed(err_msg)
            }
        }
    }

    pub fn try_reload(&mut self) -> ReloadStatus {
        match load_project_sources(&self.config.script_dir, &self.config.entry_file) {
            Ok(sources) => self.reload_from_sources(sources),
            Err(err_msg) => {
                eprintln!(
                    "[scheme_3d] Hot-reload failed (keeping previous engine running):\n{}",
                    err_msg
                );
                self.last_reload_error = Some(err_msg.clone());
                ReloadStatus::Failed(err_msg)
            }
        }
    }

    pub fn poll_and_reload(&mut self, watcher: &mut ScriptWatcher) -> ReloadStatus {
        if watcher.poll_changed() {
            self.try_reload()
        } else {
            ReloadStatus::None
        }
    }

    /// Dispatches queued cross-platform text input events to `(on-text-input kind text)`
    /// if defined in the script; otherwise leaves events queued for `(poll-text-events)`.
    pub fn dispatch_text_input_events(&mut self) -> Result<(), String> {
        if !self.engine.global_exists("on-text-input") {
            return Ok(());
        }
        let events = crate::runtime::text_input::drain_events();
        for ev in events {
            let args = vec![
                SteelVal::SymbolV(ev.kind.as_symbol().into()),
                SteelVal::StringV(ev.text.into()),
            ];
            if let Err(e) = self
                .engine
                .call_function_by_name_with_args("on-text-input", args)
            {
                let msg = format_engine_error(&self.engine, e);
                if self.error_state.report_update_if_new(&msg) {
                    eprintln!("[scheme_3d] Runtime error in (on-text-input):\n{}", msg);
                }
                return Err(msg);
            }
        }
        Ok(())
    }

    pub fn update_with_result(&mut self, dt: f32) -> Result<SteelVal, String> {
        self.dispatch_text_input_events()?;

        if !self.engine.global_exists("update") {
            self.error_state.clear_update();
            return Ok(SteelVal::Void);
        }

        match self
            .engine
            .call_function_by_name_with_args("update", vec![SteelVal::NumV(dt as f64)])
        {
            Ok(val) => {
                self.error_state.clear_update();
                Ok(val)
            }
            Err(e) => {
                let msg = format_engine_error(&self.engine, e);
                if self.error_state.report_update_if_new(&msg) {
                    eprintln!("[scheme_3d] Runtime error in (update dt):\n{}", msg);
                }
                Err(msg)
            }
        }
    }

    pub fn update(&mut self, dt: f32) -> Result<(), String> {
        self.update_with_result(dt).map(|_| ())
    }

    pub fn draw(&mut self) -> Result<(), String> {
        if !self.engine.global_exists("draw") {
            self.error_state.clear_draw();
            return Ok(());
        }

        match self
            .engine
            .call_function_by_name_with_args("draw", vec![])
        {
            Ok(_) => {
                self.error_state.clear_draw();
                Ok(())
            }
            Err(e) => {
                let msg = format_engine_error(&self.engine, e);
                if self.error_state.report_draw_if_new(&msg) {
                    eprintln!("[scheme_3d] Runtime error in (draw):\n{}", msg);
                }
                Err(msg)
            }
        }
    }

    pub fn call_optional(
        &mut self,
        name: &str,
        args: Vec<SteelVal>,
    ) -> Result<Option<SteelVal>, String> {
        if !self.engine.global_exists(name) {
            return Ok(None);
        }
        self.engine
            .call_function_by_name_with_args(name, args)
            .map(Some)
            .map_err(|e| format_engine_error(&self.engine, e))
    }

    pub fn shutdown(&mut self) -> Result<(), String> {
        self.call_optional("on-shutdown", vec![]).map(|_| ())
    }

    pub fn persist_store(&self) -> &PersistStore {
        &self.persist
    }

    pub fn has_global(&self, name: &str) -> bool {
        self.engine.global_exists(name)
    }

    pub fn last_error(&self) -> Option<&str> {
        self.last_reload_error
            .as_deref()
            .or_else(|| self.error_state.last_error())
    }

    pub fn reload_count(&self) -> u64 {
        self.reload_count
    }

    pub fn eval_snippet(&mut self, code: &str) -> Result<Vec<SteelVal>, String> {
        self.engine
            .run(code.to_string())
            .map_err(|e| format_engine_error(&self.engine, e))
    }

    pub fn config(&self) -> &RuntimeConfig {
        &self.config
    }

    pub fn engine(&self) -> &Engine {
        &self.engine
    }

    pub fn engine_mut(&mut self) -> &mut Engine {
        &mut self.engine
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::module::build_macroquad_module;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    static DIR_COUNTER: AtomicU64 = AtomicU64::new(0);

    struct TempProject(PathBuf);
    impl TempProject {
        fn new() -> Self {
            let id = DIR_COUNTER.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!(
                "scheme_3d_engine_test_{}_{}",
                std::process::id(),
                id
            ));
            std::fs::create_dir_all(&path).unwrap();
            Self(path)
        }

        fn write(&self, rel: &str, content: &str) {
            let full = self.0.join(rel);
            if let Some(parent) = full.parent() {
                std::fs::create_dir_all(parent).unwrap();
            }
            std::fs::write(full, content).unwrap();
        }
    }
    impl Drop for TempProject {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn test_require_provide_hot_reload_and_error_recovery() {
        let proj = TempProject::new();
        proj.write(
            "helper.scm",
            r#"
            (require-builtin macroquad)
            (provide step-pos)
            (define (step-pos p dt)
              (vec3+ p (vec3 (* 10 dt) 0 0)))
            "#,
        );
        proj.write(
            "main.scm",
            r#"
            (require "helper.scm")
            (define (init)
              (state-set! 'inits (+ 1 (state-get 'inits 0)))
              (state-set! 'pos (vec3 0 0 0)))
            (define (on-reload)
              (state-set! 'reloads (+ 1 (state-get 'reloads 0))))
            (define (update dt)
              (state-set! 'pos (step-pos (state-get 'pos (vec3 0 0 0)) dt)))
            (define (draw)
              (state-set! 'draws (+ 1 (state-get 'draws 0))))
            "#,
        );

        let cfg = RuntimeConfig::new(proj.0.clone()).with_watch(false);
        let mut host = ScriptHost::load(
            cfg,
            include_str!("../../scheme/prelude.scm"),
            build_macroquad_module,
        )
        .unwrap();

        assert!(host.has_global("update"));
        assert!(host.has_global("draw"));
        host.update(0.5).unwrap();
        host.draw().unwrap();
        assert_eq!(
            host.eval_snippet("(vec3-x (state-get 'pos (vec3 0 0 0)))")
                .unwrap()[0],
            SteelVal::NumV(5.0)
        );
        assert_eq!(
            host.eval_snippet("(state-get 'inits 0)").unwrap()[0],
            SteelVal::IntV(1)
        );

        // Hot reload with updated helper multiplier
        proj.write(
            "helper.scm",
            r#"
            (require-builtin macroquad)
            (provide step-pos)
            (define (step-pos p dt)
              (vec3+ p (vec3 (* 100 dt) 0 0)))
            "#,
        );
        assert_eq!(host.try_reload(), ReloadStatus::Reloaded);
        assert_eq!(host.reload_count(), 1);
        assert!(host.last_error().is_none());

        host.update(0.5).unwrap();
        assert_eq!(
            host.eval_snippet("(vec3-x (state-get 'pos (vec3 0 0 0)))")
                .unwrap()[0],
            SteelVal::NumV(55.0)
        );
        // init did not re-run; on-reload ran once
        assert_eq!(
            host.eval_snippet("(state-get 'inits 0)").unwrap()[0],
            SteelVal::IntV(1)
        );
        assert_eq!(
            host.eval_snippet("(state-get 'reloads 0)").unwrap()[0],
            SteelVal::IntV(1)
        );

        // Introduce syntax error in main.scm -> reload fails, old engine continues working!
        proj.write("main.scm", "(define (update dt) (+ 1 ");
        match host.try_reload() {
            ReloadStatus::Failed(_) => {}
            other => panic!("expected Failed, got {other:?}"),
        }
        assert!(host.last_error().is_some());
        assert_eq!(host.reload_count(), 1);

        // Old engine still updates cleanly!
        host.update(0.5).unwrap();
        assert_eq!(
            host.eval_snippet("(vec3-x (state-get 'pos (vec3 0 0 0)))")
                .unwrap()[0],
            SteelVal::NumV(105.0)
        );
    }

    #[test]
    fn test_host_extensions_persist_across_hot_reload_and_update_result() {
        use std::sync::atomic::AtomicUsize;
        use std::sync::Arc;
        use steel::steel_vm::builtin::BuiltInModule;
        use steel::steel_vm::register_fn::RegisterFn;

        struct MockNetExtension {
            ticks: Arc<AtomicUsize>,
        }

        impl HostExtension for MockNetExtension {
            fn register(&self, engine: &mut Engine, _persist: &PersistStore) -> Result<(), String> {
                let mut m = BuiltInModule::new("mock-net");
                let ticks = Arc::clone(&self.ticks);
                m.register_fn("mock-net-tick!", move || -> isize {
                    (ticks.fetch_add(1, Ordering::Relaxed) + 1) as isize
                });
                engine.register_module(m);
                engine.register_steel_module(
                    "mock-net/prelude".to_string(),
                    "(require-builtin mock-net)\n(provide mock-net-double-tick!)\n(define (mock-net-double-tick!) (+ (mock-net-tick!) (mock-net-tick!)))".to_string(),
                );
                Ok(())
            }

            fn bootstrap_code(&self) -> Option<String> {
                Some("(require-builtin mock-net)\n(require \"mock-net/prelude\")".to_string())
            }
        }

        let proj = TempProject::new();
        proj.write(
            "client.scm",
            r#"
            (define (update dt)
              (let ([n (mock-net-tick!)])
                (if (>= n 2) 'stop #t)))
            "#,
        );

        let ticks = Arc::new(AtomicUsize::new(0));
        let cfg = RuntimeConfig::new(proj.0.clone())
            .with_entry_file("client.scm")
            .with_watch(false);
        let mut host = ScriptHost::load_with_extensions(
            cfg,
            include_str!("../../scheme/prelude.scm"),
            build_macroquad_module,
            vec![Box::new(MockNetExtension {
                ticks: Arc::clone(&ticks),
            })],
        )
        .unwrap();

        assert_eq!(host.update_with_result(0.016).unwrap(), SteelVal::BoolV(true));
        assert_eq!(
            host.update_with_result(0.016).unwrap(),
            SteelVal::SymbolV("stop".into())
        );
        assert_eq!(ticks.load(Ordering::Relaxed), 2);

        // Hot-reload client.scm using extension's prelude helper and returning #f
        proj.write(
            "client.scm",
            r#"
            (define (update dt)
              (mock-net-double-tick!)
              #f)
            "#,
        );
        assert_eq!(host.try_reload(), ReloadStatus::Reloaded);
        assert_eq!(host.update_with_result(0.016).unwrap(), SteelVal::BoolV(false));
        assert_eq!(ticks.load(Ordering::Relaxed), 4);
    }

    #[test]
    fn test_call_optional_and_shutdown() {
        let proj = TempProject::new();
        proj.write(
            "main.scm",
            r#"
            (define (on-shutdown)
              (state-set! 'closed #t))
            (define (double x)
              (* x 2))
            "#,
        );

        let mut host = ScriptHost::load(
            RuntimeConfig::new(proj.0.clone()).with_watch(false),
            include_str!("../../scheme/prelude.scm"),
            build_macroquad_module,
        )
        .unwrap();

        assert_eq!(host.call_optional("missing-fn", vec![]).unwrap(), None);
        assert_eq!(
            host.call_optional("double", vec![SteelVal::IntV(21)])
                .unwrap(),
            Some(SteelVal::IntV(42))
        );
        host.shutdown().unwrap();
        assert_eq!(
            host.persist_store().get("closed"),
            Some(crate::runtime::PersistValue::Bool(true))
        );
    }

    #[test]
    fn test_text_input_callback_and_polling_modes() {
        use crate::runtime::text_input::{self, TextInputEventKind};

        // 1. Callback mode: (on-text-input kind text)
        text_input::reset();
        let proj = TempProject::new();
        proj.write(
            "main.scm",
            r#"
            (define (init)
              (text-input-open! "Say something..." "hi"))
            (define (on-text-input kind text)
              (state-set! 'last-kind kind)
              (state-set! 'last-text text))
            (define (update _dt) #t)
            "#,
        );

        let mut host = ScriptHost::load(
            RuntimeConfig::new(proj.0.clone()).with_watch(false),
            include_str!("../../scheme/prelude.scm"),
            build_macroquad_module,
        )
        .unwrap();
        assert!(text_input::is_active());

        text_input::push_event(TextInputEventKind::Submit, "你好世界".to_string());
        host.update(0.016).unwrap();
        assert!(!text_input::is_active());
        assert_eq!(
            host.persist_store().get("last-kind"),
            Some(crate::runtime::PersistValue::Symbol("submit".to_string()))
        );
        assert_eq!(
            host.persist_store().get("last-text"),
            Some(crate::runtime::PersistValue::String("你好世界".to_string()))
        );

        // 2. Polling mode: no on-text-input defined, consumed via (poll-text-events)
        text_input::reset();
        let proj2 = TempProject::new();
        proj2.write(
            "main.scm",
            r#"
            (define (update _dt)
              (let ([evs (poll-text-events)])
                (when (not (null? evs))
                  (state-set! 'polled-count (length evs))
                  (state-set! 'first-kind (car (car evs)))
                  (state-set! 'first-text (cadr (car evs))))))
            "#,
        );

        let mut host2 = ScriptHost::load(
            RuntimeConfig::new(proj2.0.clone()).with_watch(false),
            include_str!("../../scheme/prelude.scm"),
            build_macroquad_module,
        )
        .unwrap();

        text_input::open("Prompt", "");
        text_input::push_event(TextInputEventKind::Change, "draft".to_string());
        text_input::push_event(TextInputEventKind::Submit, "final".to_string());
        host2.update(0.016).unwrap();
        assert_eq!(
            host2.persist_store().get("polled-count"),
            Some(crate::runtime::PersistValue::Int(2))
        );
        assert_eq!(
            host2.persist_store().get("first-kind"),
            Some(crate::runtime::PersistValue::Symbol("change".to_string()))
        );
        assert_eq!(
            host2.persist_store().get("first-text"),
            Some(crate::runtime::PersistValue::String("draft".to_string()))
        );
    }
}
