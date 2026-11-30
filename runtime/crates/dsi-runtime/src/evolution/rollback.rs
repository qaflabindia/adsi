use crate::envelope::now_ms;
use crate::envelope::persistence::InstanceStore;
use crate::evolution::package_store::{
    get_active_skill, get_skill_version, list_skills, save_skill_package,
};
use dsi_core::capability::LifecycleState;
use serde_json::{json, Value};

/// Roll back an active capability to a prior verified version and quarantine the defective release (`CHG-05`, `OUT-06`).
pub fn rollback_skill(
    store: &InstanceStore,
    agent_id: &str,
    package_id: &str,
    target_version: Option<&str>,
) -> Result<Value, String> {
    let mut current = get_active_skill(store, package_id)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| format!("no active version for {package_id}"))?;

    let fallback_version = target_version
        .map(str::to_string)
        .or_else(|| current.supersedes_version.clone())
        .or_else(|| {
            list_skills(store).ok().and_then(|all| {
                all.into_iter()
                    .find(|p| {
                        p.package_id == package_id
                            && p.version != current.version
                            && matches!(
                                p.lifecycle_state,
                                LifecycleState::Retired | LifecycleState::Approved | LifecycleState::Tested
                            )
                    })
                    .map(|p| p.version)
            })
        })
        .ok_or_else(|| format!("no prior known-good version available for {package_id}"))?;

    let mut restored = get_skill_version(store, package_id, &fallback_version)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| format!("rollback target not found: {package_id}@{fallback_version}"))?;

    let ts = now_ms();
    current.lifecycle_state = LifecycleState::Quarantined;
    save_skill_package(store, &current, ts).map_err(|e| e.to_string())?;

    restored.lifecycle_state = LifecycleState::Active;
    save_skill_package(store, &restored, ts).map_err(|e| e.to_string())?;

    let _ = store.append_audit(
        ts,
        agent_id,
        None,
        "owner",
        "rollback_skill",
        &json!({
            "package_id": package_id,
            "quarantined_version": current.version,
            "restored_version": restored.version,
            "restored_hash": restored.content_hash
        })
        .to_string(),
    );

    Ok(json!({
        "quarantined": current,
        "restored_active": restored
    }))
}
