use crate::control::dispatcher::DispatchCtx;
use crate::control::worker_mgr::run_worker_step;
use crate::envelope::interfaces::{
    deactivate_view, get_view_spec, list_active_views, list_view_decisions, record_view_decision,
    save_view_spec, ViewDecisionRow,
};
use crate::envelope::now_ms;
use crate::envelope::persistence::EventRow;
use crate::governance::ensure_brain_acquired;
use crate::governance::ui_gate::{authorize_view_operation, validate_view_spec};
use dsi_core::interface::ViewSpec;
use dsi_core::ipc::{ErrorCode, IpcMethod};
use dsi_core::task::BrainReadiness;
use serde_json::{json, Value};

fn emit(ctx: &DispatchCtx<'_>, task_id: Option<&str>, ev_type: &str, payload: Value) {
    let ts = now_ms();
    let payload_json = payload.to_string();
    if let Ok(store) = ctx.store.lock()
        && let Ok(event_id) =
            store.record_event(ctx.agent_id, task_id, ev_type, &payload_json, ts)
    {
        let _ = ctx.event_tx.send(EventRow {
            event_id,
            agent_id: ctx.agent_id.to_string(),
            task_id: task_id.map(str::to_string),
            event_type: ev_type.to_string(),
            payload_json,
            created_at_ms: ts,
        });
    }
}

pub async fn render_view(
    ctx: &DispatchCtx<'_>,
    readiness: &BrainReadiness,
    payload: &Value,
) -> Result<Value, (ErrorCode, String)> {
    ensure_brain_acquired(readiness, "transfiguration")
        .map_err(|e| (ErrorCode::PermissionDenied, e))?;

    let action = payload["action"].as_str().unwrap_or("render");
    if action == "list" {
        let store = ctx
            .store
            .lock()
            .map_err(|_| (ErrorCode::InternalError, "lock".into()))?;
        let views = list_active_views(&store, ctx.agent_id)
            .map_err(|e| (ErrorCode::InternalError, e.to_string()))?;
        return Ok(json!({ "views": views }));
    }
    if action == "get" {
        let view_id = payload["view_id"]
            .as_str()
            .ok_or((ErrorCode::InvalidSchema, "missing view_id".into()))?;
        let store = ctx
            .store
            .lock()
            .map_err(|_| (ErrorCode::InternalError, "lock".into()))?;
        let view = get_view_spec(&store, view_id)
            .map_err(|e| (ErrorCode::InternalError, e.to_string()))?
            .ok_or((ErrorCode::NotFound, format!("view not found: {view_id}")))?;
        let decisions = list_view_decisions(&store, view_id)
            .map_err(|e| (ErrorCode::InternalError, e.to_string()))?;
        return Ok(json!({ "view": view, "decisions": decisions }));
    }
    if action == "contract" {
        let view_id = payload["view_id"]
            .as_str()
            .ok_or((ErrorCode::InvalidSchema, "missing view_id".into()))?;
        {
            let store = ctx
                .store
                .lock()
                .map_err(|_| (ErrorCode::InternalError, "lock".into()))?;
            deactivate_view(&store, view_id)
                .map_err(|e| (ErrorCode::InternalError, e.to_string()))?;
        }
        emit(ctx, None, "view_contracted", json!({ "view_id": view_id }));
        return Ok(json!({ "contracted": true, "view_id": view_id }));
    }

    let spec_val = if let Some(explicit) = payload.get("spec").filter(|v| !v.is_null()) {
        explicit.clone()
    } else {
        let worker_out = run_worker_step(
            ctx.worker_cfg,
            IpcMethod::RenderView,
            json!({
                "brain_ready": true,
                "task_id": payload["task_id"].as_str().unwrap_or("task-ui"),
                "intent": payload["intent"].as_str().unwrap_or("inventory_exceptions"),
                "data": payload.get("data").cloned().unwrap_or_else(|| json!({}))
            }),
        )
        .await
        .map_err(|e| (ErrorCode::InternalError, e))?;
        worker_out["view"].clone()
    };

    let spec: ViewSpec = serde_json::from_value(spec_val)
        .map_err(|e| (ErrorCode::InvalidSchema, format!("invalid ViewSpec: {e}")))?;

    if let Err(reason) = validate_view_spec(&spec) {
        let ts = now_ms();
        if let Ok(store) = ctx.store.lock() {
            let _ = store.append_audit(
                ts,
                ctx.agent_id,
                Some(&spec.task_id),
                "l5_ui_gate",
                "view_rejected",
                &json!({ "view_id": spec.view_id, "reason": reason }).to_string(),
            );
        }
        return Err((ErrorCode::InvalidSchema, reason));
    }

    let ts = now_ms();
    let interfaces_dir = ctx
        .data_dir
        .join("instances")
        .join(ctx.agent_id)
        .join("interfaces");
    let stored = {
        let store = ctx
            .store
            .lock()
            .map_err(|_| (ErrorCode::InternalError, "lock".into()))?;
        let row = save_view_spec(&store, &interfaces_dir, ctx.agent_id, &spec, ts)
            .map_err(|e| (ErrorCode::InternalError, e.to_string()))?;
        let _ = store.append_audit(
            ts,
            ctx.agent_id,
            Some(&spec.task_id),
            "l5_ui_gate",
            "view_transfigured",
            &json!({ "view_id": spec.view_id, "kind": row.kind }).to_string(),
        );
        row
    };

    emit(
        ctx,
        Some(&spec.task_id),
        "view_transfigured",
        json!({ "view": stored }),
    );
    Ok(json!({ "view": stored }))
}

