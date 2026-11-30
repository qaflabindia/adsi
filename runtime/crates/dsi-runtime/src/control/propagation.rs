use crate::control::dispatcher::DispatchCtx;
use crate::control::worker_mgr::run_worker_step;
use crate::envelope::now_ms;
use crate::envelope::persistence::{EventRow, InstanceStore};
use crate::governance::ensure_brain_acquired;
use crate::propagation::identity::{list_registry_instances, load_registry_instance};
use crate::propagation::provisioner::approve_propagation;
use crate::propagation::termination::terminate_instance_tree;
use dsi_core::ipc::{ErrorCode, IpcMethod};
use dsi_core::task::BrainReadiness;
use serde_json::{json, Value};

fn emit(ctx: &DispatchCtx<'_>, ev_type: &str, payload: Value) {
    let ts = now_ms();
    let payload_json = payload.to_string();
    if let Ok(store) = ctx.store.lock()
        && let Ok(event_id) = store.record_event(ctx.agent_id, None, ev_type, &payload_json, ts)
    {
        let _ = ctx.event_tx.send(EventRow {
            event_id,
            agent_id: ctx.agent_id.to_string(),
            task_id: None,
            event_type: ev_type.to_string(),
            payload_json,
            created_at_ms: ts,
        });
    }
}

pub fn handle_list_instances(ctx: &DispatchCtx<'_>) -> Result<Value, (ErrorCode, String)> {
    let instances =
        list_registry_instances(ctx.data_dir).map_err(|e| (ErrorCode::InternalError, e))?;
    Ok(json!({ "instances": instances }))
}

pub async fn handle_propose_propagation(
    ctx: &DispatchCtx<'_>,
    readiness: &BrainReadiness,
    payload: &Value,
) -> Result<Value, (ErrorCode, String)> {
    ensure_brain_acquired(readiness, "propagation")
        .map_err(|e| (ErrorCode::PermissionDenied, e))?;

    let worker_out = run_worker_step(
        ctx.worker_cfg,
        IpcMethod::ProposePropagation,
        json!({
            "brain_ready": true,
            "parent_agent_id": ctx.agent_id,
            "domain": payload["domain"].as_str().unwrap_or("warehouse"),
            "child_agent_id": payload["child_agent_id"].as_str(),
            "inherited_packages": payload.get("inherited_packages").cloned().unwrap_or_else(|| json!([])),
            "budget_usd": payload["budget_usd"].as_f64().unwrap_or(2.0),
            "max_depth": payload["max_depth"].as_u64().unwrap_or(2),
            "can_propagate": payload["can_propagate"].as_bool().unwrap_or(true)
        }),
    )
    .await
    .map_err(|e| (ErrorCode::InternalError, e))?;

    Ok(json!({ "proposal": worker_out }))
}

pub fn handle_approve_propagation(
    ctx: &DispatchCtx<'_>,
    dna_version: &str,
    payload: &Value,
) -> Result<Value, (ErrorCode, String)> {
    let parent_id = payload["parent_agent_id"]
        .as_str()
        .unwrap_or(ctx.agent_id);

    let out = if parent_id == ctx.agent_id {
        let store = ctx
            .store
            .lock()
            .map_err(|_| (ErrorCode::InternalError, "lock".into()))?;
        approve_propagation(&store, ctx.data_dir, parent_id, dna_version, payload)
            .map_err(|e| (ErrorCode::PermissionDenied, e))?
    } else {
        let _exists = load_registry_instance(ctx.data_dir, parent_id)
            .map_err(|e| (ErrorCode::InternalError, e))?
            .ok_or((ErrorCode::NotFound, format!("parent not found: {parent_id}")))?;
        let parent_db = ctx
            .data_dir
            .join("instances")
            .join(parent_id)
            .join("state.sqlite");
        let parent_store =
            InstanceStore::open(&parent_db).map_err(|e| (ErrorCode::InternalError, e.to_string()))?;
        approve_propagation(&parent_store, ctx.data_dir, parent_id, dna_version, payload)
            .map_err(|e| (ErrorCode::PermissionDenied, e))?
    };

    emit(ctx, "instance_propagated", out.clone());
    Ok(out)
}

pub fn handle_terminate_tree(
    ctx: &DispatchCtx<'_>,
    target_id: &str,
    recursive: bool,
) -> Result<Vec<String>, (ErrorCode, String)> {
    let terminated = terminate_instance_tree(ctx.data_dir, target_id, recursive)
        .map_err(|e| (ErrorCode::InternalError, e))?;
    let ts = now_ms();
    if let Ok(store) = ctx.store.lock() {
        let _ = store.append_audit(
            ts,
            ctx.agent_id,
            None,
            "owner",
            "terminate_lineage_subtree",
            &json!({ "target": target_id, "terminated": terminated }).to_string(),
        );
    }
    emit(
        ctx,
        "instance_terminated",
        json!({ "terminated": terminated }),
    );
    Ok(terminated)
}
