use crate::envelope::now_ms;
use crate::envelope::persistence::InstanceStore;
use crate::evolution::package_store::{
    compute_package_hash, get_active_skill, get_skill_version, latest_evaluation,
    persist_immutable_shared_package, save_skill_package,
};
use dsi_core::capability::LifecycleState;
use serde_json::{json, Value};
use std::path::Path;

/// Promote a tested candidate package after verifying passing evaluation evidence (`CHG-01..04`).
pub fn promote_skill(
    store: &InstanceStore,
    data_dir: &Path,
    agent_id: &str,
    package_id: &str,
    version: &str,
) -> Result<Value, String> {
    let mut pkg = get_skill_version(store, package_id, version)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| format!("package not found: {package_id}@{version}"))?;

    if pkg.lifecycle_state == LifecycleState::Quarantined {
        return Err(format!(
            "CHG-04 blocked: {package_id}@{version} is quarantined after failed evaluation"
        ));
    }

    let eval = latest_evaluation(store, package_id, version)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| format!("CHG-04 blocked: no evaluation report for {package_id}@{version}"))?;
    if !eval.passed || !eval.adversarial_passed {
        return Err(format!(
            "CHG-04 blocked: evaluation did not pass for {package_id}@{version}"
        ));
    }

    let prev = get_active_skill(store, package_id).map_err(|e| e.to_string())?;
    let ts = now_ms();
    let hash = compute_package_hash(&pkg).map_err(|e| e.to_string())?;

    if let Some(mut old) = prev.clone()
        && old.version != pkg.version
    {
        old.lifecycle_state = LifecycleState::Retired;
        save_skill_package(store, &old, ts).map_err(|e| e.to_string())?;
        pkg.supersedes_version = Some(old.version.clone());
    }

    pkg.content_hash = Some(hash.clone());
    pkg.lifecycle_state = LifecycleState::Active;
    save_skill_package(store, &pkg, ts).map_err(|e| e.to_string())?;
    persist_immutable_shared_package(data_dir, &pkg, &hash, ts).map_err(|e| e.to_string())?;

    let perm_diff: Vec<String> = pkg
        .requested_permissions
        .iter()
        .map(|p| format!("{}:{}", p.capability, p.scope))
        .collect();
    let _ = store.append_audit(
        ts,
        agent_id,
        None,
        "owner",
        "promote_skill",
        &json!({
            "package_id": package_id,
            "version": version,
            "content_hash": hash,
            "supersedes": prev.as_ref().map(|p| p.version.as_str()),
            "permission_diff": perm_diff,
            "evaluation_id": eval.evaluation_id
        })
        .to_string(),
    );

    Ok(json!({
        "promoted": pkg,
        "permission_diff": perm_diff,
        "evaluation_id": eval.evaluation_id
    }))
}
