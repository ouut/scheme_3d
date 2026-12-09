use std::borrow::Cow;
use std::collections::BTreeSet;
use std::fs;
use std::net::SocketAddr;
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{Path as AxumPath, State};
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use notify::{Config as NotifyConfig, Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use serde::Serialize;
use tokio::sync::broadcast;

pub const DEFAULT_INDEX_HTML: &[u8] = include_bytes!("../../web/serve/index.html");
pub const DEFAULT_MQ_JS_BUNDLE: &[u8] = include_bytes!("../../web/mq_js_bundle.js");
pub const DEFAULT_WBINDGEN_SHIM_JS: &[u8] = include_bytes!("../../web/wbindgen_shim.js");
pub const DEFAULT_HOT_RELOAD_JS: &[u8] = include_bytes!("../../web/serve/hot_reload.js");

const ASSET_EXTENSIONS: &[&str] = &[
    "png", "jpg", "jpeg", "bmp", "gif", "webp", "ttf", "otf", "wav", "ogg", "mp3", "glsl", "vert",
    "frag", "obj", "mtl", "json", "txt", "csv",
];

const WATCH_DEBOUNCE: Duration = Duration::from_millis(80);

/// Configuration for the embedded browser hot-reload dev server.
/// Downstream crates (such as `scheme_engine`) can supply their own `wasm_bytes`
/// (e.g. compiled with `scheme_net`) while reusing the default HTML/JS bridge and
/// file-watching WebSocket server.
#[derive(Clone, Debug)]
pub struct DevServerConfig {
    pub script_dir: PathBuf,
    pub entry_file: String,
    pub host: String,
    pub port: u16,
    pub wasm_bytes: Cow<'static, [u8]>,
    pub index_html: Cow<'static, [u8]>,
    pub mq_js_bundle: Cow<'static, [u8]>,
    pub wbindgen_shim_js: Cow<'static, [u8]>,
    pub hot_reload_js: Cow<'static, [u8]>,
}

impl DevServerConfig {
    pub fn new(script_dir: PathBuf, wasm_bytes: impl Into<Cow<'static, [u8]>>) -> Self {
        Self {
            script_dir,
            entry_file: "main.scm".to_string(),
            host: "127.0.0.1".to_string(),
            port: 8080,
            wasm_bytes: wasm_bytes.into(),
            index_html: Cow::Borrowed(DEFAULT_INDEX_HTML),
            mq_js_bundle: Cow::Borrowed(DEFAULT_MQ_JS_BUNDLE),
            wbindgen_shim_js: Cow::Borrowed(DEFAULT_WBINDGEN_SHIM_JS),
            hot_reload_js: Cow::Borrowed(DEFAULT_HOT_RELOAD_JS),
        }
    }

    pub fn with_entry_file(mut self, entry_file: impl Into<String>) -> Self {
        self.entry_file = entry_file.into();
        self
    }

    pub fn with_host(mut self, host: impl Into<String>) -> Self {
        self.host = host.into();
        self
    }

    pub fn with_port(mut self, port: u16) -> Self {
        self.port = port;
        self
    }

    pub fn with_index_html(mut self, html: impl Into<Cow<'static, [u8]>>) -> Self {
        self.index_html = html.into();
        self
    }

    pub fn with_hot_reload_js(mut self, js: impl Into<Cow<'static, [u8]>>) -> Self {
        self.hot_reload_js = js.into();
        self
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct ProjectManifest {
    pub entry_file: String,
    pub scm_files: Vec<String>,
    pub asset_files: Vec<String>,
}

#[derive(Clone, Debug, Serialize)]
struct ReloadEventPayload {
    #[serde(rename = "type")]
    kind: &'static str,
    scm_changed: Vec<String>,
    assets_changed: Vec<String>,
    removed_scm: Vec<String>,
    removed_assets: Vec<String>,
}

#[derive(Clone)]
struct ServerState {
    canonical_root: PathBuf,
    config: DevServerConfig,
    tx: broadcast::Sender<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum WatchedKind {
    Scm,
    Asset,
}

fn classify_path(path: &Path) -> Option<WatchedKind> {
    let name = path.file_name().and_then(|s| s.to_str())?;
    if name.starts_with('.')
        || name.ends_with('~')
        || name.ends_with(".swp")
        || name.ends_with(".tmp")
    {
        return None;
    }
    let ext = path
        .extension()
        .and_then(|e| e.to_str())?
        .to_ascii_lowercase();
    if ext == "scm" {
        Some(WatchedKind::Scm)
    } else if ASSET_EXTENSIONS.contains(&ext.as_str()) {
        Some(WatchedKind::Asset)
    } else {
        None
    }
}

fn collect_manifest_dir(
    root: &Path,
    dir: &Path,
    scm: &mut Vec<String>,
    assets: &mut Vec<String>,
) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut paths: Vec<PathBuf> = entries.filter_map(|e| e.ok().map(|e| e.path())).collect();
    paths.sort();

    for path in paths {
        let Some(name) = path.file_name().and_then(|s| s.to_str()) else {
            continue;
        };
        if name.starts_with('.') || name == "target" || name == "node_modules" {
            continue;
        }
        if path.is_dir() {
            collect_manifest_dir(root, &path, scm, assets);
            continue;
        }
        let Ok(rel) = path.strip_prefix(root) else {
            continue;
        };
        let rel_str = rel.to_string_lossy().replace('\\', "/");
        match classify_path(&path) {
            Some(WatchedKind::Scm) => scm.push(rel_str),
            Some(WatchedKind::Asset) => assets.push(rel_str),
            None => {}
        }
    }
}

pub fn scan_project_manifest(root: &Path, entry_file: &str) -> ProjectManifest {
    let mut scm_files = Vec::new();
    let mut asset_files = Vec::new();
    collect_manifest_dir(root, root, &mut scm_files, &mut asset_files);
    ProjectManifest {
        entry_file: entry_file.replace('\\', "/"),
        scm_files,
        asset_files,
    }
}

fn resolve_safe_project_file(canonical_root: &Path, rel_path: &str) -> Option<PathBuf> {
    let rel = Path::new(rel_path);
    if rel.is_absolute() {
        return None;
    }
    let mut clean = PathBuf::new();
    for comp in rel.components() {
        match comp {
            Component::Normal(seg) => clean.push(seg),
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => return None,
        }
    }
    let candidate = canonical_root.join(clean);
    let canonical = fs::canonicalize(&candidate).ok()?;
    if canonical.starts_with(canonical_root) && canonical.is_file() {
        Some(canonical)
    } else {
        None
    }
}

fn guess_content_type(path: &Path) -> &'static str {
    match path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .as_deref()
    {
        Some("scm") | Some("txt") | Some("glsl") | Some("vert") | Some("frag") | Some("obj")
        | Some("mtl") => "text/plain; charset=utf-8",
        Some("json") => "application/json; charset=utf-8",
        Some("png") => "image/png",
        Some("jpg") | Some("jpeg") => "image/jpeg",
        Some("gif") => "image/gif",
        Some("bmp") => "image/bmp",
        Some("webp") => "image/webp",
        Some("wav") => "audio/wav",
        Some("ogg") => "audio/ogg",
        Some("mp3") => "audio/mpeg",
        Some("ttf") => "font/ttf",
        Some("otf") => "font/otf",
        _ => "application/octet-stream",
    }
}

fn static_bytes_response(bytes: Cow<'static, [u8]>, content_type: &'static str) -> Response {
    (
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, content_type),
            (header::CACHE_CONTROL, "no-store"),
        ],
        bytes.into_owned(),
    )
        .into_response()
}

