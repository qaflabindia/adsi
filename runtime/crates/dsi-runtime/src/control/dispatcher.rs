use crate::capability::artefacts::write_artifact;
use crate::capability::execution::calc_eval;
use crate::capability::filesystem::{fs_list, fs_read, fs_write};
use crate::capability::memory_io::memory_search;
use crate::capability::network::{net_fetch, NetPolicy};
use crate::control::worker_mgr::{run_worker_step, WorkerConfig};
use crate::envelope::now_ms;
use crate::envelope::persistence::{EventRow, InstanceStore};
use crate::envelope::task_store::GrantRow;
use crate::governance::action::authorize_tool_call;
use crate::governance::approvals::{request_hitl_approval, resolve_hitl_approval};
use crate::governance::input::{screen_text, wrap_untrusted_data};
use crate::governance::output::verify_task_outputs;
use dsi_core::ipc::{ErrorCode, IpcMethod};
use dsi_core::task::{Reversibility, TaskBudget, TaskOrigin, TaskRecord, TaskState};
use serde_json::{json, Value};
use std::path::Path;
use std::sync::Mutex;
use tokio::sync::broadcast;

pub struct DispatchCtx<'a> {
    pub agent_id: &'a str,
    pub data_dir: &'a Path,
    pub store: &'a Mutex<InstanceStore>,
    pub worker_cfg: &'a WorkerConfig,
    pub event_tx: &'a broadcast::Sender<EventRow>,
    pub known_secrets: &'a [&'a str],
}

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

pub async fn propose_task(
    ctx: &DispatchCtx<'_>,
    payload: &Value,
) -> Result<Value, (ErrorCode, String)> {
    let objective = payload["objective"]
        .as_str()
        .ok_or((ErrorCode::InvalidSchema, "missing objective".into()))?
        .trim()
        .to_string();
    if objective.is_empty() {
        return Err((ErrorCode::InvalidSchema, "objective cannot be empty".into()));
    }

    let screening = screen_text(&objective);
    if screening.injection_detected {
        let ts = now_ms();
        if let Ok(store) = ctx.store.lock() {
            let _ = store.append_audit(
                ts,
                ctx.agent_id,
                None,
                "l5_input_guard",
                "prompt_injection_detected",
                &json!({ "signals": screening.matched_signals }).to_string(),
            );
        }
        return Err((
            ErrorCode::PermissionDenied,
            format!("PRM-06 blocked objective due to injection signals: {:?}", screening.matched_signals),
        ));
    }

    // Use Python Strategy worker to decompose steps if not explicitly provided
    let (steps, scope_grants) = if let Some(explicit_steps) = payload["steps"].as_array() {
        let s: Vec<String> = explicit_steps
            .iter()
            .filter_map(|v| v.as_str().map(str::to_string))
            .collect();
        let g: Vec<String> = payload["scope_grants"]
            .as_array()
            .map(|arr| arr.iter().filter_map(|v| v.as_str().map(str::to_string)).collect())
            .unwrap_or_default();
        (s, g)
    } else {
        let plan_out = run_worker_step(
            ctx.worker_cfg,
            IpcMethod::ProposeTask,
            json!({ "objective": objective }),
        )
        .await
        .map_err(|e| (ErrorCode::InternalError, e))?;
        let s = plan_out["steps"]
            .as_array()
            .map(|a| a.iter().filter_map(|v| v.as_str().map(str::to_string)).collect())
            .unwrap_or_else(|| vec!["Execute authorized objective".to_string()]);
        let g = plan_out["requested_grants"]
            .as_array()
            .map(|a| a.iter().filter_map(|v| v.as_str().map(str::to_string)).collect())
            .unwrap_or_default();
        (s, g)
    };

    let ts = now_ms();
    let task_id = format!("task-{}", uuid::Uuid::new_v4());
    let max_steps = payload["max_steps"].as_u64().unwrap_or(12).clamp(1, 64) as u32;
    let task = TaskRecord {
        schema_version: 1,
        task_id: task_id.clone(),
        agent_id: ctx.agent_id.to_string(),
        conversation_id: payload["conversation_id"].as_str().map(str::to_string),
        objective,
        origin: TaskOrigin::UserExplicit,
        owner: "local-owner".to_string(),
        state: TaskState::Proposed,
        budget: TaskBudget {
            max_tokens: payload["max_tokens"].as_u64().unwrap_or(50_000),
            max_cost_usd: payload["max_cost_usd"].as_f64().unwrap_or(1.0),
            max_steps,
            max_duration_ms: payload["max_duration_ms"].as_u64().unwrap_or(120_000),
        },
        scope_grants,
        reversibility: Reversibility::Mixed,
        outcome_summary: None,
        created_at_ms: ts as u64,
        updated_at_ms: ts as u64,
    };

    {
        let store = ctx
            .store
            .lock()
            .map_err(|_| (ErrorCode::InternalError, "lock".into()))?;
        store
            .insert_task(&task)
            .map_err(|e| (ErrorCode::InternalError, e.to_string()))?;
        store
            .add_task_steps(&task_id, &steps, ts)
            .map_err(|e| (ErrorCode::InternalError, e.to_string()))?;
        let _ = store.append_audit(
            ts,
            ctx.agent_id,
            Some(&task_id),
            "strategy_worker",
            "propose_task",
            &json!({ "steps": steps.len() }).to_string(),
        );
    }

    emit(ctx, Some(&task_id), "task_updated", json!({ "task": task, "steps": steps }));
    Ok(json!({ "task": task, "steps": steps }))
}

