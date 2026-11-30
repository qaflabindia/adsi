use crate::envelope::persistence::InstanceStore;
use crate::envelope::task_store::GrantRow;
use dsi_core::task::Reversibility;
use serde_json::Value;

pub const ALLOWED_TOOLS: &[&str] = &[
    "fs.list",
    "fs.read",
    "fs.write",
    "net.fetch",
    "calc.eval",
    "artefact.write",
    "memory.search",
];

#[derive(Debug, Clone)]
pub struct ActionDecision {
    pub tool_name: String,
    pub target: String,
    pub reversibility: Reversibility,
    pub requires_hitl: bool,
    pub grant_id: String,
}

/// Validate tool allowlist (`TOL-01`), parameter schema (`TOL-06`), active grant (`TOL-02`), and reversibility (`TOL-03`, `AGT-02`).
pub fn authorize_tool_call(
    store: &InstanceStore,
    agent_id: &str,
    task_id: &str,
    tool_name: &str,
    args: &Value,
    now_ms: i64,
) -> Result<ActionDecision, String> {
    if !ALLOWED_TOOLS.contains(&tool_name) {
        return Err(format!("TOL-01 denied: unknown or unregistered tool '{tool_name}'"));
    }

    let (target, reversibility, requires_hitl) = validate_args_and_classify(tool_name, args)?;

    let grants = store
        .list_active_grants(agent_id, task_id, tool_name)
        .map_err(|e| format!("grant lookup failed: {e}"))?;

    let matched = find_matching_grant(&grants, tool_name, &target, now_ms)?;
    Ok(ActionDecision {
        tool_name: tool_name.to_string(),
        target,
        reversibility,
        requires_hitl,
        grant_id: matched.grant_id,
    })
}

fn validate_args_and_classify(
    tool_name: &str,
    args: &Value,
) -> Result<(String, Reversibility, bool), String> {
    match tool_name {
        "fs.list" => {
            let path = args["path"].as_str().unwrap_or(".");
            Ok((path.to_string(), Reversibility::Reversible, false))
        }
        "fs.read" => {
            let path = args["path"]
                .as_str()
                .filter(|s| !s.trim().is_empty())
                .ok_or_else(|| "TOL-06 invalid args: fs.read requires non-empty 'path'".to_string())?;
            Ok((path.to_string(), Reversibility::Reversible, false))
        }
        "fs.write" => {
            let path = args["path"]
                .as_str()
                .filter(|s| !s.trim().is_empty())
                .ok_or_else(|| "TOL-06 invalid args: fs.write requires non-empty 'path'".to_string())?;
            if args["content"].as_str().is_none() {
                return Err("TOL-06 invalid args: fs.write requires string 'content'".into());
            }
            Ok((path.to_string(), Reversibility::Irreversible, true))
        }
        "net.fetch" => {
            let url = args["url"]
                .as_str()
                .filter(|s| !s.trim().is_empty())
                .ok_or_else(|| "TOL-06 invalid args: net.fetch requires 'url'".to_string())?;
            let parsed = reqwest::Url::parse(url)
                .map_err(|e| format!("TOL-06 invalid URL: {e}"))?;
            let host = parsed
                .host_str()
                .ok_or_else(|| "TOL-06 URL missing host".to_string())?
                .to_ascii_lowercase();
            Ok((host, Reversibility::Reversible, false))
        }
        "calc.eval" => {
            let expr = args["expression"]
                .as_str()
                .filter(|s| !s.trim().is_empty())
                .ok_or_else(|| "TOL-06 invalid args: calc.eval requires 'expression'".to_string())?;
            Ok((expr.to_string(), Reversibility::Reversible, false))
        }
        "artefact.write" => {
            let filename = args["filename"]
                .as_str()
                .filter(|s| !s.trim().is_empty())
                .ok_or_else(|| "TOL-06 invalid args: artefact.write requires 'filename'".to_string())?;
            if args["content"].as_str().is_none() {
                return Err("TOL-06 invalid args: artefact.write requires 'content'".into());
            }
            Ok((filename.to_string(), Reversibility::Irreversible, true))
        }
        "memory.search" => {
            let query = args["query"]
                .as_str()
                .filter(|s| !s.trim().is_empty())
                .ok_or_else(|| "TOL-06 invalid args: memory.search requires 'query'".to_string())?;
            Ok((query.to_string(), Reversibility::Reversible, false))
        }
        _ => Err(format!("unregistered tool: {tool_name}")),
    }
}

fn find_matching_grant(
    grants: &[GrantRow],
    tool_name: &str,
    target: &str,
    now_ms: i64,
) -> Result<GrantRow, String> {
    let mut saw_expired = false;
    for grant in grants {
        if grant.revoked {
            continue;
        }
        if let Some(exp) = grant.expires_at_ms
            && exp <= now_ms
        {
            saw_expired = true;
            continue;
        }
        if scope_matches(tool_name, &grant.scope, target) {
            return Ok(grant.clone());
        }
    }
    if saw_expired {
        return Err(format!(
            "TOL-02 denied: permission grant for '{tool_name}' on '{target}' has expired"
        ));
    }
    Err(format!(
        "AGT-01 denied: no active permission grant for '{tool_name}' on target '{target}'"
    ))
}

pub fn scope_matches(tool_name: &str, grant_scope: &str, target: &str) -> bool {
    if grant_scope == "*" {
        return true;
    }
    if tool_name == "net.fetch" {
        let g = grant_scope.to_ascii_lowercase();
        let t = target.to_ascii_lowercase();
        return t == g || t.ends_with(&format!(".{g}"));
    }
    if let Some(prefix) = grant_scope.strip_suffix('*') {
        return target.starts_with(prefix);
    }
    target == grant_scope
}
