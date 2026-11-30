use crate::envelope::persistence::{InstanceStore, StoreError};

#[derive(Debug, Clone)]
pub struct BudgetLimits {
    pub max_total_usd: f64,
    pub max_tokens_per_turn: u64,
}

impl Default for BudgetLimits {
    fn default() -> Self {
        Self {
            max_total_usd: 10.0,
            max_tokens_per_turn: 16_384,
        }
    }
}

/// Fail closed when cumulative spend reaches or exceeds configured ceiling (`TOL-08`).
pub fn check_budget(store: &InstanceStore, limits: &BudgetLimits) -> Result<f64, String> {
    let spent = store
        .total_usage_usd()
        .map_err(|e: StoreError| format!("budget read error: {e}"))?;
    if spent >= limits.max_total_usd {
        return Err(format!(
            "budget exhausted: spent ${spent:.4} >= limit ${:.4}",
            limits.max_total_usd
        ));
    }
    Ok(limits.max_total_usd - spent)
}

/// Conservative cost estimate when a provider omits billing metadata; tagged `is_estimated = true`.
pub fn estimate_cost_usd(prompt_tokens: i64, completion_tokens: i64) -> f64 {
    let input_cost = (prompt_tokens as f64 / 1_000_000.0) * 0.50;
    let output_cost = (completion_tokens as f64 / 1_000_000.0) * 1.50;
    input_cost + output_cost
}
