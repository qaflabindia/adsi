use crate::control::task_machine::{can_transition, state_to_str, str_to_state};
use crate::envelope::persistence::{InstanceStore, StoreError};
use dsi_core::task::{Reversibility, TaskBudget, TaskOrigin, TaskRecord, TaskState};
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskStepRow {
    pub step_id: String,
    pub task_id: String,
    pub step_index: i64,
    pub description: String,
    pub status: String,
    pub updated_at_ms: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GrantRow {
    pub grant_id: String,
    pub agent_id: String,
    pub task_id: Option<String>,
    pub capability: String,
    pub scope: String,
    pub reversibility: String,
    pub expires_at_ms: Option<i64>,
    pub revoked: bool,
    pub created_at_ms: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApprovalRow {
    pub approval_id: String,
    pub task_id: String,
    pub action_summary: String,
    pub target: String,
    pub reversibility: String,
    pub status: String,
    pub expires_at_ms: Option<i64>,
    pub decided_at_ms: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtifactRow {
    pub artifact_id: String,
    pub task_id: Option<String>,
    pub path: String,
    pub sha256: String,
    pub media_type: String,
    pub provenance_json: Option<String>,
    pub created_at_ms: i64,
}

impl InstanceStore {
    pub fn conn(&self) -> &Connection {
        &self.conn
    }

    pub fn insert_task(&self, task: &TaskRecord) -> Result<(), StoreError> {
        let origin_s = serde_json::to_value(&task.origin)?;
        let rev_s = serde_json::to_value(&task.reversibility)?;
        self.conn.execute(
            "INSERT INTO tasks (
                task_id, agent_id, conversation_id, objective, origin, owner,
                state, budget_json, scope_grants_json, reversibility, outcome_summary,
                created_at_ms, updated_at_ms
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
            params![
                task.task_id,
                task.agent_id,
                task.conversation_id,
                task.objective,
                origin_s.as_str().unwrap_or("user_explicit"),
                task.owner,
                state_to_str(&task.state),
                serde_json::to_string(&task.budget)?,
                serde_json::to_string(&task.scope_grants)?,
                rev_s.as_str().unwrap_or("reversible"),
                task.outcome_summary,
                task.created_at_ms as i64,
                task.updated_at_ms as i64,
            ],
        )?;
        Ok(())
    }

    pub fn get_task(&self, task_id: &str) -> Result<Option<TaskRecord>, StoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT task_id, agent_id, conversation_id, objective, origin, owner,
                    state, budget_json, scope_grants_json, reversibility, outcome_summary,
                    created_at_ms, updated_at_ms
             FROM tasks WHERE task_id = ?1",
        )?;
        let mut rows = stmt.query_map(params![task_id], map_task_row)?;
        Ok(rows.next().transpose()?)
    }

    pub fn list_tasks(&self, agent_id: &str) -> Result<Vec<TaskRecord>, StoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT task_id, agent_id, conversation_id, objective, origin, owner,
                    state, budget_json, scope_grants_json, reversibility, outcome_summary,
                    created_at_ms, updated_at_ms
             FROM tasks WHERE agent_id = ?1 ORDER BY updated_at_ms DESC LIMIT 100",
        )?;
        let rows = stmt
            .query_map(params![agent_id], map_task_row)?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    pub fn transition_task(
        &self,
        task_id: &str,
        next: TaskState,
        outcome_summary: Option<&str>,
        now_ms: i64,
    ) -> Result<TaskRecord, String> {
        let current = self
            .get_task(task_id)
            .map_err(|e| e.to_string())?
            .ok_or_else(|| format!("task not found: {task_id}"))?;
        if !can_transition(&current.state, &next) {
            return Err(format!(
                "illegal task transition {:?} -> {:?}",
                current.state, next
            ));
        }
        let summary = outcome_summary.map(str::to_string).or(current.outcome_summary);
        self.conn
            .execute(
                "UPDATE tasks SET state = ?1, outcome_summary = ?2, updated_at_ms = ?3 WHERE task_id = ?4",
                params![state_to_str(&next), summary, now_ms, task_id],
            )
            .map_err(|e| e.to_string())?;
        self.get_task(task_id)
            .map_err(|e| e.to_string())?
            .ok_or_else(|| "task missing after update".to_string())
    }

    pub fn add_task_steps(&self, task_id: &str, steps: &[String], now_ms: i64) -> Result<(), StoreError> {
        for (idx, desc) in steps.iter().enumerate() {
            let step_id = format!("{task_id}-step-{}", idx + 1);
            self.conn.execute(
                "INSERT OR REPLACE INTO task_steps (step_id, task_id, step_index, description, status, updated_at_ms)
                 VALUES (?1, ?2, ?3, ?4, 'pending', ?5)",
                params![step_id, task_id, idx as i64, desc, now_ms],
            )?;
        }
        Ok(())
    }

    pub fn update_step_status(&self, task_id: &str, step_index: i64, status: &str, now_ms: i64) -> Result<(), StoreError> {
        self.conn.execute(
            "UPDATE task_steps SET status = ?1, updated_at_ms = ?2 WHERE task_id = ?3 AND step_index = ?4",
            params![status, now_ms, task_id, step_index],
        )?;
        Ok(())
    }

    pub fn list_task_steps(&self, task_id: &str) -> Result<Vec<TaskStepRow>, StoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT step_id, task_id, step_index, description, status, updated_at_ms
             FROM task_steps WHERE task_id = ?1 ORDER BY step_index ASC",
        )?;
        let rows = stmt
            .query_map(params![task_id], |r| {
                Ok(TaskStepRow {
                    step_id: r.get(0)?,
                    task_id: r.get(1)?,
                    step_index: r.get(2)?,
                    description: r.get(3)?,
                    status: r.get(4)?,
                    updated_at_ms: r.get(5)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    pub fn add_grant(&self, grant: &GrantRow) -> Result<(), StoreError> {
        self.conn.execute(
            "INSERT INTO permission_grants (
                grant_id, agent_id, task_id, capability, scope, reversibility, expires_at_ms, revoked, created_at_ms
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                grant.grant_id,
                grant.agent_id,
                grant.task_id,
                grant.capability,
                grant.scope,
                grant.reversibility,
                grant.expires_at_ms,
                if grant.revoked { 1 } else { 0 },
                grant.created_at_ms
            ],
        )?;
        Ok(())
    }

    pub fn list_active_grants(&self, agent_id: &str, task_id: &str, capability: &str) -> Result<Vec<GrantRow>, StoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT grant_id, agent_id, task_id, capability, scope, reversibility, expires_at_ms, revoked, created_at_ms
             FROM permission_grants
             WHERE agent_id = ?1 AND capability = ?2 AND revoked = 0 AND (task_id IS NULL OR task_id = ?3)",
        )?;
        let rows = stmt
            .query_map(params![agent_id, capability, task_id], |r| {
                Ok(GrantRow {
                    grant_id: r.get(0)?,
                    agent_id: r.get(1)?,
                    task_id: r.get(2)?,
                    capability: r.get(3)?,
                    scope: r.get(4)?,
                    reversibility: r.get(5)?,
                    expires_at_ms: r.get(6)?,
                    revoked: r.get::<_, i64>(7)? != 0,
                    created_at_ms: r.get(8)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    pub fn revoke_grant(&self, grant_id: &str) -> Result<(), StoreError> {
        self.conn.execute(
            "UPDATE permission_grants SET revoked = 1 WHERE grant_id = ?1",
            params![grant_id],
        )?;
        Ok(())
    }

    pub fn list_grants(&self, agent_id: &str) -> Result<Vec<GrantRow>, StoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT grant_id, agent_id, task_id, capability, scope, reversibility, expires_at_ms, revoked, created_at_ms
             FROM permission_grants
             WHERE agent_id = ?1
             ORDER BY revoked ASC, created_at_ms DESC LIMIT 100",
        )?;
        let rows = stmt
            .query_map(params![agent_id], |r| {
                Ok(GrantRow {
                    grant_id: r.get(0)?,
                    agent_id: r.get(1)?,
                    task_id: r.get(2)?,
                    capability: r.get(3)?,
                    scope: r.get(4)?,
                    reversibility: r.get(5)?,
                    expires_at_ms: r.get(6)?,
                    revoked: r.get::<_, i64>(7)? != 0,
                    created_at_ms: r.get(8)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    pub fn record_action_attempt(
        &self,
        attempt_id: &str,
        task_id: &str,
        tool_name: &str,
        input_json: &str,
        decision: &str,
        status: &str,
        output_summary: Option<&str>,
        now_ms: i64,
    ) -> Result<(), StoreError> {
        self.conn.execute(
            "INSERT INTO action_attempts (
                attempt_id, task_id, tool_name, input_json, decision, status, output_summary, created_at_ms
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                attempt_id,
                task_id,
                tool_name,
                input_json,
                decision,
                status,
                output_summary,
                now_ms
            ],
        )?;
        Ok(())
    }

    pub fn count_task_attempts(&self, task_id: &str) -> Result<u32, StoreError> {
        let c: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM action_attempts WHERE task_id = ?1",
            params![task_id],
            |r| r.get(0),
        )?;
        Ok(c.max(0) as u32)
    }

    pub fn create_approval(&self, row: &ApprovalRow) -> Result<(), StoreError> {
        self.conn.execute(
            "INSERT INTO approvals (
                approval_id, task_id, action_summary, target, reversibility, status, expires_at_ms, decided_at_ms
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                row.approval_id,
                row.task_id,
                row.action_summary,
                row.target,
                row.reversibility,
                row.status,
                row.expires_at_ms,
                row.decided_at_ms
            ],
        )?;
        Ok(())
    }

    pub fn decide_approval(&self, approval_id: &str, status: &str, now_ms: i64) -> Result<Option<ApprovalRow>, StoreError> {
        self.conn.execute(
            "UPDATE approvals SET status = ?1, decided_at_ms = ?2 WHERE approval_id = ?3 AND status = 'pending'",
            params![status, now_ms, approval_id],
        )?;
        let mut stmt = self.conn.prepare(
            "SELECT approval_id, task_id, action_summary, target, reversibility, status, expires_at_ms, decided_at_ms
             FROM approvals WHERE approval_id = ?1",
        )?;
        let mut rows = stmt.query_map(params![approval_id], map_approval_row)?;
        Ok(rows.next().transpose()?)
    }

    pub fn list_pending_approvals(&self) -> Result<Vec<ApprovalRow>, StoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT approval_id, task_id, action_summary, target, reversibility, status, expires_at_ms, decided_at_ms
             FROM approvals WHERE status = 'pending'",
        )?;
        let rows = stmt
            .query_map([], map_approval_row)?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    pub fn insert_artifact(&self, row: &ArtifactRow) -> Result<(), StoreError> {
        self.conn.execute(
            "INSERT INTO artifacts (artifact_id, task_id, path, sha256, media_type, provenance_json, created_at_ms)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                row.artifact_id,
                row.task_id,
                row.path,
                row.sha256,
                row.media_type,
                row.provenance_json,
                row.created_at_ms
            ],
        )?;
        Ok(())
    }

    pub fn list_artifacts(&self, task_id: Option<&str>) -> Result<Vec<ArtifactRow>, StoreError> {
        let sql = if task_id.is_some() {
            "SELECT artifact_id, task_id, path, sha256, media_type, provenance_json, created_at_ms
             FROM artifacts WHERE task_id = ?1 ORDER BY created_at_ms DESC"
        } else {
            "SELECT artifact_id, task_id, path, sha256, media_type, provenance_json, created_at_ms
             FROM artifacts ORDER BY created_at_ms DESC LIMIT 50"
        };
        let mut stmt = self.conn.prepare(sql)?;
        let mapper = |r: &rusqlite::Row<'_>| {
            Ok(ArtifactRow {
                artifact_id: r.get(0)?,
                task_id: r.get(1)?,
                path: r.get(2)?,
                sha256: r.get(3)?,
                media_type: r.get(4)?,
                provenance_json: r.get(5)?,
                created_at_ms: r.get(6)?,
            })
        };
        let rows = if let Some(tid) = task_id {
            stmt.query_map(params![tid], mapper)?
                .collect::<Result<Vec<_>, _>>()?
        } else {
            stmt.query_map([], mapper)?
                .collect::<Result<Vec<_>, _>>()?
        };
        Ok(rows)
    }

    pub fn search_messages_fts(&self, query: &str, limit: usize) -> Result<Vec<(String, String, String)>, StoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT m.message_id, m.role, m.content
             FROM messages_fts f
             JOIN messages m ON m.message_id = f.message_id
             WHERE messages_fts MATCH ?1
             LIMIT ?2",
        )?;
        let rows = stmt
            .query_map(params![query, limit as i64], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?))
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }
}

