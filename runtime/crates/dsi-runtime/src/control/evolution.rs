use crate::control::dispatcher::DispatchCtx;
use crate::control::worker_mgr::run_worker_step;
use crate::envelope::now_ms;
use crate::envelope::persistence::EventRow;
use crate::evolution::declarative_engine::execute_declarative_rule;
use crate::evolution::evaluator_runner::evaluate_candidate;
use crate::evolution::package_store::{
    compute_package_hash, get_active_skill, list_skills, save_skill_package,
};
use crate::evolution::promoter::promote_skill;
use crate::evolution::rollback::rollback_skill;
use crate::governance::ensure_brain_acquired;
use crate::governance::sandbox::verify_platform_sandbox;
use dsi_core::capability::{CapabilityKind, CapabilityPackage, LifecycleState};
use dsi_core::ipc::{ErrorCode, IpcMethod};
use dsi_core::task::BrainReadiness;
use serde_json::{json, Value};
use std::path::Path;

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

pub fn handle_list_skills(
    ctx: &DispatchCtx<'_>,
    payload: &Value,
) -> Result<Value, (ErrorCode, String)> {
    let store = ctx
        .store
        .lock()
        .map_err(|_| (ErrorCode::InternalError, "lock".into()))?;
    let skills = list_skills(&store).map_err(|e| (ErrorCode::InternalError, e.to_string()))?;
    let include_sandbox = payload["check_sandbox"].as_bool().unwrap_or(false);
    let sandbox = if include_sandbox {
        Some(verify_platform_sandbox(&ctx.worker_cfg.python_bin))
    } else {
        None
    };
    Ok(json!({ "skills": skills, "sandbox": sandbox }))
}

pub async fn handle_propose_skill(
    ctx: &DispatchCtx<'_>,
    readiness: &BrainReadiness,
    payload: &Value,
) -> Result<Value, (ErrorCode, String)> {
    ensure_brain_acquired(readiness, "transmutation")
        .map_err(|e| (ErrorCode::PermissionDenied, e))?;

    let existing = {
        let store = ctx
            .store
            .lock()
            .map_err(|_| (ErrorCode::InternalError, "lock".into()))?;
        list_skills(&store).map_err(|e| (ErrorCode::InternalError, e.to_string()))?
    };

    let mut pkg: CapabilityPackage = if let Some(raw_pkg) = payload.get("package").filter(|v| !v.is_null()) {
        serde_json::from_value(raw_pkg.clone())
            .map_err(|e| (ErrorCode::InvalidSchema, format!("invalid CapabilityPackage: {e}")))?
    } else {
        let active_summaries: Vec<Value> = existing
            .iter()
            .filter(|s| s.lifecycle_state == LifecycleState::Active)
            .map(|s| json!({ "package_id": s.package_id, "version": s.version, "description": s.description }))
            .collect();
        let worker_out = run_worker_step(
            ctx.worker_cfg,
            IpcMethod::ProposeSkill,
            json!({
                "brain_ready": true,
                "objective": payload["objective"].as_str().unwrap_or(""),
                "sample_input": payload.get("sample_input").cloned().unwrap_or_else(|| json!({})),
                "existing_active_skills": active_summaries,
                "force_new": payload["force_new"].as_bool().unwrap_or(false),
                "target_version": payload["version"].as_str()
            }),
        )
        .await
        .map_err(|e| (ErrorCode::InternalError, e))?;

        if worker_out["action"].as_str() == Some("reuse") {
            let pid = worker_out["package_id"].as_str().unwrap_or("");
            let store = ctx
                .store
                .lock()
                .map_err(|_| (ErrorCode::InternalError, "lock".into()))?;
            if let Ok(Some(active)) = get_active_skill(&store, pid) {
                return Ok(json!({ "action": "reused_existing", "package": active }));
            }
        }

        serde_json::from_value(worker_out["package"].clone())
            .map_err(|e| (ErrorCode::InvalidSchema, format!("worker produced invalid package: {e}")))?
    };

    if pkg.kind == CapabilityKind::PythonSandboxed {
        let sb = verify_platform_sandbox(&ctx.worker_cfg.python_bin);
        if !sb.passed {
            return Err((
                ErrorCode::SandboxDisabled,
                format!("executable python_sandboxed candidate blocked: {}", sb.notes),
            ));
        }
    }

    pkg.lifecycle_state = LifecycleState::Candidate;
    let hash = compute_package_hash(&pkg).map_err(|e| (ErrorCode::InternalError, e.to_string()))?;
    pkg.content_hash = Some(hash);

    let ts = now_ms();
    {
        let store = ctx
            .store
            .lock()
            .map_err(|_| (ErrorCode::InternalError, "lock".into()))?;
        save_skill_package(&store, &pkg, ts).map_err(|e| (ErrorCode::InternalError, e.to_string()))?;
        let _ = store.append_audit(
            ts,
            ctx.agent_id,
            None,
            "strategy_worker",
            "propose_skill",
            &json!({ "package_id": pkg.package_id, "version": pkg.version, "content_hash": pkg.content_hash }).to_string(),
        );
    }

    emit(ctx, "skill_proposed", json!({ "package": pkg }));
    Ok(json!({ "action": "proposed_candidate", "package": pkg }))
}

