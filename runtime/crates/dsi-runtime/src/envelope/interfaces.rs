use crate::envelope::persistence::{InstanceStore, StoreError};
use dsi_core::interface::ViewSpec;
use rusqlite::params;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StoredViewRow {
    pub view_id: String,
    pub agent_id: String,
    pub task_id: String,
    pub schema_version: u32,
    pub kind: String,
    pub title: String,
    pub spec: ViewSpec,
    pub active: bool,
    pub created_at_ms: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ViewDecisionRow {
    pub decision_id: String,
    pub view_id: String,
    pub task_id: String,
    pub action_id: String,
    pub operation: String,
    pub actor_role: String,
    pub values_json: String,
    pub decision_status: String,
    pub created_at_ms: i64,
}

pub fn save_view_spec(
    store: &InstanceStore,
    interfaces_dir: &Path,
    agent_id: &str,
    spec: &ViewSpec,
    now_ms: i64,
) -> Result<StoredViewRow, StoreError> {
    std::fs::create_dir_all(interfaces_dir)?;
    let spec_json = serde_json::to_string_pretty(spec)?;
    let safe_id: String = spec
        .view_id
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
        .collect();
    let file_path = interfaces_dir.join(format!("{safe_id}.v{}.json", spec.schema_version));
    std::fs::write(&file_path, &spec_json)?;

    let kind_str = serde_json::to_value(&spec.kind)?
        .as_str()
        .unwrap_or("focused_tool")
        .to_string();

    store.conn().execute(
        "INSERT OR REPLACE INTO ui_views (
            view_id, agent_id, task_id, schema_version, kind, title, spec_json, active, created_at_ms
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 1, ?8)",
        params![
            spec.view_id,
            agent_id,
            spec.task_id,
            spec.schema_version as i64,
            kind_str,
            spec.title,
            spec_json,
            now_ms
        ],
    )?;

    Ok(StoredViewRow {
        view_id: spec.view_id.clone(),
        agent_id: agent_id.to_string(),
        task_id: spec.task_id.clone(),
        schema_version: spec.schema_version,
        kind: kind_str,
        title: spec.title.clone(),
        spec: spec.clone(),
        active: true,
        created_at_ms: now_ms,
    })
}

pub fn get_view_spec(store: &InstanceStore, view_id: &str) -> Result<Option<StoredViewRow>, StoreError> {
    let mut stmt = store.conn().prepare(
        "SELECT view_id, agent_id, task_id, schema_version, kind, title, spec_json, active, created_at_ms
         FROM ui_views WHERE view_id = ?1",
    )?;
    let mut rows = stmt.query_map(params![view_id], map_view_row)?;
    Ok(rows.next().transpose()?)
}

pub fn list_active_views(store: &InstanceStore, agent_id: &str) -> Result<Vec<StoredViewRow>, StoreError> {
    let mut stmt = store.conn().prepare(
        "SELECT view_id, agent_id, task_id, schema_version, kind, title, spec_json, active, created_at_ms
         FROM ui_views WHERE agent_id = ?1 AND active = 1 ORDER BY created_at_ms DESC",
    )?;
    let rows = stmt
        .query_map(params![agent_id], map_view_row)?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

pub fn deactivate_view(store: &InstanceStore, view_id: &str) -> Result<(), StoreError> {
    store.conn().execute(
        "UPDATE ui_views SET active = 0 WHERE view_id = ?1",
        params![view_id],
    )?;
    Ok(())
}

pub fn record_view_decision(store: &InstanceStore, row: &ViewDecisionRow) -> Result<(), StoreError> {
    store.conn().execute(
        "INSERT INTO view_decisions (
            decision_id, view_id, task_id, action_id, operation, actor_role, values_json, decision_status, created_at_ms
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            row.decision_id,
            row.view_id,
            row.task_id,
            row.action_id,
            row.operation,
            row.actor_role,
            row.values_json,
            row.decision_status,
            row.created_at_ms
        ],
    )?;
    Ok(())
}

pub fn list_view_decisions(store: &InstanceStore, view_id: &str) -> Result<Vec<ViewDecisionRow>, StoreError> {
    let mut stmt = store.conn().prepare(
        "SELECT decision_id, view_id, task_id, action_id, operation, actor_role, values_json, decision_status, created_at_ms
         FROM view_decisions WHERE view_id = ?1 ORDER BY created_at_ms ASC",
    )?;
    let rows = stmt
        .query_map(params![view_id], |r| {
            Ok(ViewDecisionRow {
                decision_id: r.get(0)?,
                view_id: r.get(1)?,
                task_id: r.get(2)?,
                action_id: r.get(3)?,
                operation: r.get(4)?,
                actor_role: r.get(5)?,
                values_json: r.get(6)?,
                decision_status: r.get(7)?,
                created_at_ms: r.get(8)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

fn map_view_row(r: &rusqlite::Row<'_>) -> Result<StoredViewRow, rusqlite::Error> {
    let spec_json: String = r.get(6)?;
    let spec: ViewSpec = serde_json::from_str(&spec_json).map_err(|e| {
        rusqlite::Error::FromSqlConversionFailure(6, rusqlite::types::Type::Text, Box::new(e))
    })?;
    Ok(StoredViewRow {
        view_id: r.get(0)?,
        agent_id: r.get(1)?,
        task_id: r.get(2)?,
        schema_version: r.get::<_, i64>(3)? as u32,
        kind: r.get(4)?,
        title: r.get(5)?,
        spec,
        active: r.get::<_, i64>(7)? != 0,
        created_at_ms: r.get(8)?,
    })
}
