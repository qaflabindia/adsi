use serde_json::{json, Value};
use std::collections::HashMap;

/// Generic deterministic interpreter for `declarative_rule` capability packages.
/// Interprets normalization pipelines without hardcoding domain-specific rules in the seed.
pub fn execute_declarative_rule(definition: &Value, input: &Value) -> Result<Value, String> {
    let engine = definition["engine"].as_str().unwrap_or("key_reconcile_v1");
    if engine != "key_reconcile_v1" && engine != "declarative_transform_v1" {
        return Err(format!("unsupported declarative engine: {engine}"));
    }

    let left = input["left_records"]
        .as_array()
        .ok_or_else(|| "missing left_records array".to_string())?;
    let right = input["right_records"]
        .as_array()
        .ok_or_else(|| "missing right_records array".to_string())?;

    let strip_prefixes: Vec<String> = definition["strip_prefixes"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_str().map(|s| s.to_ascii_uppercase()))
                .collect()
        })
        .unwrap_or_default();
    let strip_chars: Vec<char> = definition["strip_chars"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_str().and_then(|s| s.chars().next()))
                .collect()
        })
        .unwrap_or_default();
    let uppercase = definition["uppercase"].as_bool().unwrap_or(true);
    let strip_alpha_prefix = definition["strip_alpha_prefix"].as_bool().unwrap_or(false);
    let key_field = definition["key_field"].as_str().unwrap_or("id");
    let drop_unmatched = definition["drop_unmatched"].as_bool().unwrap_or(false);

    let normalize = |raw: &str| -> String {
        let mut s = raw.trim().to_string();
        if uppercase {
            s = s.to_ascii_uppercase();
        }
        let mut stripped = false;
        for prefix in &strip_prefixes {
            if let Some(rest) = s.strip_prefix(prefix.as_str()) {
                s = rest.to_string();
                stripped = true;
                break;
            }
        }
        if !stripped && strip_alpha_prefix {
            if let Some(pos) = s.find(|c: char| matches!(c, '-' | '_' | '/'))
                && pos > 0
                && s[..pos].chars().all(|c| c.is_ascii_alphabetic())
            {
                s = s[pos + 1..].to_string();
            }
        }
        for ch in &strip_chars {
            s = s.replace(*ch, "");
        }
        s
    };

    let mut right_buckets: HashMap<String, Vec<Value>> = HashMap::new();
    for rec in right {
        let raw_id = rec[key_field].as_str().unwrap_or("");
        right_buckets
            .entry(normalize(raw_id))
            .or_default()
            .push(rec.clone());
    }

    let mut left_buckets: HashMap<String, Vec<Value>> = HashMap::new();
    for rec in left {
        let raw_id = rec[key_field].as_str().unwrap_or("");
        left_buckets
            .entry(normalize(raw_id))
            .or_default()
            .push(rec.clone());
    }

    let mut matched = Vec::new();
    let mut unmatched_left = Vec::new();
    let mut unmatched_right = Vec::new();
    let mut ambiguous = Vec::new();

    for (norm_key, l_items) in &left_buckets {
        match right_buckets.get(norm_key) {
            Some(r_items) if l_items.len() == 1 && r_items.len() == 1 => {
                matched.push(json!({
                    "normalized_key": norm_key,
                    "left": l_items[0],
                    "right": r_items[0]
                }));
            }
            Some(r_items) => {
                ambiguous.push(json!({
                    "normalized_key": norm_key,
                    "left": l_items,
                    "right": r_items
                }));
            }
            None => {
                if !drop_unmatched {
                    unmatched_left.extend(l_items.iter().cloned());
                }
            }
        }
    }

    if !drop_unmatched {
        for (norm_key, r_items) in &right_buckets {
            if !left_buckets.contains_key(norm_key) {
                unmatched_right.extend(r_items.iter().cloned());
            }
        }
    }

    Ok(json!({
        "matched": matched,
        "unmatched_left": unmatched_left,
        "unmatched_right": unmatched_right,
        "ambiguous": ambiguous
    }))
}