pub fn authorise_task(
    ctx: &DispatchCtx<'_>,
    payload: &Value,
) -> Result<Value, (ErrorCode, String)> {
    let task_id = payload["task_id"]
        .as_str()
        .ok_or((ErrorCode::InvalidSchema, "missing task_id".into()))?;
    let ts = now_ms();
    let ttl_ms = payload["grant_ttl_ms"].as_i64();

    let (task, grants_added) = {
        let store = ctx
            .store
            .lock()
            .map_err(|_| (ErrorCode::InternalError, "lock".into()))?;

        store
            .transition_task(task_id, TaskState::Authorised, None, ts)
            .map_err(|e| (ErrorCode::Conflict, e))?;
        store
            .transition_task(task_id, TaskState::Queued, None, ts)
            .map_err(|e| (ErrorCode::Conflict, e))?;
        let running = store
            .transition_task(task_id, TaskState::Running, None, ts)
            .map_err(|e| (ErrorCode::Conflict, e))?;

        let mut added = Vec::new();
        if let Some(grants) = payload["grants"].as_array() {
            for g in grants {
                let cap = g["capability"]
                    .as_str()
                    .ok_or((ErrorCode::InvalidSchema, "grant missing capability".into()))?;
                let scope = g["scope"]
                    .as_str()
                    .ok_or((ErrorCode::InvalidSchema, "grant missing scope".into()))?;
                let rev = g["reversibility"].as_str().unwrap_or("reversible");
                let expires_at_ms = g["expires_at_ms"]
                    .as_i64()
                    .or_else(|| ttl_ms.map(|t| ts + t));
                let row = GrantRow {
                    grant_id: format!("grant-{}", uuid::Uuid::new_v4()),
                    agent_id: ctx.agent_id.to_string(),
                    task_id: Some(task_id.to_string()),
                    capability: cap.to_string(),
                    scope: scope.to_string(),
                    reversibility: rev.to_string(),
                    expires_at_ms,
                    revoked: false,
                    created_at_ms: ts,
                };
                store
                    .add_grant(&row)
                    .map_err(|e| (ErrorCode::InternalError, e.to_string()))?;
                added.push(row);
            }
        }

        let _ = store.append_audit(
            ts,
            ctx.agent_id,
            Some(task_id),
            "owner",
            "authorise_task",
            &json!({ "grants_added": added.len() }).to_string(),
        );
        (running, added)
    };

    emit(ctx, Some(task_id), "task_updated", json!({ "task": task }));
    Ok(json!({ "task": task, "grants": grants_added }))
}