fn map_approval_row(r: &rusqlite::Row<'_>) -> Result<ApprovalRow, rusqlite::Error> {
    Ok(ApprovalRow {
        approval_id: r.get(0)?,
        task_id: r.get(1)?,
        action_summary: r.get(2)?,
        target: r.get(3)?,
        reversibility: r.get(4)?,
        status: r.get(5)?,
        expires_at_ms: r.get(6)?,
        decided_at_ms: r.get(7)?,
    })
}

fn map_task_row(r: &rusqlite::Row<'_>) -> Result<TaskRecord, rusqlite::Error> {
    let origin_s: String = r.get(4)?;
    let state_s: String = r.get(6)?;
    let budget_s: String = r.get(7)?;
    let grants_s: String = r.get(8)?;
    let rev_s: String = r.get(9)?;
    let origin: TaskOrigin = serde_json::from_value(serde_json::Value::String(origin_s))
        .unwrap_or(TaskOrigin::UserExplicit);
    let state = str_to_state(&state_s).unwrap_or(TaskState::Failed);
    let budget: TaskBudget = serde_json::from_str(&budget_s).unwrap_or(TaskBudget {
        max_tokens: 50_000,
        max_cost_usd: 1.0,
        max_steps: 12,
        max_duration_ms: 120_000,
    });
    let scope_grants: Vec<String> = serde_json::from_str(&grants_s).unwrap_or_default();
    let reversibility: Reversibility =
        serde_json::from_value(serde_json::Value::String(rev_s)).unwrap_or(Reversibility::Reversible);

    Ok(TaskRecord {
        schema_version: 1,
        task_id: r.get(0)?,
        agent_id: r.get(1)?,
        conversation_id: r.get(2)?,
        objective: r.get(3)?,
        origin,
        owner: r.get(5)?,
        state,
        budget,
        scope_grants,
        reversibility,
        outcome_summary: r.get(10)?,
        created_at_ms: r.get::<_, i64>(11)? as u64,
        updated_at_ms: r.get::<_, i64>(12)? as u64,
    })
}

pub fn ensure_canonical_within(root: &Path, candidate: &Path) -> Result<std::path::PathBuf, String> {
    let canon_root = root
        .canonicalize()
        .map_err(|e| format!("workspace root invalid: {e}"))?;
    let canon_target = candidate
        .canonicalize()
        .map_err(|e| format!("target path invalid: {e}"))?;
    if !canon_target.starts_with(&canon_root) {
        return Err("path escape outside authorized workspace denied".to_string());
    }
    Ok(canon_target)
}
