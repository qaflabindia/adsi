use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CapabilityKind {
    DeclarativeRule,
    DeclarativeWorkflow,
    PythonSandboxed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LifecycleState {
    Documented,
    Requested,
    Candidate,
    Tested,
    Approved,
    Active,
    Suspended,
    Quarantined,
    Retired,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PermissionReversibility {
    Reversible,
    Irreversible,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RequestedPermission {
    pub capability: String,
    pub scope: String,
    pub reversibility: PermissionReversibility,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CapabilityPackage {
    pub schema_version: u32,
    pub package_id: String,
    pub version: String,
    pub content_hash: Option<String>,
    pub kind: CapabilityKind,
    pub lifecycle_state: LifecycleState,
    pub description: String,
    pub requested_permissions: Vec<RequestedPermission>,
    pub input_schema: Value,
    pub output_schema: Value,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub definition: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub view_intent: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub supersedes_version: Option<String>,
}