async fn handle_index(State(state): State<Arc<ServerState>>) -> Response {
    static_bytes_response(state.config.index_html.clone(), "text/html; charset=utf-8")
}

async fn handle_mq_js(State(state): State<Arc<ServerState>>) -> Response {
    static_bytes_response(
        state.config.mq_js_bundle.clone(),
        "application/javascript; charset=utf-8",
    )
}

async fn handle_wbindgen_shim(State(state): State<Arc<ServerState>>) -> Response {
    static_bytes_response(
        state.config.wbindgen_shim_js.clone(),
        "application/javascript; charset=utf-8",
    )
}

async fn handle_hot_reload_js(State(state): State<Arc<ServerState>>) -> Response {
    static_bytes_response(
        state.config.hot_reload_js.clone(),
        "application/javascript; charset=utf-8",
    )
}

async fn handle_wasm(State(state): State<Arc<ServerState>>) -> Response {
    if state.config.wasm_bytes.is_empty() {
        return (
            StatusCode::SERVICE_UNAVAILABLE,
            "Embedded WASM client is empty. Build with `./scripts/build_serve.sh`.",
        )
            .into_response();
    }
    static_bytes_response(state.config.wasm_bytes.clone(), "application/wasm")
}

async fn handle_manifest(State(state): State<Arc<ServerState>>) -> Json<ProjectManifest> {
    Json(scan_project_manifest(
        &state.canonical_root,
        &state.config.entry_file,
    ))
}

