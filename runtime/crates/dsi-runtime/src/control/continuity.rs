use crate::control::dispatcher::DispatchCtx;
use crate::control::worker_mgr::run_worker_step;
use crate::envelope::backup::{create_backup, export_instance_bundle, restore_backup};
use crate::envelope::continuity_store::{MemoryRecordRow, ScheduleRow};
use crate::envelope::now_ms;
use crate::envelope::persistence::{EventRow, InstanceStore};
use crate::envelope::scheduler::tick_schedules;
use dsi_core::ipc::{ErrorCode, IpcMethod};
use dsi_core::task::TaskState;
use serde_json::{json, Value};
use std::path::PathBuf;

pub fn reconcile_task(
    ctx: &DispatchCtx<'_>,
    payload: &Value,
) -> Result<Value, (ErrorCode, String)> {
    let task_id = payload["task_id"]
        .as_str()
        .ok_or((ErrorCode::InvalidSchema, "missing task_id".into()))?;
    let resolution = payload["resolution"]
        .as_str()
        .ok_or((ErrorCode::InvalidSchema, "missing resolution".into()))?;
    let next = match resolution {
        "complete" => TaskState::Completed,
        "retry" => TaskState::Running,
        "cancel" => TaskState::Cancelled,
        "fail" => TaskState::Failed,
        other => {
            return Err((
                ErrorCode::InvalidSchema,
                format!("invalid reconciliation resolution: {other}"),
            ))
        }
    };
    let ts = now_ms();
    let store = ctx
        .store
        .lock()
        .map_err(|_| (ErrorCode::InternalError, "lock".into()))?;
    let task = store
        .transition_task(
            task_id,
            next,
            payload["note"].as_str().or(Some("reconciled by owner")),
            ts,
        )
        .map_err(|e| (ErrorCode::Conflict, e))?;
    let _ = store.append_audit(
        ts,
        ctx.agent_id,
        Some(task_id),
        "owner",
        "reconcile_task",
        &json!({ "resolution": resolution }).to_string(),
    );
    drop(store);
    let _ = ctx.event_tx.send(EventRow {
        event_id: 0,
        agent_id: ctx.agent_id.to_string(),
        task_id: Some(task_id.to_string()),
        event_type: "task_updated".to_string(),
        payload_json: json!({ "task": task }).to_string(),
        created_at_ms: ts,
    });
    Ok(json!({ "task": task }))
}

pub fn manage_schedule(
    ctx: &DispatchCtx<'_>,
    payload: &Value,
) -> Result<Value, (ErrorCode, String)> {
    let action = payload["action"].as_str().unwrap_or("list");
    let ts = now_ms();
    let store = ctx
        .store
        .lock()
        .map_err(|_| (ErrorCode::InternalError, "lock".into()))?;

    match action {
        "create" => {
            let label = payload["label"]
                .as_str()
                .filter(|s| !s.trim().is_empty())
                .ok_or((ErrorCode::InvalidSchema, "missing schedule label".into()))?;
            let next_run_ms = payload["next_run_ms"].as_i64().unwrap_or(ts + 60_000);
            let cron_or_once = payload["cron_or_once"].as_str().unwrap_or("once").to_string();
            let row = ScheduleRow {
                schedule_id: format!("sched-{}", uuid::Uuid::new_v4()),
                agent_id: ctx.agent_id.to_string(),
                label: label.to_string(),
                cron_or_once,
                next_run_ms,
                last_run_ms: None,
                missed_count: 0,
                status: "active".to_string(),
                enabled: true,
                created_at_ms: ts,
            };
            store
                .insert_schedule(&row)
                .map_err(|e| (ErrorCode::InternalError, e.to_string()))?;
            Ok(json!({ "schedule": row }))
        }
        "cancel" => {
            let schedule_id = payload["schedule_id"]
                .as_str()
                .ok_or((ErrorCode::InvalidSchema, "missing schedule_id".into()))?;
            store
                .update_schedule_state(schedule_id, 0, None, 0, "cancelled", false)
                .map_err(|e| (ErrorCode::InternalError, e.to_string()))?;
            Ok(json!({ "cancelled": true, "schedule_id": schedule_id }))
        }
        "tick" => {
            let sim_now = payload["now_ms"].as_i64().unwrap_or(ts);
            let grace = payload["grace_ms"].as_i64();
            let report = tick_schedules(&store, ctx.agent_id, sim_now, grace)
                .map_err(|e| (ErrorCode::InternalError, e))?;
            for row in &report.fired {
                let _ = ctx.event_tx.send(EventRow {
                    event_id: 0,
                    agent_id: ctx.agent_id.to_string(),
                    task_id: None,
                    event_type: "reminder_due".to_string(),
                    payload_json: json!({ "schedule": row }).to_string(),
                    created_at_ms: sim_now,
                });
            }
            for row in &report.missed {
                let _ = ctx.event_tx.send(EventRow {
                    event_id: 0,
                    agent_id: ctx.agent_id.to_string(),
                    task_id: None,
                    event_type: "reminder_missed".to_string(),
                    payload_json: json!({ "schedule": row }).to_string(),
                    created_at_ms: sim_now,
                });
            }
            Ok(json!({ "report": report }))
        }
        _ => {
            let schedules = store
                .list_schedules(ctx.agent_id)
                .map_err(|e| (ErrorCode::InternalError, e.to_string()))?;
            Ok(json!({ "schedules": schedules }))
        }
    }
}

