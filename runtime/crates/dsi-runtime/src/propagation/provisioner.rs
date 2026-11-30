use crate::envelope::now_ms;
use crate::envelope::persistence::InstanceStore;
use crate::propagation::identity::{init_descendant_storage, load_registry_instance};
use crate::propagation::inheritance::inherit_selected_packages;
use dsi_core::lineage::{LineageRecord, LineageStatus};
use rusqlite::{params, Connection};
use serde_json::{json, Value};
use std::path::Path;

/// Provision an independently governed descendant agent (`S_i^(v) -> S_j^(0)`) fail-closed (`AGT-06`, `AGT-08`).
pub fn approve_propagation(
    parent_store: &InstanceStore,
    data_dir: &Path,
    parent_id: &str,
    dna_version: &str,
    payload: &Value,
) -> Result<Value, String> {
    let parent = load_registry_instance(data_dir, parent_id)?
        .ok_or_else(|| format!("parent instance not found: {parent_id}"))?;
    if parent.status != "active" {
        return Err(format!(
            "propagation denied: parent '{parent_id}' is not active (status={})",
            parent.status
        ));
    }
    if !parent.can_propagate {
        return Err(format!(
            "AGT-08 denied: parent '{parent_id}' lacks further propagation authority"
        ));
    }

    let child_id = payload["child_agent_id"]
        .as_str()
        .filter(|s| !s.trim().is_empty())
        .ok_or_else(|| "missing child_agent_id".to_string())?
        .trim()
        .to_string();
    if child_id == parent_id || load_registry_instance(data_dir, &child_id)?.is_some() {
        return Err(format!("child_agent_id '{child_id}' already exists or conflicts with parent"));
    }

    let child_depth = parent.generation_depth + 1;
    let requested_max_depth = payload["max_depth"]
        .as_u64()
        .map(|v| v as u32)
        .unwrap_or(parent.max_depth)
        .min(parent.max_depth);
    if child_depth > parent.max_depth {
        return Err(format!(
            "AGT-08 denied: child depth {child_depth} exceeds authorized max_depth {}",
            parent.max_depth
        ));
    }

    let child_budget = payload["budget_usd"]
        .as_f64()
        .ok_or_else(|| "missing budget_usd allocation".to_string())?;
    let remaining_parent = (parent.lineage_budget_usd - parent.spent_budget_usd).max(0.0);
    if child_budget <= 0.0 || child_budget > remaining_parent {
        return Err(format!(
            "budget quota denied: requested ${child_budget:.2} exceeds remaining parent budget ${remaining_parent:.2}"
        ));
    }

    let can_child_propagate = payload["can_propagate"].as_bool().unwrap_or(false)
        && child_depth < requested_max_depth;
    let approval_id = payload["approval_id"]
        .as_str()
        .filter(|s| !s.trim().is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| format!("appr-prop-{}", uuid::Uuid::new_v4()));

    let package_ids: Vec<String> = payload["inherited_packages"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default();

    let ts = now_ms();
    let child_store = init_descendant_storage(data_dir, &child_id, dna_version, ts)?;
    let inherited_refs =
        inherit_selected_packages(parent_store, &child_store, data_dir, &package_ids, ts)?;

    let lineage = LineageRecord {
        schema_version: 1,
        agent_id: child_id.clone(),
        parent_agent_id: Some(parent_id.to_string()),
        generation_depth: child_depth,
        max_depth: requested_max_depth,
        can_propagate: can_child_propagate,
        inherited_packages: inherited_refs,
        excluded_domains: vec![
            "credentials".to_string(),
            "parent_private_memory".to_string(),
            "parent_conversation_history".to_string(),
        ],
        lineage_budget_usd: Some(child_budget),
        approval_id: approval_id.clone(),
        status: LineageStatus::Active,
        created_at_ms: ts.max(0) as u64,
    };
    lineage.validate().map_err(|e| e.to_string())?;

    let lineage_path = data_dir.join("instances").join(&child_id).join("lineage.json");
    std::fs::write(
        &lineage_path,
        serde_json::to_string_pretty(&lineage).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;

    // Deduct allocated budget from parent and register child in registry.sqlite
    let reg_conn = Connection::open(data_dir.join("registry/registry.sqlite"))
        .map_err(|e| e.to_string())?;
    reg_conn
        .execute(
            "UPDATE instances SET spent_budget_usd = spent_budget_usd + ?1 WHERE agent_id = ?2",
            params![child_budget, parent_id],
        )
        .map_err(|e| e.to_string())?;
    reg_conn
        .execute(
            "INSERT INTO instances (
                agent_id, parent_agent_id, generation_depth, max_depth, can_propagate,
                lineage_budget_usd, spent_budget_usd, dna_version, status, created_at_ms
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, 0.0, ?7, 'active', ?8)",
            params![
                child_id,
                parent_id,
                child_depth as i64,
                requested_max_depth as i64,
                if can_child_propagate { 1 } else { 0 },
                child_budget,
                dna_version,
                ts
            ],
        )
        .map_err(|e| e.to_string())?;

    let _ = child_store.append_audit(
        ts,
        &child_id,
        None,
        "provisioner",
        "lineage_initialized",
        &json!({ "parent_id": parent_id, "depth": child_depth, "approval_id": approval_id }).to_string(),
    );
    let _ = parent_store.append_audit(
        ts,
        parent_id,
        None,
        "owner",
        "approve_propagation",
        &json!({ "child_id": child_id, "depth": child_depth, "budget_usd": child_budget }).to_string(),
    );

    Ok(json!({ "lineage": lineage }))
}
