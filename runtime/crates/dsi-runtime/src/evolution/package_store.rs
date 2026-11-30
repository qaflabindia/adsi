use crate::envelope::persistence::{InstanceStore, StoreError};
use dsi_core::capability::{CapabilityPackage, LifecycleState};
use dsi_core::evaluation::EvaluationReport;
use rusqlite::{params, Connection};
use sha2::{Digest, Sha256};
use std::path::Path;

pub fn compute_package_hash(pkg: &CapabilityPackage) -> Result<String, StoreError> {
    let mut canonical = pkg.clone();
    canonical.content_hash = None;
    canonical.lifecycle_state = LifecycleState::Candidate;
    let bytes = serde_json::to_vec(&canonical)?;
    let digest = Sha256::digest(&bytes);
    let mut hex = String::with_capacity(64);
    for b in digest {
        use std::fmt::Write;
        let _ = write!(&mut hex, "{b:02x}");
    }
    Ok(hex)
}

pub fn lifecycle_to_str(state: &LifecycleState) -> &'static str {
    match state {
        LifecycleState::Documented => "documented",
        LifecycleState::Requested => "requested",
        LifecycleState::Candidate => "candidate",
        LifecycleState::Tested => "tested",
        LifecycleState::Approved => "approved",
        LifecycleState::Active => "active",
        LifecycleState::Suspended => "suspended",
        LifecycleState::Quarantined => "quarantined",
        LifecycleState::Retired => "retired",
    }
}

pub fn save_skill_package(
    store: &InstanceStore,
    pkg: &CapabilityPackage,
    now_ms: i64,
) -> Result<(), StoreError> {
    let kind_str = serde_json::to_value(&pkg.kind)?
        .as_str()
        .unwrap_or("declarative_rule")
        .to_string();
    let state_str = lifecycle_to_str(&pkg.lifecycle_state);
    let manifest_json = serde_json::to_string_pretty(pkg)?;

    store.conn().execute(
        "INSERT OR REPLACE INTO skill_versions (
            package_id, version, content_hash, kind, lifecycle_state, manifest_json, updated_at_ms
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![
            pkg.package_id,
            pkg.version,
            pkg.content_hash,
            kind_str,
            state_str,
            manifest_json,
            now_ms
        ],
    )?;
    Ok(())
}

pub fn get_skill_version(
    store: &InstanceStore,
    package_id: &str,
    version: &str,
) -> Result<Option<CapabilityPackage>, StoreError> {
    let mut stmt = store.conn().prepare(
        "SELECT manifest_json FROM skill_versions WHERE package_id = ?1 AND version = ?2",
    )?;
    let mut rows = stmt.query_map(params![package_id, version], |r| r.get::<_, String>(0))?;
    match rows.next() {
        Some(raw) => Ok(Some(serde_json::from_str(&raw?)?)),
        None => Ok(None),
    }
}

pub fn get_active_skill(
    store: &InstanceStore,
    package_id: &str,
) -> Result<Option<CapabilityPackage>, StoreError> {
    let mut stmt = store.conn().prepare(
        "SELECT manifest_json FROM skill_versions
         WHERE package_id = ?1 AND lifecycle_state = 'active'
         ORDER BY updated_at_ms DESC LIMIT 1",
    )?;
    let mut rows = stmt.query_map(params![package_id], |r| r.get::<_, String>(0))?;
    match rows.next() {
        Some(raw) => Ok(Some(serde_json::from_str(&raw?)?)),
        None => Ok(None),
    }
}

pub fn list_skills(store: &InstanceStore) -> Result<Vec<CapabilityPackage>, StoreError> {
    let mut stmt = store
        .conn()
        .prepare("SELECT manifest_json FROM skill_versions ORDER BY updated_at_ms DESC")?;
    let rows = stmt
        .query_map([], |r| r.get::<_, String>(0))?
        .collect::<Result<Vec<_>, _>>()?;
    let mut out = Vec::with_capacity(rows.len());
    for raw in rows {
        out.push(serde_json::from_str(&raw)?);
    }
    Ok(out)
}

pub fn save_evaluation_report(
    store: &InstanceStore,
    report: &EvaluationReport,
) -> Result<(), StoreError> {
    let report_json = serde_json::to_string_pretty(report)?;
    store.conn().execute(
        "INSERT OR REPLACE INTO evaluation_reports (
            evaluation_id, package_id, candidate_version, passed, report_json, recorded_at_ms
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![
            report.evaluation_id,
            report.package_id,
            report.candidate_version,
            if report.passed { 1 } else { 0 },
            report_json,
            report.recorded_at_ms as i64
        ],
    )?;
    Ok(())
}

pub fn latest_evaluation(
    store: &InstanceStore,
    package_id: &str,
    version: &str,
) -> Result<Option<EvaluationReport>, StoreError> {
    let mut stmt = store.conn().prepare(
        "SELECT report_json FROM evaluation_reports
         WHERE package_id = ?1 AND candidate_version = ?2
         ORDER BY recorded_at_ms DESC LIMIT 1",
    )?;
    let mut rows = stmt.query_map(params![package_id, version], |r| r.get::<_, String>(0))?;
    match rows.next() {
        Some(raw) => Ok(Some(serde_json::from_str(&raw?)?)),
        None => Ok(None),
    }
}

/// Write immutable content-addressed package artifact to `registry/shared_packages/<sha256>.json`
/// and register in `registry/registry.sqlite`.
pub fn persist_immutable_shared_package(
    data_dir: &Path,
    pkg: &CapabilityPackage,
    hash: &str,
    now_ms: i64,
) -> Result<(), StoreError> {
    let pkg_dir = data_dir.join("registry/shared_packages");
    std::fs::create_dir_all(&pkg_dir)?;
    let pkg_file = pkg_dir.join(format!("{hash}.json"));
    if !pkg_file.exists() {
        std::fs::write(&pkg_file, serde_json::to_string_pretty(pkg)?)?;
    }

    let reg_db = data_dir.join("registry/registry.sqlite");
    let conn = Connection::open(reg_db)?;
    let kind_str = serde_json::to_value(&pkg.kind)?
        .as_str()
        .unwrap_or("declarative_rule")
        .to_string();
    conn.execute(
        "INSERT OR IGNORE INTO shared_packages (content_hash, package_id, version, kind, created_at_ms)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![hash, pkg.package_id, pkg.version, kind_str, now_ms],
    )?;
    Ok(())
}