pub fn manage_memory(
    ctx: &DispatchCtx<'_>,
    payload: &Value,
) -> Result<Value, (ErrorCode, String)> {
    let action = payload["action"].as_str().unwrap_or("list");
    let ts = now_ms();
    let store = ctx
        .store
        .lock()
        .map_err(|_| (ErrorCode::InternalError, "lock".into()))?;

    match action {
        "add" => {
            let content = payload["content"]
                .as_str()
                .filter(|s| !s.trim().is_empty())
                .ok_or((ErrorCode::InvalidSchema, "missing memory content".into()))?;
            let label = payload["epistemic_label"]
                .as_str()
                .unwrap_or("observation")
                .to_string();
            let row = MemoryRecordRow {
                memory_id: format!("mem-{}", uuid::Uuid::new_v4()),
                agent_id: ctx.agent_id.to_string(),
                epistemic_label: label,
                content: content.to_string(),
                source_ref: payload["source_ref"].as_str().map(str::to_string),
                corrected_from_id: None,
                deleted: false,
                created_at_ms: ts,
                updated_at_ms: ts,
            };
            store
                .insert_memory(&row)
                .map_err(|e| (ErrorCode::InternalError, e.to_string()))?;
            Ok(json!({ "memory": row }))
        }
        "correct" => {
            let id = payload["memory_id"]
                .as_str()
                .ok_or((ErrorCode::InvalidSchema, "missing memory_id".into()))?;
            let content = payload["content"]
                .as_str()
                .ok_or((ErrorCode::InvalidSchema, "missing content".into()))?;
            let label = payload["epistemic_label"]
                .as_str()
                .unwrap_or("verified_result");
            let corrected = store
                .correct_memory(ctx.agent_id, id, content, label, ts)
                .map_err(|e| (ErrorCode::NotFound, e))?;
            Ok(json!({ "memory": corrected }))
        }
        "delete" => {
            let id = payload["memory_id"]
                .as_str()
                .ok_or((ErrorCode::InvalidSchema, "missing memory_id".into()))?;
            store
                .delete_memory(ctx.agent_id, id, ts)
                .map_err(|e| (ErrorCode::NotFound, e))?;
            Ok(json!({
                "deleted": true,
                "memory_id": id,
                "backup_disclosure": "Active memory record deleted. Existing immutable backup snapshots and tamper-evident audit hashes remain unchanged until rotated."
            }))
        }
        _ => {
            let include_deleted = payload["include_deleted"].as_bool().unwrap_or(false);
            let records = store
                .list_memory(ctx.agent_id, include_deleted)
                .map_err(|e| (ErrorCode::InternalError, e.to_string()))?;
            Ok(json!({ "records": records }))
        }
    }
}

