use crate::envelope::persistence::InstanceStore;
use crate::envelope::task_store::ApprovalRow;
use dsi_core::task::{Reversibility, TaskState};

const DEFAULT_APPROVAL_TTL_MS: i64 = 15 * 60 * 1000;

/// Create a pending HITL approval checkpoint and move the task into `awaiting_approval` (`TOL-04`, `AGT-03`).
pub fn request_hitl_approval(
    store: &InstanceStore,
    task_id: &str,
    tool_name: &str,
    target: &str,
    reversibility: &Reversibility,
    payload_preview: &str,
    now_ms: i64,
) -> Result<ApprovalRow, String> {
    let rev_str = match reversibility {
        Reversibility::Reversible => "reversible",
        Reversibility::Irreversible => "irreversible",
        Reversibility::Mixed => "mixed",
    };
    let row = ApprovalRow {
        approval_id: uuid::Uuid::new_v4().to_string(),
        task_id: task_id.to_string(),
        action_summary: format!("{tool_name}: {payload_preview}"),
        target: target.to_string(),
        reversibility: rev_str.to_string(),
        status: "pending".to_string(),
        expires_at_ms: Some(now_ms + DEFAULT_APPROVAL_TTL_MS),
        decided_at_ms: None,
    };
    store.create_approval(&row).map_err(|e| e.to_string())?;
    store.transition_task(task_id, TaskState::AwaitingApproval, None, now_ms)?;
    Ok(row)
}

pub fn resolve_hitl_approval(
    store: &InstanceStore,
    approval_id: &str,
    approved: bool,
    now_ms: i64,
) -> Result<ApprovalRow, String> {
    let decision = if approved { "approved" } else { "denied" };
    let row = store
        .decide_approval(approval_id, decision, now_ms)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| format!("approval not found: {approval_id}"))?;

    if let Some(exp) = row.expires_at_ms
        && exp <= now_ms
        && approved
    {
        return Err("approval expired before confirmation".into());
    }

    if approved {
        store.transition_task(&row.task_id, TaskState::Running, None, now_ms)?;
    } else {
        store.transition_task(
            &row.task_id,
            TaskState::Failed,
            Some("action denied by owner"),
            now_ms,
        )?;
    }
    Ok(row)
}