async fn handle_project_file(
    State(state): State<Arc<ServerState>>,
    AxumPath(rel_path): AxumPath<String>,
) -> Response {
    let Some(resolved) = resolve_safe_project_file(&state.canonical_root, &rel_path) else {
        return (StatusCode::NOT_FOUND, "File not found").into_response();
    };
    match fs::read(&resolved) {
        Ok(bytes) => (
            StatusCode::OK,
            [
                (header::CONTENT_TYPE, guess_content_type(&resolved)),
                (header::CACHE_CONTROL, "no-store"),
            ],
            bytes,
        )
            .into_response(),
        Err(_) => (StatusCode::NOT_FOUND, "Failed to read file").into_response(),
    }
}

async fn handle_ws(ws: WebSocketUpgrade, State(state): State<Arc<ServerState>>) -> Response {
    let rx = state.tx.subscribe();
    ws.on_upgrade(move |socket| serve_ws_client(socket, rx))
}

async fn serve_ws_client(mut socket: WebSocket, mut rx: broadcast::Receiver<String>) {
    loop {
        tokio::select! {
            msg = rx.recv() => {
                match msg {
                    Ok(payload) => {
                        if socket.send(Message::Text(payload)).await.is_err() {
                            break;
                        }
                    }
                    Err(broadcast::error::RecvError::Lagged(_)) => {
                        let fallback = r#"{"type":"full_sync"}"#.to_string();
                        if socket.send(Message::Text(fallback)).await.is_err() {
                            break;
                        }
                    }
                    Err(broadcast::error::RecvError::Closed) => break,
                }
            }
            incoming = socket.recv() => {
                match incoming {
                    Some(Ok(Message::Close(_))) | None => break,
                    Some(Ok(Message::Ping(data))) => {
                        let _ = socket.send(Message::Pong(data)).await;
                    }
                    Some(Ok(_)) => {}
                    Some(Err(_)) => break,
                }
            }
        }
    }
}

/// Builds the Axum `Router` for the dev server (useful for embedding into custom servers or tests).
pub fn build_router(
    config: DevServerConfig,
    tx: broadcast::Sender<String>,
) -> Result<Router, String> {
    if !config.script_dir.is_dir() {
        return Err(format!(
            "Script directory does not exist or is not a directory: {:?}",
            config.script_dir
        ));
    }
    let canonical_root = fs::canonicalize(&config.script_dir)
        .map_err(|e| format!("Failed to canonicalize {:?}: {e}", config.script_dir))?;

    let state = Arc::new(ServerState {
        canonical_root,
        config,
        tx,
    });

    Ok(Router::new()
        .route("/", get(handle_index))
        .route("/index.html", get(handle_index))
        .route("/mq_js_bundle.js", get(handle_mq_js))
        .route("/wbindgen_shim.js", get(handle_wbindgen_shim))
        .route("/hot_reload.js", get(handle_hot_reload_js))
        .route("/app.wasm", get(handle_wasm))
        .route("/api/manifest", get(handle_manifest))
        .route("/files/*path", get(handle_project_file))
        .route("/ws", get(handle_ws))
        .with_state(state))
}

