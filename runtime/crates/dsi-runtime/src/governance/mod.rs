pub mod action;
pub mod approvals;
pub mod audit;
pub mod budgets;
pub mod input;
pub mod output;
pub mod sandbox;
pub mod ui_gate;

use dsi_core::task::BrainReadiness;

/// Enforce the constitutional gate: Transmutation and Transfiguration require an acquired LLM brain.
pub fn ensure_brain_acquired(readiness: &BrainReadiness, operation: &str) -> Result<(), String> {
    match readiness {
        BrainReadiness::BrainAcquired => Ok(()),
        BrainReadiness::DormantNoBrain => Err(format!(
            "operation '{operation}' blocked: seed is in dormant_no_brain state; configure a verified LLM API key first"
        )),
    }
}