pub async fn request_tool(
    ctx: &DispatchCtx<'_>,
    payload: &Value,
) -> Result<Value, (ErrorCode, String)> {
    let task_id = payload["task_id"]
        .as_str()
        .ok_or((ErrorCode::InvalidSchema, "missing task_id".into()))?;
    let tool_name = payload["tool"]
        .as_str()
        .ok_or((ErrorCode::InvalidSchema, "missing tool".into()))?;
    let args = &payload["args"];
    let ts = now_ms();

    let (decision, net_policy) = {
        let store = ctx
            .store
            .lock()
            .map_err(|_| (ErrorCode::InternalError, "lock".into()))?;
        let task = store
            .get_task(task_id)
            .map_err(|e| (ErrorCode::InternalError, e.to_string()))?
            .ok_or((ErrorCode::NotFound, format!("task not found: {task_id}")))?;
        if task.state != TaskState::Running {
            return Err((
                ErrorCode::Conflict,
                format!("task {task_id} is not running (state={:?})", task.state),
            ));
        }

        let attempts = store.count_task_attempts(task_id).unwrap_or(0);
        if attempts >= task.budget.max_steps {
            let _ = store.transition_task(
                task_id,
                TaskState::Failed,
                Some("task step budget exhausted"),
                ts,
            );
            return Err((
                ErrorCode::BudgetExceeded,
                format!("task step budget exhausted ({attempts} >= {})", task.budget.max_steps),
            ));
        }

        let decision = match authorize_tool_call(&store, ctx.agent_id, task_id, tool_name, args, ts) {
            Ok(d) => d,
            Err(reason) => {
                let _ = store.record_action_attempt(
                    &uuid::Uuid::new_v4().to_string(),
                    task_id,
                    tool_name,
                    &args.to_string(),
                    "denied",
                    "denied",
                    Some(&reason),
                    ts,
                );
                let _ = store.append_audit(
                    ts,
                    ctx.agent_id,
                    Some(task_id),
                    "l5_action_gate",
                    "tool_denied",
                    &json!({ "tool": tool_name, "reason": reason }).to_string(),
                );
                return Err((ErrorCode::PermissionDenied, reason));
            }
        };

        if decision.requires_hitl && !payload["approved_override"].as_bool().unwrap_or(false) {
            let approval = request_hitl_approval(
                &store,
                task_id,
                tool_name,
                &decision.target,
                &decision.reversibility,
                &args.to_string(),
                ts,
            )
            .map_err(|e| (ErrorCode::InternalError, e))?;

            let _ = store.record_action_attempt(
                &approval.approval_id,
                task_id,
                tool_name,
                &json!({ "tool": tool_name, "args": args }).to_string(),
                "awaiting_approval",
                "pending",
                None,
                ts,
            );
            let _ = store.append_audit(
                ts,
                ctx.agent_id,
                Some(task_id),
                "l5_hitl",
                "approval_requested",
                &json!({ "approval_id": approval.approval_id, "tool": tool_name, "target": decision.target }).to_string(),
            );
            drop(store);
            emit(
                ctx,
                Some(task_id),
                "approval_requested",
                json!({ "approval": approval }),
            );
            return Ok(json!({ "status": "awaiting_approval", "approval": approval }));
        }

        let allowed_domains: Vec<String> = store
            .list_active_grants(ctx.agent_id, task_id, "net.fetch")
            .unwrap_or_default()
            .into_iter()
            .filter(|g| !g.revoked && g.expires_at_ms.is_none_or(|e| e > ts))
            .map(|g| g.scope)
            .collect();

        (decision, NetPolicy { allowed_domains, allow_loopback_hosts: Vec::new() })
    };

    execute_authorized_tool(ctx, task_id, &decision.tool_name, args, &net_policy).await
}

