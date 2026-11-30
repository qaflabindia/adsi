use crate::envelope::now_ms;
use crate::envelope::persistence::InstanceStore;
use crate::envelope::task_store::ArtifactRow;
use sha2::{Digest, Sha256};
use std::path::Path;

pub fn write_artifact(
    store: &InstanceStore,
    artefacts_dir: &Path,
    task_id: Option<&str>,
    filename: &str,
    media_type: &str,
    content: &str,
    provenance_json: Option<&str>,
) -> Result<ArtifactRow, String> {
    std::fs::create_dir_all(artefacts_dir).map_err(|e| e.to_string())?;
    let safe_name: String = filename
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    if safe_name.is_empty() || safe_name.starts_with('.') {
        return Err("invalid artifact filename".into());
    }

    let digest = Sha256::digest(content.as_bytes());
    let mut sha = String::with_capacity(64);
    for b in digest {
        use std::fmt::Write;
        let _ = write!(&mut sha, "{b:02x}");
    }

    let stored_name = format!("{}_{}", &sha[..12], safe_name);
    let abs_path = artefacts_dir.join(&stored_name);
    std::fs::write(&abs_path, content.as_bytes()).map_err(|e| e.to_string())?;

    let row = ArtifactRow {
        artifact_id: uuid::Uuid::new_v4().to_string(),
        task_id: task_id.map(str::to_string),
        path: abs_path.to_string_lossy().to_string(),
        sha256: sha,
        media_type: media_type.to_string(),
        provenance_json: provenance_json.map(str::to_string),
        created_at_ms: now_ms(),
    };
    store.insert_artifact(&row).map_err(|e| e.to_string())?;
    Ok(row)
}
