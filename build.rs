use std::env;
use std::fs;
use std::path::{Path, PathBuf};

const ASSET_EXTENSIONS: &[&str] = &[
    "png", "jpg", "jpeg", "bmp", "gif", "ttf", "otf", "wav", "ogg", "glsl", "vert", "frag", "obj",
];

fn collect_files(root: &Path, dir: &Path, scm: &mut Vec<(String, PathBuf)>, assets: &mut Vec<(String, PathBuf)>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut paths: Vec<PathBuf> = entries.filter_map(|e| e.ok().map(|e| e.path())).collect();
    paths.sort();

    for path in paths {
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if name.starts_with('.') {
            continue;
        }
        if path.is_dir() {
            println!("cargo:rerun-if-changed={}", path.display());
            collect_files(root, &path, scm, assets);
            continue;
        }
        let Ok(rel) = path.strip_prefix(root) else {
            continue;
        };
        let rel_str = rel.to_string_lossy().replace('\\', "/");
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_ascii_lowercase());

        match ext.as_deref() {
            Some("scm") => {
                println!("cargo:rerun-if-changed={}", path.display());
                scm.push((rel_str, path));
            }
            Some(e) if ASSET_EXTENSIONS.contains(&e) => {
                println!("cargo:rerun-if-changed={}", path.display());
                assets.push((rel_str, path));
            }
            _ => {}
        }
    }
}

fn main() {
    println!("cargo:rerun-if-env-changed=SCHEME3D_WASM_PROJECT");

    let target_arch = env::var("CARGO_CFG_TARGET_ARCH").unwrap_or_default();
    let explicit_project = env::var("SCHEME3D_WASM_PROJECT")
        .ok()
        .filter(|s| !s.trim().is_empty());
    let should_bundle = target_arch == "wasm32" || explicit_project.is_some();

    let project_rel = if should_bundle {
        explicit_project.unwrap_or_else(|| "examples/2d_engine".to_string())
    } else {
        String::new()
    };

    let mut scm_files = Vec::new();
    let mut asset_files = Vec::new();

    if should_bundle {
        let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
        let project_dir = {
            let p = PathBuf::from(&project_rel);
            if p.is_absolute() {
                p
            } else {
                manifest_dir.join(p)
            }
        };

        if project_dir.is_dir() {
            println!("cargo:rerun-if-changed={}", project_dir.display());
            collect_files(&project_dir, &project_dir, &mut scm_files, &mut asset_files);
        }
    }

    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let out_file = out_dir.join("wasm_bundle.rs");

    let mut code = String::new();
    code.push_str(&format!(
        "pub const BUNDLED_PROJECT_NAME: &str = {:?};\n",
        project_rel
    ));

    code.push_str("pub const EMBEDDED_SCM_FILES: &[(&str, &str)] = &[\n");
    for (rel, abs) in &scm_files {
        let abs_str = abs.to_string_lossy().replace('\\', "/");
        code.push_str(&format!("    ({:?}, include_str!({:?})),\n", rel, abs_str));
    }
    code.push_str("];\n");

    code.push_str("pub const EMBEDDED_ASSET_FILES: &[(&str, &[u8])] = &[\n");
    for (rel, abs) in &asset_files {
        let abs_str = abs.to_string_lossy().replace('\\', "/");
        code.push_str(&format!(
            "    ({:?}, include_bytes!({:?})),\n",
            rel, abs_str
        ));
    }
    code.push_str("];\n");

    fs::write(&out_file, code).expect("failed to write wasm_bundle.rs");

    // Optional prebuilt WASM client binary for `scheme_3d_serve`.
    println!("cargo:rerun-if-env-changed=SCHEME3D_WEB_WASM");
    let web_wasm_out = out_dir.join("embedded_web_wasm.rs");
    let web_wasm_code = match env::var("SCHEME3D_WEB_WASM")
        .ok()
        .filter(|s| !s.trim().is_empty())
    {
        Some(raw) => {
            let p = PathBuf::from(&raw);
            let abs = if p.is_absolute() {
                p
            } else {
                PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()).join(p)
            };
            if !abs.is_file() {
                panic!(
                    "SCHEME3D_WEB_WASM points to {:?}, which does not exist. Build it first with `./scripts/build_serve.sh`.",
                    abs
                );
            }
            println!("cargo:rerun-if-changed={}", abs.display());
            let abs_str = abs.to_string_lossy().replace('\\', "/");
            format!("pub const EMBEDDED_WEB_WASM: &[u8] = include_bytes!({:?});\n", abs_str)
        }
        None => "pub const EMBEDDED_WEB_WASM: &[u8] = &[];\n".to_string(),
    };
    fs::write(&web_wasm_out, web_wasm_code).expect("failed to write embedded_web_wasm.rs");
}
