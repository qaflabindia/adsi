use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::ContractError;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ViewKind {
    Compact,
    Conversation,
    Task,
    Approval,
    Artefact,
    FocusedTool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ComponentType {
    Text,
    Status,
    KeyValue,
    FormInput,
    Table,
    Chart,
    FilePreview,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FormInputType {
    Text,
    Number,
    Select,
    Checkbox,
    Date,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ViewComponent {
    pub id: String,
    #[serde(rename = "type")]
    pub component_type: ComponentType,
    #[serde(default)]
    pub label: Option<String>,
    #[serde(default)]
    pub required: Option<bool>,
    #[serde(default)]
    pub input_type: Option<FormInputType>,
    #[serde(default)]
    pub options: Option<Vec<String>>,
    #[serde(default)]
    pub data: Option<Value>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ViewAction {
    pub id: String,
    pub operation: String,
    pub label: String,
    #[serde(default)]
    pub requires_approval: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ViewSpec {
    pub schema_version: u32,
    pub view_id: String,
    pub task_id: String,
    pub kind: ViewKind,
    pub title: String,
    #[serde(default = "default_true")]
    pub contract_on_complete: bool,
    pub components: Vec<ViewComponent>,
    pub actions: Vec<ViewAction>,
}

fn default_true() -> bool {
    true
}

impl ViewSpec {
    /// Enforce bounded declarative UI rules (component limits and pre-registered action allowlist).
    pub fn validate(&self, allowed_operations: &[&str]) -> Result<(), ContractError> {
        if self.schema_version != 1 {
            return Err(ContractError::UnsupportedSchemaVersion(self.schema_version));
        }
        if self.components.len() > 64 {
            return Err(ContractError::InterfaceViolation(
                "view exceeds 64-component bound".into(),
            ));
        }
        if self.actions.len() > 16 {
            return Err(ContractError::InterfaceViolation(
                "view exceeds 16-action bound".into(),
            ));
        }
        for action in &self.actions {
            if !allowed_operations.contains(&action.operation.as_str()) {
                return Err(ContractError::InterfaceViolation(format!(
                    "unregistered action operation: {}",
                    action.operation
                )));
            }
        }
        Ok(())
    }
}
