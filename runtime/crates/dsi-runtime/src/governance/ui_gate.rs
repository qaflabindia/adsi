use dsi_core::interface::ViewSpec;

pub const MAX_VIEW_PAYLOAD_BYTES: usize = 65_536;

pub const REGISTERED_VIEW_OPERATIONS: &[&str] = &[
    "view.refresh",
    "view.contract",
    "records.inspect",
    "inventory.accept_match",
    "inventory.reject_match",
    "task.submit_parameters",
    "task.complete",
];

pub const MUTATING_VIEW_OPERATIONS: &[&str] = &[
    "inventory.accept_match",
    "inventory.reject_match",
    "task.submit_parameters",
    "task.complete",
];

const FORBIDDEN_UI_PATTERNS: &[&str] = &[
    "<script",
    "</script",
    "javascript:",
    "onerror=",
    "onload=",
    "<iframe",
    "eval(",
];

/// Validate a declarative `ViewSpec` against schema bounds, pre-registered operations, and XSS rules.
pub fn validate_view_spec(spec: &ViewSpec) -> Result<(), String> {
    let serialized = serde_json::to_string(spec).map_err(|e| e.to_string())?;
    if serialized.len() > MAX_VIEW_PAYLOAD_BYTES {
        return Err(format!(
            "view specification exceeds {MAX_VIEW_PAYLOAD_BYTES}-byte limit"
        ));
    }

    spec.validate(REGISTERED_VIEW_OPERATIONS)
        .map_err(|e| e.to_string())?;

    let lower = serialized.to_ascii_lowercase();
    for pat in FORBIDDEN_UI_PATTERNS {
        if lower.contains(pat) {
            return Err(format!(
                "TRANSFIGURATION blocked unsafe executable/HTML pattern '{pat}' in view specification"
            ));
        }
    }

    Ok(())
}

/// Enforce caller authority for a registered view operation (`IAM-01`, `AGT-01`).
/// A generated view never grants new permissions; `read_only` callers cannot invoke mutations.
pub fn authorize_view_operation(operation: &str, actor_role: &str) -> Result<(), String> {
    if !REGISTERED_VIEW_OPERATIONS.contains(&operation) {
        return Err(format!("TOL-01 denied unregistered view operation '{operation}'"));
    }
    let mutating = MUTATING_VIEW_OPERATIONS.contains(&operation);
    match actor_role {
        "owner" => Ok(()),
        "read_only" => {
            if mutating {
                Err(format!(
                    "IAM-01 denied: read_only role cannot execute mutating operation '{operation}'"
                ))
            } else {
                Ok(())
            }
        }
        other => Err(format!("IAM-01 denied: unrecognized actor role '{other}'")),
    }
}
