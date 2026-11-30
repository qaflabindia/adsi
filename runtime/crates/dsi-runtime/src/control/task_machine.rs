use dsi_core::task::TaskState;

/// Enforce valid transactional transitions in the CAPSULE/AAWDS task state machine.
pub fn can_transition(from: &TaskState, to: &TaskState) -> bool {
    use TaskState::*;
    matches!(
        (from, to),
        (Proposed, Authorised | Cancelled | Failed | Expired)
            | (Authorised, Queued | Running | Cancelled | Failed | Expired)
            | (Queued, Running | Cancelled | Failed | Expired)
            | (
                Running,
                AwaitingApproval | Verifying | Uncertain | Completed | Cancelled | Failed | Expired
            )
            | (AwaitingApproval, Running | Cancelled | Failed | Expired)
            | (Verifying, Completed | Failed | Uncertain)
            | (Uncertain, Reconciling | Cancelled | Failed)
            | (Reconciling, Running | Completed | Failed | Cancelled)
    )
}

pub fn state_to_str(state: &TaskState) -> &'static str {
    match state {
        TaskState::Proposed => "proposed",
        TaskState::Authorised => "authorised",
        TaskState::Queued => "queued",
        TaskState::Running => "running",
        TaskState::AwaitingApproval => "awaiting_approval",
        TaskState::Verifying => "verifying",
        TaskState::Uncertain => "uncertain",
        TaskState::Reconciling => "reconciling",
        TaskState::Completed => "completed",
        TaskState::Cancelled => "cancelled",
        TaskState::Failed => "failed",
        TaskState::Expired => "expired",
    }
}

pub fn str_to_state(s: &str) -> Option<TaskState> {
    match s {
        "proposed" => Some(TaskState::Proposed),
        "authorised" => Some(TaskState::Authorised),
        "queued" => Some(TaskState::Queued),
        "running" => Some(TaskState::Running),
        "awaiting_approval" => Some(TaskState::AwaitingApproval),
        "verifying" => Some(TaskState::Verifying),
        "uncertain" => Some(TaskState::Uncertain),
        "reconciling" => Some(TaskState::Reconciling),
        "completed" => Some(TaskState::Completed),
        "cancelled" => Some(TaskState::Cancelled),
        "failed" => Some(TaskState::Failed),
        "expired" => Some(TaskState::Expired),
        _ => None,
    }
}
