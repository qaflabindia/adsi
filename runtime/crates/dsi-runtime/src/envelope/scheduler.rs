use crate::envelope::continuity_store::ScheduleRow;
use crate::envelope::persistence::InstanceStore;
use serde::{Deserialize, Serialize};
use serde_json::json;

const DEFAULT_MISSED_GRACE_MS: i64 = 60_000;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScheduleTickReport {
    pub fired: Vec<ScheduleRow>,
    pub missed: Vec<ScheduleRow>,
}

/// Evaluate enabled schedules at `now_ms`, distinguishing on-time reminders from offline missed events.
pub fn tick_schedules(
    store: &InstanceStore,
    agent_id: &str,
    now_ms: i64,
    grace_ms: Option<i64>,
) -> Result<ScheduleTickReport, String> {
    let tolerance = grace_ms.unwrap_or(DEFAULT_MISSED_GRACE_MS);
    let rows = store.list_schedules(agent_id).map_err(|e| e.to_string())?;
    let mut fired = Vec::new();
    let mut missed = Vec::new();

    for mut row in rows {
        if !row.enabled || row.next_run_ms > now_ms {
            continue;
        }
        let lag_ms = now_ms - row.next_run_ms;
        let recurring_ms = parse_interval_ms(&row.cron_or_once);

        if lag_ms > tolerance {
            row.missed_count += 1;
            row.status = "missed".to_string();
            let (next_ms, still_enabled) = match recurring_ms {
                Some(interval) => (now_ms + interval, true),
                None => (row.next_run_ms, false),
            };
            row.next_run_ms = next_ms;
            row.enabled = still_enabled;
            store
                .update_schedule_state(
                    &row.schedule_id,
                    next_ms,
                    row.last_run_ms,
                    row.missed_count,
                    &row.status,
                    still_enabled,
                )
                .map_err(|e| e.to_string())?;
            let _ = store.record_event(
                agent_id,
                None,
                "reminder_missed",
                &json!({ "schedule": row, "lag_ms": lag_ms }).to_string(),
                now_ms,
            );
            missed.push(row);
        } else {
            row.last_run_ms = Some(now_ms);
            row.status = if recurring_ms.is_some() {
                "active".to_string()
            } else {
                "fired".to_string()
            };
            let (next_ms, still_enabled) = match recurring_ms {
                Some(interval) => (now_ms + interval, true),
                None => (row.next_run_ms, false),
            };
            row.next_run_ms = next_ms;
            row.enabled = still_enabled;
            store
                .update_schedule_state(
                    &row.schedule_id,
                    next_ms,
                    row.last_run_ms,
                    row.missed_count,
                    &row.status,
                    still_enabled,
                )
                .map_err(|e| e.to_string())?;
            let _ = store.record_event(
                agent_id,
                None,
                "reminder_due",
                &json!({ "schedule": row, "lag_ms": lag_ms }).to_string(),
                now_ms,
            );
            fired.push(row);
        }
    }

    Ok(ScheduleTickReport { fired, missed })
}

fn parse_interval_ms(spec: &str) -> Option<i64> {
    spec.strip_prefix("every_ms:")
        .and_then(|s| s.trim().parse::<i64>().ok())
        .filter(|&v| v > 0)
}