pub fn submit_view_action(
    ctx: &DispatchCtx<'_>,
    readiness: &BrainReadiness,
    payload: &Value,
) -> Result<Value, (ErrorCode, String)> {
    ensure_brain_acquired(readiness, "transfiguration")
        .map_err(|e| (ErrorCode::PermissionDenied, e))?;

    let view_id = payload["view_id"]
        .as_str()
        .ok_or((ErrorCode::InvalidSchema, "missing view_id".into()))?;
    let action_id = payload["action_id"]
        .as_str()
        .ok_or((ErrorCode::InvalidSchema, "missing action_id".into()))?;
    let actor_role = payload["actor_role"].as_str().unwrap_or("owner");
    let values = payload.get("values").cloned().unwrap_or_else(|| json!({}));
    let ts = now_ms();

    let (stored, action) = {
        let store = ctx
            .store
            .lock()
            .map_err(|_| (ErrorCode::InternalError, "lock".into()))?;
        let stored = get_view_spec(&store, view_id)
            .map_err(|e| (ErrorCode::InternalError, e.to_string()))?
            .ok_or((ErrorCode::NotFound, format!("view not found: {view_id}")))?;
        let action = stored
            .spec
            .actions
            .iter()
            .find(|a| a.id == action_id)
            .cloned()
            .ok_or((
                ErrorCode::InvalidSchema,
                format!("unknown action_id '{action_id}' on view '{view_id}'"),
            ))?;
        (stored, action)
    };

    if let Err(reason) = authorize_view_operation(&action.operation, actor_role) {
        let denied = ViewDecisionRow {
            decision_id: format!("vdec-{}", uuid::Uuid::new_v4()),
            view_id: view_id.to_string(),
            task_id: stored.task_id.clone(),
            action_id: action_id.to_string(),
            operation: action.operation.clone(),
            actor_role: actor_role.to_string(),
            values_json: values.to_string(),
            decision_status: "denied".to_string(),
            created_at_ms: ts,
        };
        if let Ok(store) = ctx.store.lock() {
            let _ = record_view_decision(&store, &denied);
            let _ = store.append_audit(
                ts,
                ctx.agent_id,
                Some(&stored.task_id),
                actor_role,
                "view_action_denied",
                &json!({ "view_id": view_id, "operation": action.operation, "reason": reason }).to_string(),
            );
        }
        return Err((ErrorCode::PermissionDenied, reason));
    }

    let decision = ViewDecisionRow {
        decision_id: format!("vdec-{}", uuid::Uuid::new_v4()),
        view_id: view_id.to_string(),
        task_id: stored.task_id.clone(),
        action_id: action_id.to_string(),
        operation: action.operation.clone(),
        actor_role: actor_role.to_string(),
        values_json: values.to_string(),
        decision_status: "accepted".to_string(),
        created_at_ms: ts,
    };

    let should_contract = action.operation == "view.contract"
        || (stored.spec.contract_on_complete
            && matches!(
                action.operation.as_str(),
                "task.complete" | "inventory.accept_match" | "task.submit_parameters"
            )
            && payload["contract"].as_bool().unwrap_or(false));

    {
        let store = ctx
            .store
            .lock()
            .map_err(|_| (ErrorCode::InternalError, "lock".into()))?;
        record_view_decision(&store, &decision)
            .map_err(|e| (ErrorCode::InternalError, e.to_string()))?;
        if should_contract {
            let _ = deactivate_view(&store, view_id);
        }
        let _ = store.append_audit(
            ts,
            ctx.agent_id,
            Some(&stored.task_id),
            actor_role,
            "view_action_recorded",
            &json!({
                "decision_id": decision.decision_id,
                "view_id": view_id,
                "operation": action.operation,
                "contracted": should_contract
            })
            .to_string(),
        );
    }

    emit(
        ctx,
        Some(&stored.task_id),
        "view_action_recorded",
        json!({ "decision": decision }),
    );
    if should_contract {
        emit(
            ctx,
            Some(&stored.task_id),
            "view_contracted",
            json!({ "view_id": view_id }),
        );
    }

    Ok(json!({ "decision": decision, "contracted": should_contract }))
}
