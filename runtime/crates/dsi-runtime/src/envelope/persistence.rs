use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::path::Path;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum StoreError {
    #[error("sqlite error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("audit chain integrity error at seq {0}")]
    AuditIntegrity(i64),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConversationRow {
    pub conversation_id: String,
    pub agent_id: String,
    pub title: String,
    pub created_at_ms: i64,
    pub updated_at_ms: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MessageRow {
    pub message_id: String,
    pub conversation_id: String,
    pub role: String,
    pub content: String,
    pub provenance_json: Option<String>,
    pub created_at_ms: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventRow {
    pub event_id: i64,
    pub agent_id: String,
    pub task_id: Option<String>,
    pub event_type: String,
    pub payload_json: String,
    pub created_at_ms: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditEntryRow {
    pub seq: i64,
    pub timestamp_ms: i64,
    pub agent_id: String,
    pub task_id: Option<String>,
    pub actor: String,
    pub event_type: String,
    pub summary_json: String,
    pub prev_hash: String,
    pub entry_hash: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrainConfig {
    pub provider: String,
    pub model: String,
    pub endpoint: String,
    pub keychain_account: String,
    pub verified_at_ms: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsageEntry {
    pub usage_id: String,
    pub task_id: Option<String>,
    pub provider: String,
    pub model: String,
    pub prompt_tokens: i64,
    pub completion_tokens: i64,
    pub estimated_cost_usd: f64,
    pub is_estimated: bool,
    pub created_at_ms: i64,
}

pub struct InstanceStore {
    pub(crate) conn: Connection,
}

impl InstanceStore {
    pub fn open(state_db_path: &Path) -> Result<Self, StoreError> {
        if let Some(parent) = state_db_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let conn = Connection::open(state_db_path)?;
        conn.execute_batch("PRAGMA journal_mode = WAL; PRAGMA foreign_keys = ON;")?;
        let store = Self { conn };
        store.migrate()?;
        Ok(store)
    }

    fn migrate(&self) -> Result<(), StoreError> {
        self.conn.execute_batch(
            "
            CREATE TABLE IF NOT EXISTS conversations (
                conversation_id TEXT PRIMARY KEY,
                agent_id TEXT NOT NULL,
                title TEXT NOT NULL,
                created_at_ms INTEGER NOT NULL,
                updated_at_ms INTEGER NOT NULL
            );
            CREATE TABLE IF NOT EXISTS messages (
                message_id TEXT PRIMARY KEY,
                conversation_id TEXT NOT NULL REFERENCES conversations(conversation_id) ON DELETE CASCADE,
                role TEXT NOT NULL,
                content TEXT NOT NULL,
                provenance_json TEXT,
                created_at_ms INTEGER NOT NULL
            );
            CREATE VIRTUAL TABLE IF NOT EXISTS messages_fts USING fts5(
                message_id UNINDEXED,
                conversation_id UNINDEXED,
                content
            );
            CREATE TABLE IF NOT EXISTS tasks (
                task_id TEXT PRIMARY KEY,
                agent_id TEXT NOT NULL,
                conversation_id TEXT,
                objective TEXT NOT NULL,
                origin TEXT NOT NULL,
                owner TEXT NOT NULL,
                state TEXT NOT NULL,
                budget_json TEXT NOT NULL,
                scope_grants_json TEXT NOT NULL,
                reversibility TEXT NOT NULL,
                outcome_summary TEXT,
                created_at_ms INTEGER NOT NULL,
                updated_at_ms INTEGER NOT NULL
            );
            CREATE TABLE IF NOT EXISTS task_steps (
                step_id TEXT PRIMARY KEY,
                task_id TEXT NOT NULL REFERENCES tasks(task_id) ON DELETE CASCADE,
                step_index INTEGER NOT NULL,
                description TEXT NOT NULL,
                status TEXT NOT NULL,
                updated_at_ms INTEGER NOT NULL
            );
            CREATE TABLE IF NOT EXISTS permission_grants (
                grant_id TEXT PRIMARY KEY,
                agent_id TEXT NOT NULL,
                task_id TEXT,
                capability TEXT NOT NULL,
                scope TEXT NOT NULL,
                reversibility TEXT NOT NULL,
                expires_at_ms INTEGER,
                revoked INTEGER NOT NULL DEFAULT 0,
                created_at_ms INTEGER NOT NULL
            );
            CREATE TABLE IF NOT EXISTS action_attempts (
                attempt_id TEXT PRIMARY KEY,
                task_id TEXT NOT NULL,
                tool_name TEXT NOT NULL,
                input_json TEXT NOT NULL,
                decision TEXT NOT NULL,
                status TEXT NOT NULL,
                output_summary TEXT,
                created_at_ms INTEGER NOT NULL
            );
            CREATE TABLE IF NOT EXISTS approvals (
                approval_id TEXT PRIMARY KEY,
                task_id TEXT NOT NULL,
                action_summary TEXT NOT NULL,
                target TEXT NOT NULL,
                reversibility TEXT NOT NULL,
                status TEXT NOT NULL,
                expires_at_ms INTEGER,
                decided_at_ms INTEGER
            );
            CREATE TABLE IF NOT EXISTS events (
                event_id INTEGER PRIMARY KEY AUTOINCREMENT,
                agent_id TEXT NOT NULL,
                task_id TEXT,
                event_type TEXT NOT NULL,
                payload_json TEXT NOT NULL,
                created_at_ms INTEGER NOT NULL
            );
            CREATE TABLE IF NOT EXISTS artifacts (
                artifact_id TEXT PRIMARY KEY,
                task_id TEXT,
                path TEXT NOT NULL,
                sha256 TEXT NOT NULL,
                media_type TEXT NOT NULL,
                provenance_json TEXT,
                created_at_ms INTEGER NOT NULL
            );
            CREATE TABLE IF NOT EXISTS schedules (
                schedule_id TEXT PRIMARY KEY,
                agent_id TEXT NOT NULL,
                label TEXT NOT NULL,
                cron_or_once TEXT NOT NULL,
                next_run_ms INTEGER NOT NULL,
                last_run_ms INTEGER,
                missed_count INTEGER NOT NULL DEFAULT 0,
                status TEXT NOT NULL DEFAULT 'active',
                enabled INTEGER NOT NULL DEFAULT 1,
                created_at_ms INTEGER NOT NULL
            );
            CREATE TABLE IF NOT EXISTS memory_records (
                memory_id TEXT PRIMARY KEY,
                agent_id TEXT NOT NULL,
                epistemic_label TEXT NOT NULL,
                content TEXT NOT NULL,
                source_ref TEXT,
                corrected_from_id TEXT,
                deleted INTEGER NOT NULL DEFAULT 0,
                created_at_ms INTEGER NOT NULL,
                updated_at_ms INTEGER NOT NULL
            );
            CREATE TABLE IF NOT EXISTS ui_views (
                view_id TEXT PRIMARY KEY,
                agent_id TEXT NOT NULL,
                task_id TEXT NOT NULL,
                schema_version INTEGER NOT NULL,
                kind TEXT NOT NULL,
                title TEXT NOT NULL,
                spec_json TEXT NOT NULL,
                active INTEGER NOT NULL DEFAULT 1,
                created_at_ms INTEGER NOT NULL
            );
            CREATE TABLE IF NOT EXISTS view_decisions (
                decision_id TEXT PRIMARY KEY,
                view_id TEXT NOT NULL,
                task_id TEXT NOT NULL,
                action_id TEXT NOT NULL,
                operation TEXT NOT NULL,
                actor_role TEXT NOT NULL,
                values_json TEXT NOT NULL,
                decision_status TEXT NOT NULL,
                created_at_ms INTEGER NOT NULL
            );
            CREATE TABLE IF NOT EXISTS evaluation_reports (
                evaluation_id TEXT PRIMARY KEY,
                package_id TEXT NOT NULL,
                candidate_version TEXT NOT NULL,
                passed INTEGER NOT NULL,
                report_json TEXT NOT NULL,
                recorded_at_ms INTEGER NOT NULL
            );
            CREATE TABLE IF NOT EXISTS skill_versions (
                package_id TEXT NOT NULL,
                version TEXT NOT NULL,
                content_hash TEXT,
                kind TEXT NOT NULL,
                lifecycle_state TEXT NOT NULL,
                manifest_json TEXT NOT NULL,
                updated_at_ms INTEGER NOT NULL,
                PRIMARY KEY (package_id, version)
            );
            CREATE TABLE IF NOT EXISTS usage_records (
                usage_id TEXT PRIMARY KEY,
                task_id TEXT,
                provider TEXT NOT NULL,
                model TEXT NOT NULL,
                prompt_tokens INTEGER NOT NULL,
                completion_tokens INTEGER NOT NULL,
                estimated_cost_usd REAL NOT NULL,
                is_estimated INTEGER NOT NULL,
                created_at_ms INTEGER NOT NULL
            );
            CREATE TABLE IF NOT EXISTS brain_config (
                id INTEGER PRIMARY KEY CHECK (id = 1),
                provider TEXT NOT NULL,
                model TEXT NOT NULL,
                endpoint TEXT NOT NULL,
                keychain_account TEXT NOT NULL,
                verified_at_ms INTEGER
            );
            CREATE TABLE IF NOT EXISTS audit_log (
                seq INTEGER PRIMARY KEY AUTOINCREMENT,
                timestamp_ms INTEGER NOT NULL,
                agent_id TEXT NOT NULL,
                task_id TEXT,
                actor TEXT NOT NULL,
                event_type TEXT NOT NULL,
                summary_json TEXT NOT NULL,
                prev_hash TEXT NOT NULL,
                entry_hash TEXT NOT NULL
            );
            ",
        )?;
        for col_sql in [
            "ALTER TABLE permission_grants ADD COLUMN task_id TEXT",
            "ALTER TABLE schedules ADD COLUMN last_run_ms INTEGER",
            "ALTER TABLE schedules ADD COLUMN missed_count INTEGER NOT NULL DEFAULT 0",
            "ALTER TABLE schedules ADD COLUMN status TEXT NOT NULL DEFAULT 'active'",
        ] {
            let _ = self.conn.execute(col_sql, []);
        }
        Ok(())
    }

    pub fn ensure_conversation(
        &self,
        conversation_id: &str,
        agent_id: &str,
        title: &str,
        now_ms: i64,
    ) -> Result<(), StoreError> {
        self.conn.execute(
            "INSERT OR IGNORE INTO conversations (conversation_id, agent_id, title, created_at_ms, updated_at_ms)
             VALUES (?1, ?2, ?3, ?4, ?4)",
            params![conversation_id, agent_id, title, now_ms],
        )?;
        Ok(())
    }

    pub fn append_message(&self, msg: &MessageRow) -> Result<(), StoreError> {
        self.conn.execute(
            "INSERT INTO messages (message_id, conversation_id, role, content, provenance_json, created_at_ms)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                msg.message_id,
                msg.conversation_id,
                msg.role,
                msg.content,
                msg.provenance_json,
                msg.created_at_ms
            ],
        )?;
        self.conn.execute(
            "INSERT INTO messages_fts (message_id, conversation_id, content) VALUES (?1, ?2, ?3)",
            params![msg.message_id, msg.conversation_id, msg.content],
        )?;
        self.conn.execute(
            "UPDATE conversations SET updated_at_ms = ?1 WHERE conversation_id = ?2",
            params![msg.created_at_ms, msg.conversation_id],
        )?;
        Ok(())
    }

    pub fn list_conversations(&self, agent_id: &str) -> Result<Vec<ConversationRow>, StoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT conversation_id, agent_id, title, created_at_ms, updated_at_ms
             FROM conversations WHERE agent_id = ?1 ORDER BY updated_at_ms DESC",
        )?;
        let rows = stmt
            .query_map(params![agent_id], |r| {
                Ok(ConversationRow {
                    conversation_id: r.get(0)?,
                    agent_id: r.get(1)?,
                    title: r.get(2)?,
                    created_at_ms: r.get(3)?,
                    updated_at_ms: r.get(4)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    pub fn list_messages(&self, conversation_id: &str) -> Result<Vec<MessageRow>, StoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT message_id, conversation_id, role, content, provenance_json, created_at_ms
             FROM messages WHERE conversation_id = ?1 ORDER BY created_at_ms ASC",
        )?;
        let rows = stmt
            .query_map(params![conversation_id], |r| {
                Ok(MessageRow {
                    message_id: r.get(0)?,
                    conversation_id: r.get(1)?,
                    role: r.get(2)?,
                    content: r.get(3)?,
                    provenance_json: r.get(4)?,
                    created_at_ms: r.get(5)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    pub fn record_event(
        &self,
        agent_id: &str,
        task_id: Option<&str>,
        event_type: &str,
        payload_json: &str,
        now_ms: i64,
    ) -> Result<i64, StoreError> {
        self.conn.execute(
            "INSERT INTO events (agent_id, task_id, event_type, payload_json, created_at_ms)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![agent_id, task_id, event_type, payload_json, now_ms],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn list_events_since(&self, since_event_id: i64) -> Result<Vec<EventRow>, StoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT event_id, agent_id, task_id, event_type, payload_json, created_at_ms
             FROM events WHERE event_id > ?1 ORDER BY event_id ASC LIMIT 500",
        )?;
        let rows = stmt
            .query_map(params![since_event_id], |r| {
                Ok(EventRow {
                    event_id: r.get(0)?,
                    agent_id: r.get(1)?,
                    task_id: r.get(2)?,
                    event_type: r.get(3)?,
                    payload_json: r.get(4)?,
                    created_at_ms: r.get(5)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    pub fn save_brain_config(&self, cfg: &BrainConfig) -> Result<(), StoreError> {
        self.conn.execute(
            "INSERT INTO brain_config (id, provider, model, endpoint, keychain_account, verified_at_ms)
             VALUES (1, ?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(id) DO UPDATE SET
                provider = excluded.provider,
                model = excluded.model,
                endpoint = excluded.endpoint,
                keychain_account = excluded.keychain_account,
                verified_at_ms = excluded.verified_at_ms",
            params![
                cfg.provider,
                cfg.model,
                cfg.endpoint,
                cfg.keychain_account,
                cfg.verified_at_ms
            ],
        )?;
        Ok(())
    }

    pub fn load_brain_config(&self) -> Result<Option<BrainConfig>, StoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT provider, model, endpoint, keychain_account, verified_at_ms FROM brain_config WHERE id = 1",
        )?;
        let mut rows = stmt.query_map([], |r| {
            Ok(BrainConfig {
                provider: r.get(0)?,
                model: r.get(1)?,
                endpoint: r.get(2)?,
                keychain_account: r.get(3)?,
                verified_at_ms: r.get(4)?,
            })
        })?;
        Ok(rows.next().transpose()?)
    }

    pub fn record_usage(&self, entry: &UsageEntry) -> Result<(), StoreError> {
        self.conn.execute(
            "INSERT INTO usage_records (
                usage_id, task_id, provider, model, prompt_tokens, completion_tokens,
                estimated_cost_usd, is_estimated, created_at_ms
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                entry.usage_id,
                entry.task_id,
                entry.provider,
                entry.model,
                entry.prompt_tokens,
                entry.completion_tokens,
                entry.estimated_cost_usd,
                if entry.is_estimated { 1 } else { 0 },
                entry.created_at_ms
            ],
        )?;
        Ok(())
    }

    pub fn total_usage_usd(&self) -> Result<f64, StoreError> {
        let total: Option<f64> = self
            .conn
            .query_row("SELECT SUM(estimated_cost_usd) FROM usage_records", [], |r| r.get(0))?;
        Ok(total.unwrap_or(0.0))
    }

    pub fn append_audit(
        &self,
        timestamp_ms: i64,
        agent_id: &str,
        task_id: Option<&str>,
        actor: &str,
        event_type: &str,
        summary_json: &str,
    ) -> Result<i64, StoreError> {
        let prev_hash: String = self
            .conn
            .query_row(
                "SELECT entry_hash FROM audit_log ORDER BY seq DESC LIMIT 1",
                [],
                |r| r.get(0),
            )
            .unwrap_or_else(|_| "GENESIS".to_string());

        let entry_hash = compute_audit_hash(
            timestamp_ms,
            agent_id,
            task_id.unwrap_or(""),
            actor,
            event_type,
            summary_json,
            &prev_hash,
        );

        self.conn.execute(
            "INSERT INTO audit_log (timestamp_ms, agent_id, task_id, actor, event_type, summary_json, prev_hash, entry_hash)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                timestamp_ms,
                agent_id,
                task_id,
                actor,
                event_type,
                summary_json,
                prev_hash,
                entry_hash
            ],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    pub fn verify_audit_chain(&self) -> Result<usize, StoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT seq, timestamp_ms, agent_id, task_id, actor, event_type, summary_json, prev_hash, entry_hash
             FROM audit_log ORDER BY seq ASC",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, i64>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, Option<String>>(3)?,
                r.get::<_, String>(4)?,
                r.get::<_, String>(5)?,
                r.get::<_, String>(6)?,
                r.get::<_, String>(7)?,
                r.get::<_, String>(8)?,
            ))
        })?;

        let mut expected_prev = "GENESIS".to_string();
        let mut count = 0usize;
        for row in rows {
            let (seq, ts, agent_id, task_id, actor, ev_type, summary, prev, hash) = row?;
            if prev != expected_prev {
                return Err(StoreError::AuditIntegrity(seq));
            }
            let recomputed = compute_audit_hash(
                ts,
                &agent_id,
                task_id.as_deref().unwrap_or(""),
                &actor,
                &ev_type,
                &summary,
                &prev,
            );
            if hash != recomputed {
                return Err(StoreError::AuditIntegrity(seq));
            }
            expected_prev = hash;
            count += 1;
        }
        Ok(count)
    }

    pub fn list_recent_audit(&self, limit: usize) -> Result<Vec<AuditEntryRow>, StoreError> {
        let mut stmt = self.conn.prepare(
            "SELECT seq, timestamp_ms, agent_id, task_id, actor, event_type, summary_json, prev_hash, entry_hash
             FROM audit_log ORDER BY seq DESC LIMIT ?1",
        )?;
        let rows = stmt
            .query_map(params![limit as i64], |r| {
                Ok(AuditEntryRow {
                    seq: r.get(0)?,
                    timestamp_ms: r.get(1)?,
                    agent_id: r.get(2)?,
                    task_id: r.get(3)?,
                    actor: r.get(4)?,
                    event_type: r.get(5)?,
                    summary_json: r.get(6)?,
                    prev_hash: r.get(7)?,
                    entry_hash: r.get(8)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }
}

pub fn init_registry(registry_db_path: &Path, agent_id: &str, dna_version: &str, now_ms: i64) -> Result<(), StoreError> {
    if let Some(parent) = registry_db_path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let conn = Connection::open(registry_db_path)?;
    conn.execute_batch(
        "
        PRAGMA journal_mode = WAL;
        CREATE TABLE IF NOT EXISTS instances (
            agent_id TEXT PRIMARY KEY,
            parent_agent_id TEXT,
            generation_depth INTEGER NOT NULL DEFAULT 0,
            max_depth INTEGER NOT NULL DEFAULT 2,
            can_propagate INTEGER NOT NULL DEFAULT 1,
            lineage_budget_usd REAL NOT NULL DEFAULT 10.0,
            spent_budget_usd REAL NOT NULL DEFAULT 0.0,
            dna_version TEXT NOT NULL,
            status TEXT NOT NULL,
            created_at_ms INTEGER NOT NULL
        );
        CREATE TABLE IF NOT EXISTS shared_packages (
            content_hash TEXT PRIMARY KEY,
            package_id TEXT NOT NULL,
            version TEXT NOT NULL,
            kind TEXT NOT NULL,
            created_at_ms INTEGER NOT NULL
        );
        ",
    )?;
    for col_sql in [
        "ALTER TABLE instances ADD COLUMN max_depth INTEGER NOT NULL DEFAULT 2",
        "ALTER TABLE instances ADD COLUMN can_propagate INTEGER NOT NULL DEFAULT 1",
        "ALTER TABLE instances ADD COLUMN lineage_budget_usd REAL NOT NULL DEFAULT 10.0",
        "ALTER TABLE instances ADD COLUMN spent_budget_usd REAL NOT NULL DEFAULT 0.0",
    ] {
        let _ = conn.execute(col_sql, []);
    }
    conn.execute(
        "INSERT OR IGNORE INTO instances (agent_id, parent_agent_id, generation_depth, dna_version, status, created_at_ms)
         VALUES (?1, NULL, 0, ?2, 'active', ?3)",
        params![agent_id, dna_version, now_ms],
    )?;
    Ok(())
}

fn compute_audit_hash(
    timestamp_ms: i64,
    agent_id: &str,
    task_id: &str,
    actor: &str,
    event_type: &str,
    summary_json: &str,
    prev_hash: &str,
) -> String {
    let mut hasher = Sha256::new();
    hasher.update(timestamp_ms.to_string().as_bytes());
    hasher.update(b"|");
    hasher.update(agent_id.as_bytes());
    hasher.update(b"|");
    hasher.update(task_id.as_bytes());
    hasher.update(b"|");
    hasher.update(actor.as_bytes());
    hasher.update(b"|");
    hasher.update(event_type.as_bytes());
    hasher.update(b"|");
    hasher.update(summary_json.as_bytes());
    hasher.update(b"|");
    hasher.update(prev_hash.as_bytes());
    let digest = hasher.finalize();
    let mut out = String::with_capacity(64);
    for b in digest {
        use std::fmt::Write;
        let _ = write!(&mut out, "{b:02x}");
    }
    out
}
