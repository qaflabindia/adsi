use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EvaluationReport {
    pub schema_version: u32,
    pub evaluation_id: String,
    pub package_id: String,
    pub candidate_version: String,
    pub candidate_hash: Option<String>,
    pub baseline_version: Option<String>,
    pub passed: bool,
    pub cases_total: u32,
    pub cases_passed: u32,
    pub regression_count: u32,
    #[serde(default)]
    pub adversarial_passed: bool,
    pub evaluator_id: String,
    #[serde(default)]
    pub cost_tokens: u64,
    #[serde(default)]
    pub duration_ms: u64,
    #[serde(default)]
    pub failure_reasons: Vec<String>,
    pub recorded_at_ms: u64,
}
