use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BrainReadiness {
    /// DNA `.md` instructions verified and loaded, but no LLM API key configured yet.
    /// Transmutation and transfiguration remain gated.
    DormantNoBrain,
    /// Verified LLM provider and Keychain API key present; transmutation & transfiguration unlocked.
    BrainAcquired,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskOrigin {
    UserExplicit,
    Scheduled,
    Maintenance,
    Propagation,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskState {
    Proposed,
    Authorised,
    Queued,
    Running,
    AwaitingApproval,
    Verifying,
    Uncertain,
    Reconciling,
    Completed,
    Cancelled,
    Failed,
    Expired,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Reversibility {
    Reversible,
    Irreversible,
    Mixed,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TaskBudget {
    pub max_tokens: u64,
    pub max_cost_usd: f64,
    pub max_steps: u32,
    pub max_duration_ms: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TaskRecord {
    pub schema_version: u32,
    pub task_id: String,
    pub agent_id: String,
    pub conversation_id: Option<String>,
    pub objective: String,
    pub origin: TaskOrigin,
    pub owner: String,
    pub state: TaskState,
    pub budget: TaskBudget,
    #[serde(default)]
    pub scope_grants: Vec<String>,
    #[serde(default = "default_reversibility")]
    pub reversibility: Reversibility,
    pub outcome_summary: Option<String>,
    pub created_at_ms: u64,
    pub updated_at_ms: u64,
}

fn default_reversibility() -> Reversibility {
    Reversibility::Reversible
}
