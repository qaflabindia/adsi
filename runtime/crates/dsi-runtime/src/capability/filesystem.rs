use serde_json::{json, Value};
use std::path::{Component, Path, PathBuf};

const MAX_READ_BYTES: usize = 512 * 1024;
const MAX_WRITE_BYTES: usize = 512 * 1024;

/// Resolve a relative workspace path safely, preventing `..` traversal and symlink escapes.
pub fn resolve_workspace_path(workspace_root: &Path, rel: &str, must_exist: bool) -> Result<PathBuf, String> {
    if rel.contains('\0') {
        return Err("null byte in path".into());
    }
    let rel_path = Path::new(rel);
    if rel_path.is_absolute() {
        return Err("absolute paths are not permitted".into());
    }
    for comp in rel_path.components() {
        if matches!(comp, Component::ParentDir | Component::RootDir | Component::Prefix(_)) {
            return Err("path traversal outside workspace is not permitted".into());
        }
    }

    let canon_root = workspace_root
        .canonicalize()
        .map_err(|e| format!("workspace root error: {e}"))?;
    let candidate = canon_root.join(rel_path);

    if must_exist {
        let meta = std::fs::symlink_metadata(&candidate)
            .map_err(|e| format!("path lookup failed: {e}"))?;
        let canon_target = candidate
            .canonicalize()
            .map_err(|e| format!("path resolve failed: {e}"))?;
        if !canon_target.starts_with(&canon_root) {
            return Err("symlink escape outside workspace denied".into());
        }
        if meta.file_type().is_symlink() && !canon_target.starts_with(&canon_root) {
            return Err("symlink target outside workspace denied".into());
        }
        return Ok(canon_target);
    }

    // For writes: verify existing ancestor stays inside workspace and target is not a symlink outside root.
    let parent = candidate
        .parent()
        .ok_or_else(|| "missing parent directory".to_string())?;
    let mut existing_ancestor = parent.to_path_buf();
    while !existing_ancestor.exists() {
        existing_ancestor = existing_ancestor
            .parent()
            .ok_or_else(|| "no existing workspace ancestor".to_string())?
            .to_path_buf();
    }
    let canon_ancestor = existing_ancestor
        .canonicalize()
        .map_err(|e| format!("ancestor canonicalize error: {e}"))?;
    if !canon_ancestor.starts_with(&canon_root) {
        return Err("symlink ancestor escape outside workspace denied".into());
    }
    if candidate.exists() {
        let canon_existing = candidate
            .canonicalize()
            .map_err(|e| format!("target canonicalize error: {e}"))?;
        if !canon_existing.starts_with(&canon_root) {
            return Err("existing symlink escape outside workspace denied".into());
        }
    }
    Ok(candidate)
}

pub fn fs_list(workspace_root: &Path, rel: &str) -> Result<Value, String> {
    let dir = if rel.trim().is_empty() || rel.trim() == "." {
        workspace_root.canonicalize().map_err(|e| e.to_string())?
    } else {
        resolve_workspace_path(workspace_root, rel, true)?
    };
    if !dir.is_dir() {
        return Err("target is not a directory".into());
    }
    let mut entries = Vec::new();
    for entry in std::fs::read_dir(&dir).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let name = entry.file_name().to_string_lossy().to_string();
        let meta = entry.metadata().ok();
        entries.push(json!({
            "name": name,
            "is_dir": meta.as_ref().is_some_and(|m| m.is_dir()),
            "bytes": meta.as_ref().map(|m| m.len()).unwrap_or(0)
        }));
    }
    Ok(json!({ "path": rel, "entries": entries }))
}

pub fn fs_read(workspace_root: &Path, rel: &str) -> Result<Value, String> {
    let target = resolve_workspace_path(workspace_root, rel, true)?;
    let bytes = std::fs::read(&target).map_err(|e| format!("read failed: {e}"))?;
    if bytes.len() > MAX_READ_BYTES {
        return Err(format!("file exceeds {MAX_READ_BYTES}-byte limit"));
    }
    let text = String::from_utf8_lossy(&bytes).to_string();
    Ok(json!({ "path": rel, "bytes": bytes.len(), "content": text }))
}

pub fn fs_write(workspace_root: &Path, rel: &str, content: &str) -> Result<Value, String> {
    if content.len() > MAX_WRITE_BYTES {
        return Err(format!("write exceeds {MAX_WRITE_BYTES}-byte limit"));
    }
    let target = resolve_workspace_path(workspace_root, rel, false)?;
    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    std::fs::write(&target, content.as_bytes()).map_err(|e| format!("write failed: {e}"))?;
    Ok(json!({ "path": rel, "bytes_written": content.len() }))
}
