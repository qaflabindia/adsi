/// Redact known credential values and common API key shapes before logging or returning IPC errors.
pub fn redact_secrets(text: &str, known_secrets: &[&str]) -> String {
    let mut sanitized = text.to_string();
    for secret in known_secrets {
        if !secret.is_empty() {
            sanitized = sanitized.replace(secret, "[REDACTED]");
        }
    }
    for prefix in ["sk-ant-", "sk-proj-", "sk-", "AIza"] {
        while let Some(idx) = sanitized.find(prefix) {
            let end = sanitized[idx..]
                .find(|c: char| c.is_whitespace() || c == '"' || c == '\'' || c == '&')
                .map(|off| idx + off)
                .unwrap_or(sanitized.len());
            sanitized.replace_range(idx..end, "[REDACTED_KEY]");
        }
    }
    sanitized
}
