use crate::envelope::now_ms;
use crate::envelope::persistence::InstanceStore;
use dsi_core::task::TaskState;
use serde_json::json;

/// Scan for tasks left `running` or action attempts left `in_flight` after a crash,
/// moving them into `uncertain -> reconciling` rather than blindly retrying side effects.
pub fn recover_interrupted_tasks(store: &InstanceStore, agent_id: &str) -> Result<Vec<String>, String> {
    let ts = now_ms();
    let tasks = store.list_tasks(agent_id).map_err(|e| e.to_string())?;
    let mut reconciled = Vec::new();

    for task in tasks {
        if task.state == TaskState::Running {
            store.transition_task(
                &task.task_id,
                TaskState::Uncertain,
                Some("interrupted by daemon restart; external effects uncertain"),
                ts,
            )?;
            store.transition_task(
                &task.task_id,
                TaskState::Reconciling,
                Some("awaiting reconciliation after crash recovery"),
                ts,
            )?;
            let _ = store
                .conn()
                .execute(
                    "UPDATE action_attempts SET status = 'uncertain' WHERE task_id = ?1 AND status = 'in_flight'",
                    rusqlite::params![task.task_id],
                );
            let _ = store.append_audit(
                ts,
                agent_id,
                Some(&task.task_id),
                "crash_recovery",
                "task_marked_uncertain",
                &json!({ "from": "running", "to": "reconciling" }).to_string(),
            );
            reconciled.push(task.task_id);
        }
    }

    Ok(reconciled)
}