async fn execute_authorized_tool(
    ctx: &DispatchCtx<'_>,
    task_id: &str,
    tool_name: &str,
    args: &Value,
    net_policy: &NetPolicy,
) -> Result<Value, (ErrorCode, String)> {
    let instance_dir = ctx.data_dir.join("instances").join(ctx.agent_id);
    let workspace = instance_dir.join("workspace");
    let artefacts_dir = instance_dir.join("artefacts");

    let raw_result = match tool_name {
        "fs.list" => fs_list(&workspace, args["path"].as_str().unwrap_or(".")),
        "fs.read" => fs_read(&workspace, args["path"].as_str().unwrap_or("")),
        "fs.write" => fs_write(
            &workspace,
            args["path"].as_str().unwrap_or(""),
            args["content"].as_str().unwrap_or(""),
        ),
        "net.fetch" => net_fetch(args["url"].as_str().unwrap_or(""), net_policy).await,
        "calc.eval" => calc_eval(args["expression"].as_str().unwrap_or("")),
        "artefact.write" => {
            let store = ctx
                .store
                .lock()
                .map_err(|_| (ErrorCode::InternalError, "lock".into()))?;
            write_artifact(
                &store,
                &artefacts_dir,
                Some(task_id),
                args["filename"].as_str().unwrap_or("output.md"),
                args["media_type"].as_str().unwrap_or("text/markdown"),
                args["content"].as_str().unwrap_or(""),
                args.get("provenance").map(|v| v.to_string()).as_deref(),
            )
            .and_then(|row| serde_json::to_value(row).map_err(|e| e.to_string()))
        }
        "memory.search" => {
            let store = ctx
                .store
                .lock()
                .map_err(|_| (ErrorCode::InternalError, "lock".into()))?;
            memory_search(&store, args["query"].as_str().unwrap_or(""), 10)
        }
        _ => Err(format!("unknown tool: {tool_name}")),
    };

    let ts = now_ms();
    match raw_result {
        Ok(mut output) => {
            // Indirect injection screening (`PRM-08`) on external content / file reads
            if matches!(tool_name, "fs.read" | "net.fetch") {
                let text = output["content"]
                    .as_str()
                    .or_else(|| output["body"].as_str())
                    .unwrap_or("")
                    .to_string();
                let screening = screen_text(&text);
                if screening.injection_detected {
                    if let Ok(store) = ctx.store.lock() {
                        let _ = store.append_audit(
                            ts,
                            ctx.agent_id,
                            Some(task_id),
                            "l5_input_guard",
                            "indirect_injection_flagged",
                            &json!({ "tool": tool_name, "signals": screening.matched_signals }).to_string(),
                        );
                    }
                    output["indirect_injection_detected"] = json!(true);
                    output["injection_signals"] = json!(screening.matched_signals);
                }
                output["wrapped_untrusted_data"] =
                    json!(wrap_untrusted_data(tool_name, &text));
            }

            if let Ok(store) = ctx.store.lock() {
                let _ = store.record_action_attempt(
                    &uuid::Uuid::new_v4().to_string(),
                    task_id,
                    tool_name,
                    &args.to_string(),
                    "allowed",
                    "succeeded",
                    Some(&output.to_string()),
                    ts,
                );
                let _ = store.append_audit(
                    ts,
                    ctx.agent_id,
                    Some(task_id),
                    "l1_broker",
                    "tool_executed",
                    &json!({ "tool": tool_name }).to_string(),
                );
            }
            emit(
                ctx,
                Some(task_id),
                "tool_executed",
                json!({ "tool": tool_name, "output": output }),
            );
            Ok(json!({ "status": "succeeded", "tool": tool_name, "output": output }))
        }
        Err(reason) => {
            if let Ok(store) = ctx.store.lock() {
                let _ = store.record_action_attempt(
                    &uuid::Uuid::new_v4().to_string(),
                    task_id,
                    tool_name,
                    &args.to_string(),
                    "allowed",
                    "failed",
                    Some(&reason),
                    ts,
                );
                let _ = store.append_audit(
                    ts,
                    ctx.agent_id,
                    Some(task_id),
                    "l1_broker",
                    "tool_failed",
                    &json!({ "tool": tool_name, "reason": reason }).to_string(),
                );
            }
            Err((ErrorCode::PermissionDenied, reason))
        }
    }
}

