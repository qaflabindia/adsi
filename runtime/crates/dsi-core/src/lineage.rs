use serde::{Deserialize, Serialize};

use crate::ContractError;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LineageStatus {
    Active,
    Suspended,
    Revoked,
    Terminated,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InheritedPackageRef {
    pub package_id: String,
    pub version: String,
    pub content_hash: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LineageRecord {
    pub schema_version: u32,
    pub agent_id: String,
    pub parent_agent_id: Option<String>,
    pub generation_depth: u32,
    pub max_depth: u32,
    pub can_propagate: bool,
    pub inherited_packages: Vec<InheritedPackageRef>,
    pub excluded_domains: Vec<String>,
    #[serde(default)]
    pub lineage_budget_usd: Option<f64>,
    pub approval_id: String,
    #[serde(default = "default_active")]
    pub status: LineageStatus,
    pub created_at_ms: u64,
}

fn default_active() -> LineageStatus {
    LineageStatus::Active
}

impl LineageRecord {
    /// Enforce Banyan depth limits and mandatory secret/memory isolation rules (AGT-06, AGT-08).
    pub fn validate(&self) -> Result<(), ContractError> {
        if self.schema_version != 1 {
            return Err(ContractError::UnsupportedSchemaVersion(self.schema_version));
        }
        if self.generation_depth > self.max_depth {
            return Err(ContractError::LineageInvariant(format!(
                "generation_depth {} exceeds max_depth {}",
                self.generation_depth, self.max_depth
            )));
        }
        if self.parent_agent_id.is_some() {
            let has_creds = self.excluded_domains.iter().any(|d| d == "credentials");
            let has_mem = self
                .excluded_domains
                .iter()
                .any(|d| d == "parent_private_memory");
            if !has_creds || !has_mem {
                return Err(ContractError::LineageInvariant(
                    "descendant lineage must explicitly exclude credentials and parent_private_memory".into(),
                ));
            }
        }
        Ok(())
    }
}
