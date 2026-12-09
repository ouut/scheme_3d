use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

use macroquad::material::Material;
use macroquad::models::Mesh;
use macroquad::text::Font;
use macroquad::texture::{RenderTarget, Texture2D};

/// Host-side thread-local cache for GPU/rendering resources (`Texture2D`, `RenderTarget`,
/// `Font`, `Material`, `Mesh`). Lives outside the Steel VM heap so hot-reloading scripts reuses
/// already-loaded assets by path without leaking GPU memory.
#[derive(Default)]
struct AssetRegistry {
    base_dir: Option<PathBuf>,
    next_id: u64,
    memory_assets: HashMap<String, Vec<u8>>,
    textures: HashMap<u64, Texture2D>,
    texture_paths: HashMap<PathBuf, u64>,
    render_targets: HashMap<u64, (RenderTarget, u64)>, // (rt, backing texture id)
    fonts: HashMap<u64, Font>,
    font_paths: HashMap<PathBuf, u64>,
    materials: HashMap<u64, Material>,
    meshes: HashMap<u64, Mesh>,
}

impl AssetRegistry {
    fn alloc_id(&mut self) -> u64 {
        self.next_id += 1;
        self.next_id
    }
}

thread_local! {
    static ASSETS: RefCell<AssetRegistry> = RefCell::new(AssetRegistry::default());
}

fn normalize_memory_key(raw: &str) -> String {
    let norm = raw.replace('\\', "/");
    norm.strip_prefix("./").unwrap_or(&norm).to_string()
}

/// Inserts or replaces an in-memory asset (used by WebSocket/WASM hot-reload hosts)
/// and invalidates any cached GPU texture/font bound to that path so subsequent loads
/// pick up the updated bytes.
pub fn set_memory_asset(path: &str, bytes: Vec<u8>) {
    let key = normalize_memory_key(path);
    let cache_path = PathBuf::from(format!("memory://{key}"));
    ASSETS.with(|a| {
        let mut reg = a.borrow_mut();
        reg.memory_assets.insert(key, bytes);
        if let Some(tex_id) = reg.texture_paths.remove(&cache_path) {
            reg.textures.remove(&tex_id);
        }
        if let Some(font_id) = reg.font_paths.remove(&cache_path) {
            reg.fonts.remove(&font_id);
        }
    });
}

/// Removes an in-memory asset and invalidates any cached GPU handle for that path.
pub fn remove_memory_asset(path: &str) -> bool {
    let key = normalize_memory_key(path);
    let cache_path = PathBuf::from(format!("memory://{key}"));
    ASSETS.with(|a| {
        let mut reg = a.borrow_mut();
        let removed = reg.memory_assets.remove(&key).is_some();
        if let Some(tex_id) = reg.texture_paths.remove(&cache_path) {
            reg.textures.remove(&tex_id);
        }
        if let Some(font_id) = reg.font_paths.remove(&cache_path) {
            reg.fonts.remove(&font_id);
        }
        removed
    })
}

/// Clears all dynamically registered in-memory assets.
pub fn clear_memory_assets() {
    ASSETS.with(|a| {
        a.borrow_mut().memory_assets.clear();
    });
}

/// Invalidates cached GPU textures/fonts for a path (both disk and memory cache keys).
pub fn invalidate_cached_asset(path: &str) {
    let key = normalize_memory_key(path);
    let mem_path = PathBuf::from(format!("memory://{key}"));
    let resolved = resolve_asset_path(path);
    let canonical = std::fs::canonicalize(&resolved).unwrap_or(resolved);
    ASSETS.with(|a| {
        let mut reg = a.borrow_mut();
        for p in [&mem_path, &canonical] {
            if let Some(tex_id) = reg.texture_paths.remove(p) {
                reg.textures.remove(&tex_id);
            }
            if let Some(font_id) = reg.font_paths.remove(p) {
                reg.fonts.remove(&font_id);
            }
        }
    });
}

/// Clears all cached GPU handles (textures, render targets, fonts, materials, meshes).
/// Leaves `memory_assets` intact so a hard reset can reload assets from memory.
pub fn clear_all_caches() {
    ASSETS.with(|a| {
        let mut reg = a.borrow_mut();
        reg.textures.clear();
        reg.texture_paths.clear();
        reg.render_targets.clear();
        reg.fonts.clear();
        reg.font_paths.clear();
        reg.materials.clear();
        reg.meshes.clear();
    });
}

/// Sets the base script directory used to resolve relative asset paths.
pub fn set_asset_base_dir(dir: Option<PathBuf>) {
    ASSETS.with(|a| {
        a.borrow_mut().base_dir = dir;
    });
}

/// Resolves a user-provided asset path against the active script directory first,
/// falling back to the path as-is (relative to CWD or absolute).
pub fn resolve_asset_path(raw: &str) -> PathBuf {
    let p = Path::new(raw);
    if p.is_absolute() {
        return p.to_path_buf();
    }
    ASSETS.with(|a| {
        if let Some(base) = &a.borrow().base_dir {
            let candidate = base.join(p);
            if candidate.exists() {
                return candidate;
            }
        }
        p.to_path_buf()
    })
}