fn spawn_project_watcher(
    canonical_root: PathBuf,
    tx: broadcast::Sender<String>,
) -> Result<RecommendedWatcher, String> {
    let (raw_tx, raw_rx) = std::sync::mpsc::channel::<notify::Result<Event>>();
    let mut watcher = RecommendedWatcher::new(
        move |res| {
            let _ = raw_tx.send(res);
        },
        NotifyConfig::default(),
    )
    .map_err(|e| format!("Failed to initialize file watcher: {e}"))?;

    watcher
        .watch(&canonical_root, RecursiveMode::Recursive)
        .map_err(|e| format!("Failed to watch {:?}: {e}", canonical_root))?;

    std::thread::spawn(move || {
        let mut scm_changed = BTreeSet::<String>::new();
        let mut assets_changed = BTreeSet::<String>::new();
        let mut removed_scm = BTreeSet::<String>::new();
        let mut removed_assets = BTreeSet::<String>::new();
        let mut last_event: Option<Instant> = None;

        loop {
            match raw_rx.recv_timeout(Duration::from_millis(30)) {
                Ok(Ok(event)) => {
                    if matches!(event.kind, EventKind::Access(_)) {
                        continue;
                    }
                    for path in event.paths {
                        let Ok(rel) = path.strip_prefix(&canonical_root) else {
                            continue;
                        };
                        let Some(kind) = classify_path(&path) else {
                            continue;
                        };
                        let rel_str = rel.to_string_lossy().replace('\\', "/");
                        let exists = path.is_file();
                        match (kind, exists) {
                            (WatchedKind::Scm, true) => {
                                removed_scm.remove(&rel_str);
                                scm_changed.insert(rel_str);
                            }
                            (WatchedKind::Scm, false) => {
                                scm_changed.remove(&rel_str);
                                removed_scm.insert(rel_str);
                            }
                            (WatchedKind::Asset, true) => {
                                removed_assets.remove(&rel_str);
                                assets_changed.insert(rel_str);
                            }
                            (WatchedKind::Asset, false) => {
                                assets_changed.remove(&rel_str);
                                removed_assets.insert(rel_str);
                            }
                        }
                        last_event = Some(Instant::now());
                    }
                }
                Ok(Err(_)) => {}
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
                Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
            }

            if let Some(ts) = last_event {
                if ts.elapsed() >= WATCH_DEBOUNCE {
                    last_event = None;
                    if !scm_changed.is_empty()
                        || !assets_changed.is_empty()
                        || !removed_scm.is_empty()
                        || !removed_assets.is_empty()
                    {
                        let payload = ReloadEventPayload {
                            kind: "reload",
                            scm_changed: scm_changed.iter().cloned().collect(),
                            assets_changed: assets_changed.iter().cloned().collect(),
                            removed_scm: removed_scm.iter().cloned().collect(),
                            removed_assets: removed_assets.iter().cloned().collect(),
                        };
                        scm_changed.clear();
                        assets_changed.clear();
                        removed_scm.clear();
                        removed_assets.clear();

                        if let Ok(json) = serde_json::to_string(&payload) {
                            eprintln!("[scheme_3d_serve] Broadcasting reload: {json}");
                            let _ = tx.send(json);
                        }
                    }
                }
            }
        }
    });

    Ok(watcher)
}

