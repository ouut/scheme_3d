use std::collections::HashMap;
use std::path::{Path, PathBuf};

use steel::compiler::modules::SourceModuleResolver;

pub mod embedded {
    include!(concat!(env!("OUT_DIR"), "/wasm_bundle.rs"));
}

#[derive(Clone, Debug)]
pub struct ProjectSources {
    pub root_dir: PathBuf,
    pub entry_path: PathBuf,
    pub entry_source: String,
    pub virtual_modules: HashMap<String, String>,
}

#[derive(Clone, Debug, Default)]
pub struct MapSourceModuleResolver {
    modules: HashMap<String, String>,
}

impl MapSourceModuleResolver {
    pub fn new(modules: HashMap<String, String>) -> Self {
        Self { modules }
    }

    fn normalize_key(key: &str) -> &str {
        key.strip_prefix("./").unwrap_or(key)
    }
}

impl SourceModuleResolver for MapSourceModuleResolver {
    fn resolve(&self, key: &str) -> Option<String> {
        let norm = Self::normalize_key(key);
        let with_ext = format!("{norm}.scm");
        self.modules
            .get(key)
            .or_else(|| self.modules.get(norm))
            .or_else(|| self.modules.get(&with_ext))
            .cloned()
    }

    fn exists(&self, key: &str) -> bool {
        let norm = Self::normalize_key(key);
        let with_ext = format!("{norm}.scm");
        self.modules.contains_key(key)
            || self.modules.contains_key(norm)
            || self.modules.contains_key(&with_ext)
    }
}

/// Looks up an embedded static asset bundled at compile time via `SCHEME3D_WASM_PROJECT`.
pub fn embedded_asset_bytes(raw_path: &str) -> Option<&'static [u8]> {
    let norm = raw_path.replace('\\', "/");
    let stripped = norm.strip_prefix("./").unwrap_or(&norm);
    embedded::EMBEDDED_ASSET_FILES
        .iter()
        .find(|(k, _)| *k == stripped || *k == norm)
        .map(|(_, bytes)| *bytes)
}

/// Loads `ProjectSources` from the compile-time embedded Scheme bundle.
pub fn load_embedded_project_sources(entry_file: &str) -> Result<ProjectSources, String> {
    let norm_entry = entry_file.strip_prefix("./").unwrap_or(entry_file);
    let mut entry_source = None;
    let mut virtual_modules = HashMap::new();

    for &(rel_path, src) in embedded::EMBEDDED_SCM_FILES {
        if rel_path == norm_entry {
            entry_source = Some(src.to_string());
        }
        virtual_modules.insert(rel_path.to_string(), src.to_string());
        if let Some(stem) = rel_path.strip_suffix(".scm") {
            virtual_modules.insert(stem.to_string(), src.to_string());
        }
    }

    let entry_source = entry_source.ok_or_else(|| {
        format!(
            "Embedded WASM bundle ({}) is missing entry script '{}'",
            embedded::BUNDLED_PROJECT_NAME,
            norm_entry
        )
    })?;

    Ok(ProjectSources {
        root_dir: PathBuf::from(embedded::BUNDLED_PROJECT_NAME),
        entry_path: PathBuf::from(norm_entry),
        entry_source,
        virtual_modules,
    })
}

#[cfg(not(target_arch = "wasm32"))]
pub fn load_project_sources(script_dir: &Path, entry_file: &str) -> Result<ProjectSources, String> {
    if !script_dir.exists() {
        return Err(format!("Script directory does not exist: {:?}", script_dir));
    }
    if !script_dir.is_dir() {
        return Err(format!("Script path is not a directory: {:?}", script_dir));
    }
    let canonical_root = std::fs::canonicalize(script_dir)
        .map_err(|e| format!("Failed to resolve script directory {:?}: {e}", script_dir))?;
    let entry_path = canonical_root.join(entry_file);
    if !entry_path.is_file() {
        return Err(format!("Entry script not found: {:?}", entry_path));
    }
    let entry_source = std::fs::read_to_string(&entry_path)
        .map_err(|e| format!("Failed to read entry script {:?}: {e}", entry_path))?;
    Ok(ProjectSources {
        root_dir: canonical_root,
        entry_path,
        entry_source,
        virtual_modules: HashMap::new(),
    })
}

#[cfg(target_arch = "wasm32")]
pub fn load_project_sources(_script_dir: &Path, entry_file: &str) -> Result<ProjectSources, String> {
    load_embedded_project_sources(entry_file)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_virtual_module_resolver_and_optional_embedded_bundle() {
        let mut modules = HashMap::new();
        modules.insert("main.scm".to_string(), "(define x 1)".to_string());
        modules.insert("main".to_string(), "(define x 1)".to_string());
        let resolver = MapSourceModuleResolver::new(modules);
        assert!(resolver.exists("main.scm"));
        assert!(resolver.exists("./main.scm"));
        assert!(resolver.exists("main"));
        assert_eq!(resolver.resolve("main").as_deref(), Some("(define x 1)"));

        if !embedded::EMBEDDED_SCM_FILES.is_empty() {
            let sources = load_embedded_project_sources("main.scm").unwrap();
            assert!(!sources.entry_source.is_empty());
            assert!(sources.virtual_modules.contains_key("main.scm"));
        }
    }
}