/// Reads asset bytes from dynamic in-memory assets first, then disk on desktop,
/// then the compile-time embedded WASM bundle.
/// Returns `(bytes, cache_key_path)`.
pub fn read_asset_bytes(raw: &str) -> Result<(Vec<u8>, PathBuf), String> {
    let key = normalize_memory_key(raw);
    let mem_hit = ASSETS.with(|a| a.borrow().memory_assets.get(&key).cloned());
    if let Some(bytes) = mem_hit {
        return Ok((bytes, PathBuf::from(format!("memory://{key}"))));
    }

    #[cfg(not(target_arch = "wasm32"))]
    {
        let resolved = resolve_asset_path(raw);
        if resolved.is_file() {
            let canonical = std::fs::canonicalize(&resolved).unwrap_or_else(|_| resolved.clone());
            let bytes = std::fs::read(&resolved)
                .map_err(|e| format!("failed to read {:?}: {e}", resolved))?;
            return Ok((bytes, canonical));
        }
    }

    if let Some(bytes) = crate::runtime::loader::embedded_asset_bytes(raw) {
        return Ok((bytes.to_vec(), PathBuf::from(format!("embedded://{raw}"))));
    }

    Err(format!("asset not found: {raw:?}"))
}

pub fn cached_texture_id(canonical_path: &Path) -> Option<u64> {
    ASSETS.with(|a| a.borrow().texture_paths.get(canonical_path).copied())
}

pub fn insert_texture(texture: Texture2D, canonical_path: Option<PathBuf>) -> u64 {
    ASSETS.with(|a| {
        let mut reg = a.borrow_mut();
        let id = reg.alloc_id();
        reg.textures.insert(id, texture);
        if let Some(path) = canonical_path {
            reg.texture_paths.insert(path, id);
        }
        id
    })
}

pub fn with_texture<R>(id: u64, f: impl FnOnce(&Texture2D) -> R) -> Option<R> {
    ASSETS.with(|a| a.borrow().textures.get(&id).map(f))
}

pub fn remove_texture(id: u64) -> bool {
    ASSETS.with(|a| {
        let mut reg = a.borrow_mut();
        if reg.textures.remove(&id).is_some() {
            reg.texture_paths.retain(|_, v| *v != id);
            true
        } else {
            false
        }
    })
}

pub fn insert_render_target(rt: RenderTarget) -> u64 {
    ASSETS.with(|a| {
        let mut reg = a.borrow_mut();
        let tex_id = reg.alloc_id();
        let rt_id = reg.alloc_id();
        let tex_clone = rt.texture.clone();
        reg.textures.insert(tex_id, tex_clone);
        reg.render_targets.insert(rt_id, (rt, tex_id));
        rt_id
    })
}

pub fn get_render_target(id: u64) -> Option<RenderTarget> {
    ASSETS.with(|a| a.borrow().render_targets.get(&id).map(|(rt, _)| rt.clone()))
}

pub fn get_render_target_texture_id(id: u64) -> Option<u64> {
    ASSETS.with(|a| a.borrow().render_targets.get(&id).map(|(_, tid)| *tid))
}

pub fn remove_render_target(id: u64) -> bool {
    ASSETS.with(|a| {
        let mut reg = a.borrow_mut();
        if let Some((_, tex_id)) = reg.render_targets.remove(&id) {
            reg.textures.remove(&tex_id);
            true
        } else {
            false
        }
    })
}

pub fn cached_font_id(canonical_path: &Path) -> Option<u64> {
    ASSETS.with(|a| a.borrow().font_paths.get(canonical_path).copied())
}

pub fn insert_font(font: Font, canonical_path: Option<PathBuf>) -> u64 {
    ASSETS.with(|a| {
        let mut reg = a.borrow_mut();
        let id = reg.alloc_id();
        reg.fonts.insert(id, font);
        if let Some(path) = canonical_path {
            reg.font_paths.insert(path, id);
        }
        id
    })
}

pub fn with_font<R>(id: u64, f: impl FnOnce(&Font) -> R) -> Option<R> {
    ASSETS.with(|a| a.borrow().fonts.get(&id).map(f))
}

pub fn remove_font(id: u64) -> bool {
    ASSETS.with(|a| {
        let mut reg = a.borrow_mut();
        if reg.fonts.remove(&id).is_some() {
            reg.font_paths.retain(|_, v| *v != id);
            true
        } else {
            false
        }
    })
}

pub fn insert_material(material: Material) -> u64 {
    ASSETS.with(|a| {
        let mut reg = a.borrow_mut();
        let id = reg.alloc_id();
        reg.materials.insert(id, material);
        id
    })
}

pub fn with_material<R>(id: u64, f: impl FnOnce(&Material) -> R) -> Option<R> {
    ASSETS.with(|a| a.borrow().materials.get(&id).map(f))
}

pub fn remove_material(id: u64) -> bool {
    ASSETS.with(|a| a.borrow_mut().materials.remove(&id).is_some())
}

pub fn insert_mesh(mesh: Mesh) -> u64 {
    ASSETS.with(|a| {
        let mut reg = a.borrow_mut();
        let id = reg.alloc_id();
        reg.meshes.insert(id, mesh);
        id
    })
}

pub fn with_mesh<R>(id: u64, f: impl FnOnce(&Mesh) -> R) -> Option<R> {
    ASSETS.with(|a| a.borrow().meshes.get(&id).map(f))
}

pub fn remove_mesh(id: u64) -> bool {
    ASSETS.with(|a| a.borrow_mut().meshes.remove(&id).is_some())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_resolve_asset_path_uses_base_dir() {
        let tmp = std::env::temp_dir().join(format!("scheme_3d_asset_test_{}", std::process::id()));
        std::fs::create_dir_all(&tmp).unwrap();
        let dummy = tmp.join("sprite.png");
        std::fs::write(&dummy, b"png").unwrap();

        set_asset_base_dir(Some(tmp.clone()));
        let resolved = resolve_asset_path("sprite.png");
        assert_eq!(resolved, dummy);

        set_asset_base_dir(None);
        let _ = std::fs::remove_dir_all(&tmp);
    }
}