/// Starts the embedded HTTP + WebSocket hot-reload dev server and blocks until shutdown.
pub async fn run_dev_server(config: DevServerConfig) -> Result<(), String> {
    if config.wasm_bytes.is_empty() {
        return Err(
            "Embedded WASM client bytes are empty. Build with `./scripts/build_serve.sh` or supply `wasm_bytes`."
                .to_string(),
        );
    }

    let canonical_root = fs::canonicalize(&config.script_dir)
        .map_err(|e| format!("Failed to resolve script directory {:?}: {e}", config.script_dir))?;
    let entry_path = canonical_root.join(&config.entry_file);
    if !entry_path.is_file() {
        return Err(format!("Entry script not found: {:?}", entry_path));
    }

    let (tx, _rx) = broadcast::channel::<String>(64);
    let _watcher = spawn_project_watcher(canonical_root.clone(), tx.clone())?;

    let addr: SocketAddr = format!("{}:{}", config.host, config.port)
        .parse()
        .map_err(|e| format!("Invalid bind address '{}:{}': {e}", config.host, config.port))?;
    let router = build_router(config, tx)?;

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .map_err(|e| format!("Failed to bind {addr}: {e}"))?;

    eprintln!("[scheme_3d_serve] Serving project: {:?}", canonical_root);
    eprintln!("[scheme_3d_serve] Open in browser: http://{addr}");
    eprintln!("[scheme_3d_serve] Watching .scm and asset files for WebSocket hot-reload...");

    axum::serve(listener, router)
        .await
        .map_err(|e| format!("Server error: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static DIR_ID: AtomicU64 = AtomicU64::new(0);

    struct TempDir(PathBuf);
    impl TempDir {
        fn new() -> Self {
            let id = DIR_ID.fetch_add(1, Ordering::Relaxed);
            let dir = std::env::temp_dir().join(format!(
                "scheme_3d_serve_test_{}_{}",
                std::process::id(),
                id
            ));
            fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }
    }
    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn test_manifest_scan_and_safe_path_resolution() {
        let tmp = TempDir::new();
        fs::create_dir_all(tmp.0.join("assets")).unwrap();
        fs::write(tmp.0.join("main.scm"), "(define (draw) (void))").unwrap();
        fs::write(tmp.0.join("assets/hero.png"), b"\x89PNG").unwrap();
        fs::write(tmp.0.join(".hidden.scm"), "ignored").unwrap();

        let canonical = fs::canonicalize(&tmp.0).unwrap();
        let manifest = scan_project_manifest(&canonical, "main.scm");
        assert_eq!(manifest.entry_file, "main.scm");
        assert_eq!(manifest.scm_files, vec!["main.scm".to_string()]);
        assert_eq!(manifest.asset_files, vec!["assets/hero.png".to_string()]);

        assert!(resolve_safe_project_file(&canonical, "assets/hero.png").is_some());
        assert!(resolve_safe_project_file(&canonical, "../Cargo.toml").is_none());
        assert!(resolve_safe_project_file(&canonical, "/etc/passwd").is_none());
    }

    #[tokio::test]
    async fn test_dev_server_http_endpoints_serve_manifest_files_and_wasm() {
        let tmp = TempDir::new();
        fs::create_dir_all(tmp.0.join("assets")).unwrap();
        fs::write(tmp.0.join("main.scm"), "(define x 42)").unwrap();
        fs::write(tmp.0.join("assets/tile.png"), b"FAKEPNG").unwrap();

        let (tx, _rx) = broadcast::channel(8);
        let cfg = DevServerConfig::new(tmp.0.clone(), b"\0asm\x01\0\0\0".as_slice());
        let router = build_router(cfg, tx).unwrap();

        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            let _ = axum::serve(listener, router).await;
        });

        // Simple raw HTTP/1.1 GET helper to avoid extra test-only HTTP client deps.
        async fn http_get(addr: SocketAddr, path: &str) -> String {
            use tokio::io::{AsyncReadExt, AsyncWriteExt};
            let mut stream = tokio::net::TcpStream::connect(addr).await.unwrap();
            let req = format!("GET {path} HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n");
            stream.write_all(req.as_bytes()).await.unwrap();
            let mut resp = Vec::new();
            stream.read_to_end(&mut resp).await.unwrap();
            String::from_utf8_lossy(&resp).into_owned()
        }

        let manifest_resp = http_get(addr, "/api/manifest").await;
        assert!(manifest_resp.contains("200 OK"));
        assert!(manifest_resp.contains("\"main.scm\""));
        assert!(manifest_resp.contains("\"assets/tile.png\""));

        let file_resp = http_get(addr, "/files/assets/tile.png").await;
        assert!(file_resp.contains("200 OK"));
        assert!(file_resp.contains("FAKEPNG"));

        let wasm_resp = http_get(addr, "/app.wasm").await;
        assert!(wasm_resp.contains("200 OK"));
        assert!(wasm_resp.contains("application/wasm"));

        let traversal_resp = http_get(addr, "/files/../Cargo.toml").await;
        assert!(traversal_resp.contains("404 Not Found"));

        server.abort();
    }
}
