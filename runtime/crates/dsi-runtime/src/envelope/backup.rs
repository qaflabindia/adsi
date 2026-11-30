use crate::envelope::now_ms;
use crate::envelope::persistence::InstanceStore;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

/// Export portable JSON bundle of authorized conversations, tasks, memory, schedules, and artifacts.
pub fn export_instance_bundle(
    store: &InstanceStore,
    agent_id: &str,
    export_path: &Path,
) -> Result<Value, String> {
    if let Some(parent) = export_path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let conversations = store.list_conversations(agent_id).map_err(|e| e.to_string())?;
    let mut all_messages = Vec::new();
    for conv in &conversations {
        if let Ok(msgs) = store.list_messages(&conv.conversation_id) {
            all_messages.extend(msgs);
        }
    }
    let tasks = store.list_tasks(agent_id).map_err(|e| e.to_string())?;
    let memory = store.list_memory(agent_id, false).map_err(|e| e.to_string())?;
    let schedules = store.list_schedules(agent_id).map_err(|e| e.to_string())?;
    let artifacts = store.list_artifacts(None).map_err(|e| e.to_string())?;

    let bundle = json!({
        "schema_version": 1,
        "agent_id": agent_id,
        "exported_at_ms": now_ms(),
        "privacy_disclosure": "Export excludes OS Keychain credentials. Deleting records does not retroactively rewrite immutable backup snapshots or audit hashes.",
        "conversations": conversations,
        "messages": all_messages,
        "tasks": tasks,
        "memory_records": memory,
        "schedules": schedules,
        "artifacts": artifacts
    });
    std::fs::write(export_path, serde_json::to_string_pretty(&bundle).unwrap())
        .map_err(|e| e.to_string())?;
    Ok(json!({
        "export_path": export_path.to_string_lossy(),
        "counts": {
            "conversations": conversations.len(),
            "messages": all_messages.len(),
            "tasks": tasks.len(),
            "memory_records": memory.len(),
            "schedules": schedules.len(),
            "artifacts": artifacts.len()
        }
    }))
}

/// Create a consistent SQLite backup snapshot using `VACUUM INTO` plus artefacts directory copy.
pub fn create_backup(store: &InstanceStore, data_dir: &Path, agent_id: &str) -> Result<PathBuf, String> {
    let ts = now_ms();
    let backup_dir = data_dir
        .join("backups")
        .join(format!("{agent_id}-{ts}"));
    std::fs::create_dir_all(&backup_dir).map_err(|e| e.to_string())?;
    let db_snap = backup_dir.join("state.sqlite");
    let escaped = db_snap.to_string_lossy().replace('\'', "''");
    store
        .conn()
        .execute_batch(&format!("VACUUM INTO '{escaped}';"))
        .map_err(|e| format!("backup vacuum failed: {e}"))?;

    let src_art = data_dir.join("instances").join(agent_id).join("artefacts");
    let dst_art = backup_dir.join("artefacts");
    if src_art.exists() {
        copy_dir_all(&src_art, &dst_art)?;
    }
    Ok(backup_dir)
}

/// Restore `state.sqlite` and `artefacts/` from a verified backup snapshot directory.
pub fn restore_backup(backup_dir: &Path, data_dir: &Path, agent_id: &str) -> Result<(), String> {
    let snap_db = backup_dir.join("state.sqlite");
    if !snap_db.exists() {
        return Err(format!("backup missing state.sqlite: {}", snap_db.display()));
    }
    let instance_dir = data_dir.join("instances").join(agent_id);
    std::fs::create_dir_all(&instance_dir).map_err(|e| e.to_string())?;
    for suffix in ["", "-wal", "-shm"] {
        let p = instance_dir.join(format!("state.sqlite{suffix}"));
        if p.exists() {
            let _ = std::fs::remove_file(p);
        }
    }
    std::fs::copy(&snap_db, instance_dir.join("state.sqlite")).map_err(|e| e.to_string())?;

    let snap_art = backup_dir.join("artefacts");
    if snap_art.exists() {
        copy_dir_all(&snap_art, &instance_dir.join("artefacts"))?;
    }
    Ok(())
}

fn copy_dir_all(src: &Path, dst: &Path) -> Result<(), String> {
    std::fs::create_dir_all(dst).map_err(|e| e.to_string())?;
    for entry in std::fs::read_dir(src).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let path = entry.path();
        let target = dst.join(entry.file_name());
        if path.is_dir() {
            copy_dir_all(&path, &target)?;
        } else {
            std::fs::copy(&path, &target).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}
