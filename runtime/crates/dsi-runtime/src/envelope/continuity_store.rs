use crate::envelope::persistence::{InstanceStore, StoreError};
use rusqlite::params;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryRecordRow {
    pub memory_id: String,
    pub agent_id: String,
    pub epistemic_label: String,
    pub content: String,
    pub source_ref: Option<String>,
    pub corrected_from_id: Option<String>,
    pub deleted: bool,
    pub created_at_ms: i64,
    pub updated_at_ms: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScheduleRow {
    pub schedule_id: String,
    pub agent_id: String,
    pub label: String,
    pub cron_or_once: String,
    pub next_run_ms: i64,
    pub last_run_ms: Option<i64>,
    pub missed_count: i64,
    pub status: String,
    pub enabled: bool,
    pub created_at_ms: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActionAttemptRow {
    pub attempt_id: String,
    pub task_id: String,
    pub tool_name: String,
    pub input_json: String,
    pub decision: String,
    pub status: String,
    pub output_summary: Option<String>,
    pub created_at_ms: i64,
}

impl InstanceStore {
    pub fn insert_memory(&self, row: &MemoryRecordRow) -> Result<(), StoreError> {
        self.conn.execute(
            "INSERT INTO memory_records (
                memory_id, agent_id, epistemic_label, content, source_ref, corrected_from_id,
                deleted, created_at_ms, updated_at_ms
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                row.memory_id,
                row.agent_id,
                row.epistemic_label,
                row.content,
                row.source_ref,
                row.corrected_from_id,
                if row.deleted { 1 } else { 0 },
                row.created_at_ms,
                row.updated_at_ms
            ],
        )?;
        Ok(())
    }

    pub fn list_memory(&self, agent_id: &str, include_deleted: bool) -> Result<Vec<MemoryRecordRow>, StoreError> {
        let sql = if include_deleted {
            "SELECT memory_id, agent_id, epistemic_label, content, source_ref, corrected_from_id, deleted, created_at_ms, updated_at_ms
             FROM memory_records WHERE agent_id = ?1 ORDER BY updated_at_ms DESC"
        } else {
            "SELECT memory_id, agent_id, epistemic_label, content, source_ref, corrected_from_id, deleted, created_at_ms, updated_at_ms
             FROM memory_records WHERE agent_id = ?1 AND deleted = 0 ORDER BY updated_at_ms DESC"
        };
        let mut stmt = self.conn.prepare(sql)?;
        let rows = stmt
            .query_map(params![agent_id], |r| {
                Ok(MemoryRecordRow {
                    memory_id: r.get(0)?,
                    agent_id: r.get(1)?,
                    epistemic_label: r.get(2)?,
                    content: r.get(3)?,
                    source_ref: r.get(4)?,
                    corrected_from_id: r.get(5)?,
                    deleted: r.get::<_, i64>(6)? != 0,
                    created_at_ms: r.get(7)?,
                    updated_at_ms: r.get(8)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    pub fn correct_memory(
        &self,
        agent_id: &str,
        target_memory_id: &str,
        new_content: &str,
        new_label: &str,
        now_ms: i64,
    ) -> Result<MemoryRecordRow, String> {
        let exists: Option<String> = self
            .conn
            .query_row(
                "SELECT memory_id FROM memory_records WHERE memory_id = ?1 AND agent_id = ?2",
                params![target_memory_id, agent_id],
                |r| r.get(0),
            )
            .ok();
        if exists.is_none() {
            return Err(format!("memory record not found: {target_memory_id}"));
        }
        // Supersede old record logically via deleted=1 while keeping full correction lineage
        self.conn
            .execute(
                "UPDATE memory_records SET deleted = 1, updated_at_ms = ?1 WHERE memory_id = ?2",
                params![now_ms, target_memory_id],
            )
            .map_err(|e| e.to_string())?;
        let new_row = MemoryRecordRow {
            memory_id: format!("mem-{}", uuid::Uuid::new_v4()),
            agent_id: agent_id.to_string(),
            epistemic_label: new_label.to_string(),
            content: new_content.to_string(),
            source_ref: Some(format!("correction_of:{target_memory_id}")),
            corrected_from_id: Some(target_memory_id.to_string()),
            deleted: false,
            created_at_ms: now_ms,
            updated_at_ms: now_ms,
        };
        self.insert_memory(&new_row).map_err(|e| e.to_string())?;
        Ok(new_row)
    }

    pub fn delete_memory(&self, agent_id: &str, memory_id: &str, now_ms: i64) -> Result<(), String> {
        let updated = self
            .conn
            .execute(
                "DELETE FROM memory_records WHERE memory_id = ?1 AND agent_id = ?2",
                params![memory_id, agent_id],
            )
            .map_err(|e| e.to_string())?;
        if updated == 0 {
            return Err(format!("memory record not found: {memory_id}"));
        }
        let _ = self.append_audit(
            now_ms,
            agent_id,
            None,
            "owner",
            "memory_deleted",
            &serde_json::json!({ "memory_id": memory_id }).to_string(),
        );
        Ok(())
    }

    pub fn insert_schedule(&self, row: &ScheduleRow) -> Result<(), StoreError> {
        self.conn.execute(
            "INSERT INTO schedules (
                schedule_id, agent_id, label, cron_or_once, next_run_ms, last_run_ms,
                missed_count, status, enabled, created_at_ms
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                row.schedule_id,
                row.agent_id,
                row.label,
                row.cron_or_once,
                row.next_run_ms,
                row.last_run_ms,
                row.missed_count,
                row.status,
                if row.enabled { 1 } else { 0 },
                row.created_at_ms
            ],
        )?;
        Ok(())
    }

    pub fn list_schedules(&self, agent_id: &str) -> Result<Vec<ScheduleRow>, StoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT schedule_id, agent_id, label, cron_or_once, next_run_ms, last_run_ms,
                    missed_count, status, enabled, created_at_ms
             FROM schedules WHERE agent_id = ?1 ORDER BY next_run_ms ASC",
        )?;
        let rows = stmt
            .query_map(params![agent_id], |r| {
                Ok(ScheduleRow {
                    schedule_id: r.get(0)?,
                    agent_id: r.get(1)?,
                    label: r.get(2)?,
                    cron_or_once: r.get(3)?,
                    next_run_ms: r.get(4)?,
                    last_run_ms: r.get(5)?,
                    missed_count: r.get(6)?,
                    status: r.get(7)?,
                    enabled: r.get::<_, i64>(8)? != 0,
                    created_at_ms: r.get(9)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    pub fn update_schedule_state(
        &self,
        schedule_id: &str,
        next_run_ms: i64,
        last_run_ms: Option<i64>,
        missed_count: i64,
        status: &str,
        enabled: bool,
    ) -> Result<(), StoreError> {
        self.conn.execute(
            "UPDATE schedules SET next_run_ms = ?1, last_run_ms = ?2, missed_count = ?3, status = ?4, enabled = ?5
             WHERE schedule_id = ?6",
            params![
                next_run_ms,
                last_run_ms,
                missed_count,
                status,
                if enabled { 1 } else { 0 },
                schedule_id
            ],
        )?;
        Ok(())
    }

    pub fn list_recent_attempts(&self, limit: usize) -> Result<Vec<ActionAttemptRow>, StoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT attempt_id, task_id, tool_name, input_json, decision, status, output_summary, created_at_ms
             FROM action_attempts ORDER BY created_at_ms DESC LIMIT ?1",
        )?;
        let rows = stmt
            .query_map(params![limit as i64], |r| {
                Ok(ActionAttemptRow {
                    attempt_id: r.get(0)?,
                    task_id: r.get(1)?,
                    tool_name: r.get(2)?,
                    input_json: r.get(3)?,
                    decision: r.get(4)?,
                    status: r.get(5)?,
                    output_summary: r.get(6)?,
                    created_at_ms: r.get(7)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }
}
