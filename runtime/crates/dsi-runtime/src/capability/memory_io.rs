use crate::envelope::persistence::InstanceStore;
use serde_json::{json, Value};

/// Bounded full-text search over authorized messages and artifacts with explicit provenance.
pub fn memory_search(store: &InstanceStore, query: &str, limit: usize) -> Result<Value, String> {
    let clean_query: String = query
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || c.is_whitespace())
        .collect();
    if clean_query.trim().is_empty() {
        return Ok(json!({ "query": query, "results": [] }));
    }

    let msg_hits = store
        .search_messages_fts(clean_query.trim(), limit.min(10))
        .unwrap_or_default();
    let results: Vec<Value> = msg_hits
        .into_iter()
        .map(|(id, role, content)| {
            json!({
                "source_type": "message",
                "source_id": id,
                "role": role,
                "epistemic_label": "observation",
                "excerpt": content
            })
        })
        .collect();

    Ok(json!({ "query": clean_query, "results": results }))
}