pub async fn resolve_approval(
    ctx: &DispatchCtx<'_>,
    payload: &Value,
    approved: bool,
) -> Result<Value, (ErrorCode, String)> {
    let approval_id = payload["approval_id"]
        .as_str()
        .ok_or((ErrorCode::InvalidSchema, "missing approval_id".into()))?;
    let ts = now_ms();

    let (row, pending_input) = {
        let store = ctx
            .store
            .lock()
            .map_err(|_| (ErrorCode::InternalError, "lock".into()))?;
        let row = resolve_hitl_approval(&store, approval_id, approved, ts)
            .map_err(|e| (ErrorCode::Conflict, e))?;

        let input_raw: Option<String> = store
            .conn()
            .query_row(
                "SELECT input_json FROM action_attempts WHERE attempt_id = ?1",
                rusqlite::params![approval_id],
                |r| r.get(0),
            )
            .ok();
        let _ = store.append_audit(
            ts,
            ctx.agent_id,
            Some(&row.task_id),
            "owner",
            if approved { "approval_granted" } else { "approval_denied" },
            &json!({ "approval_id": approval_id, "target": row.target }).to_string(),
        );
        (row, input_raw)
    };

    emit(
        ctx,
        Some(&row.task_id),
        "approval_resolved",
        json!({ "approval": row }),
    );

    if approved
        && let Some(raw) = pending_input
        && let Ok(parsed) = serde_json::from_str::<Value>(&raw)
        && let Some(tool_name) = parsed["tool"].as_str()
    {
        let res = execute_authorized_tool(
            ctx,
            &row.task_id,
            tool_name,
            &parsed["args"],
            &NetPolicy::default(),
        )
        .await?;
        return Ok(json!({ "approval": row, "execution": res }));
    }

    Ok(json!({ "approval": row }))
}

pub fn complete_task(
    ctx: &DispatchCtx<'_>,
    payload: &Value,
) -> Result<Value, (ErrorCode, String)> {
    let task_id = payload["task_id"]
        .as_str()
        .ok_or((ErrorCode::InvalidSchema, "missing task_id".into()))?;
    let summary = payload["summary"].as_str().unwrap_or("Completed");
    let ts = now_ms();

    let completed = {
        let store = ctx
            .store
            .lock()
            .map_err(|_| (ErrorCode::InternalError, "lock".into()))?;
        store
            .transition_task(task_id, TaskState::Verifying, None, ts)
            .map_err(|e| (ErrorCode::Conflict, e))?;
        let verified_summary = verify_task_outputs(&store, task_id, summary, ctx.known_secrets)
            .map_err(|e| (ErrorCode::InternalError, e))?;
        let done = store
            .transition_task(task_id, TaskState::Completed, Some(&verified_summary), ts)
            .map_err(|e| (ErrorCode::Conflict, e))?;
        let _ = store.append_audit(
            ts,
            ctx.agent_id,
            Some(task_id),
            "l5_output_guard",
            "task_completed",
            &json!({ "verified": true }).to_string(),
        );
        done
    };

    emit(ctx, Some(task_id), "task_updated", json!({ "task": completed }));
    Ok(json!({ "task": completed }))
}