pub fn handle_evaluate_skill(
    ctx: &DispatchCtx<'_>,
    eval_dir: &Path,
    readiness: &BrainReadiness,
    payload: &Value,
) -> Result<Value, (ErrorCode, String)> {
    ensure_brain_acquired(readiness, "transmutation")
        .map_err(|e| (ErrorCode::PermissionDenied, e))?;

    let package_id = payload["package_id"]
        .as_str()
        .ok_or((ErrorCode::InvalidSchema, "missing package_id".into()))?;
    let version = payload["version"]
        .as_str()
        .ok_or((ErrorCode::InvalidSchema, "missing version".into()))?;
    let suite_id = payload["suite_id"]
        .as_str()
        .ok_or((ErrorCode::InvalidSchema, "missing suite_id".into()))?;

    let (report, updated_pkg) = {
        let store = ctx
            .store
            .lock()
            .map_err(|_| (ErrorCode::InternalError, "lock".into()))?;
        let res = evaluate_candidate(
            &store,
            eval_dir,
            &ctx.worker_cfg.python_bin,
            package_id,
            version,
            suite_id,
        )
        .map_err(|e| {
            if e.starts_with("SANDBOX_DISABLED") {
                (ErrorCode::SandboxDisabled, e)
            } else {
                (ErrorCode::InternalError, e)
            }
        })?;
        let ts = now_ms();
        let _ = store.append_audit(
            ts,
            ctx.agent_id,
            None,
            "sealed_evaluator",
            "evaluate_skill",
            &json!({
                "package_id": package_id,
                "version": version,
                "suite_id": suite_id,
                "passed": res.0.passed,
                "cases_passed": res.0.cases_passed,
                "cases_total": res.0.cases_total
            })
            .to_string(),
        );
        res
    };

    emit(
        ctx,
        "skill_evaluated",
        json!({ "report": report, "package": updated_pkg }),
    );
    Ok(json!({ "report": report, "package": updated_pkg }))
}

pub fn handle_promote_skill(
    ctx: &DispatchCtx<'_>,
    readiness: &BrainReadiness,
    payload: &Value,
) -> Result<Value, (ErrorCode, String)> {
    ensure_brain_acquired(readiness, "transmutation")
        .map_err(|e| (ErrorCode::PermissionDenied, e))?;

    let package_id = payload["package_id"]
        .as_str()
        .ok_or((ErrorCode::InvalidSchema, "missing package_id".into()))?;
    let version = payload["version"]
        .as_str()
        .ok_or((ErrorCode::InvalidSchema, "missing version".into()))?;

    let out = {
        let store = ctx
            .store
            .lock()
            .map_err(|_| (ErrorCode::InternalError, "lock".into()))?;
        promote_skill(&store, ctx.data_dir, ctx.agent_id, package_id, version)
            .map_err(|e| (ErrorCode::Conflict, e))?
    };

    emit(ctx, "skill_promoted", out.clone());
    Ok(out)
}

pub fn handle_rollback_skill(
    ctx: &DispatchCtx<'_>,
    payload: &Value,
) -> Result<Value, (ErrorCode, String)> {
    let package_id = payload["package_id"]
        .as_str()
        .ok_or((ErrorCode::InvalidSchema, "missing package_id".into()))?;
    let target_version = payload["target_version"].as_str();

    let out = {
        let store = ctx
            .store
            .lock()
            .map_err(|_| (ErrorCode::InternalError, "lock".into()))?;
        rollback_skill(&store, ctx.agent_id, package_id, target_version)
            .map_err(|e| (ErrorCode::Conflict, e))?
    };

    emit(ctx, "skill_rolled_back", out.clone());
    Ok(out)
}

pub fn handle_invoke_skill(
    ctx: &DispatchCtx<'_>,
    payload: &Value,
) -> Result<Value, (ErrorCode, String)> {
    let package_id = payload["package_id"]
        .as_str()
        .ok_or((ErrorCode::InvalidSchema, "missing package_id".into()))?;
    let input = &payload["input"];
    let ts = now_ms();

    let store = ctx
        .store
        .lock()
        .map_err(|_| (ErrorCode::InternalError, "lock".into()))?;
    let active = get_active_skill(&store, package_id)
        .map_err(|e| (ErrorCode::InternalError, e.to_string()))?
        .ok_or((
            ErrorCode::NotFound,
            format!("no active verified skill registered for '{package_id}'"),
        ))?;

    let definition = active
        .definition
        .as_ref()
        .ok_or((ErrorCode::InternalError, "active skill missing definition".into()))?;

    let output = execute_declarative_rule(definition, input)
        .map_err(|e| (ErrorCode::InternalError, e))?;

    let _ = store.append_audit(
        ts,
        ctx.agent_id,
        None,
        "skill_runtime",
        "invoke_skill",
        &json!({
            "package_id": active.package_id,
            "version": active.version,
            "content_hash": active.content_hash
        })
        .to_string(),
    );

    Ok(json!({
        "package_id": active.package_id,
        "version": active.version,
        "content_hash": active.content_hash,
        "output": output
    }))
}