pub fn export_data(
    ctx: &DispatchCtx<'_>,
    payload: &Value,
) -> Result<Value, (ErrorCode, String)> {
    let action = payload["action"].as_str().unwrap_or("export");
    match action {
        "backup" => {
            let store = ctx
                .store
                .lock()
                .map_err(|_| (ErrorCode::InternalError, "lock".into()))?;
            let path = create_backup(&store, ctx.data_dir, ctx.agent_id)
                .map_err(|e| (ErrorCode::InternalError, e))?;
            Ok(json!({ "backup_dir": path.to_string_lossy() }))
        }
        "restore" => {
            let dir_str = payload["backup_dir"]
                .as_str()
                .ok_or((ErrorCode::InvalidSchema, "missing backup_dir".into()))?;
            let mut store = ctx
                .store
                .lock()
                .map_err(|_| (ErrorCode::InternalError, "lock".into()))?;
            restore_backup(std::path::Path::new(dir_str), ctx.data_dir, ctx.agent_id)
                .map_err(|e| (ErrorCode::InternalError, e))?;
            let state_db = ctx
                .data_dir
                .join("instances")
                .join(ctx.agent_id)
                .join("state.sqlite");
            *store = InstanceStore::open(&state_db)
                .map_err(|e| (ErrorCode::InternalError, e.to_string()))?;
            Ok(json!({ "restored": true, "backup_dir": dir_str }))
        }
        _ => {
            let out_path = payload["export_path"]
                .as_str()
                .map(PathBuf::from)
                .unwrap_or_else(|| {
                    ctx.data_dir
                        .join("instances")
                        .join(ctx.agent_id)
                        .join("artefacts")
                        .join("export_bundle.json")
                });
            let store = ctx
                .store
                .lock()
                .map_err(|_| (ErrorCode::InternalError, "lock".into()))?;
            export_instance_bundle(&store, ctx.agent_id, &out_path)
                .map_err(|e| (ErrorCode::InternalError, e))
        }
    }
}

pub async fn reflect(ctx: &DispatchCtx<'_>) -> Result<Value, (ErrorCode, String)> {
    let (tasks, attempts) = {
        let store = ctx
            .store
            .lock()
            .map_err(|_| (ErrorCode::InternalError, "lock".into()))?;
        let tasks = store
            .list_tasks(ctx.agent_id)
            .map_err(|e| (ErrorCode::InternalError, e.to_string()))?;
        let attempts = store
            .list_recent_attempts(50)
            .map_err(|e| (ErrorCode::InternalError, e.to_string()))?;
        (tasks, attempts)
    };

    let worker_out = run_worker_step(
        ctx.worker_cfg,
        IpcMethod::Reflect,
        json!({ "tasks": tasks, "attempts": attempts }),
    )
    .await
    .map_err(|e| (ErrorCode::InternalError, e))?;

    let ts = now_ms();
    let mut stored = Vec::new();
    if let Some(lessons) = worker_out["lessons"].as_array() {
        let store = ctx
            .store
            .lock()
            .map_err(|_| (ErrorCode::InternalError, "lock".into()))?;
        for lesson in lessons {
            let summary = lesson["lesson"].as_str().unwrap_or("");
            if summary.is_empty() {
                continue;
            }
            let row = MemoryRecordRow {
                memory_id: format!("mem-{}", uuid::Uuid::new_v4()),
                agent_id: ctx.agent_id.to_string(),
                epistemic_label: "hypothesis".to_string(),
                content: summary.to_string(),
                source_ref: lesson["evidence_id"].as_str().map(str::to_string),
                corrected_from_id: None,
                deleted: false,
                created_at_ms: ts,
                updated_at_ms: ts,
            };
            let _ = store.insert_memory(&row);
            stored.push(row);
        }
    }

    Ok(json!({ "reflection": worker_out, "stored_hypotheses": stored }))
}
