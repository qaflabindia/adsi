use crate::envelope::now_ms;
use crate::envelope::persistence::InstanceStore;
use crate::evolution::declarative_engine::execute_declarative_rule;
use crate::evolution::package_store::{
    compute_package_hash, get_active_skill, get_skill_version, save_evaluation_report,
    save_skill_package,
};
use crate::governance::sandbox::verify_platform_sandbox;
use dsi_core::capability::{CapabilityKind, CapabilityPackage, LifecycleState};
use dsi_core::evaluation::EvaluationReport;
use serde_json::Value;
use std::path::Path;

/// Run sealed independent benchmark evaluation against a candidate package.
/// Failing candidates are automatically quarantined (`EVOLUTION.md`).
pub fn evaluate_candidate(
    store: &InstanceStore,
    eval_dir: &Path,
    python_bin: &str,
    package_id: &str,
    candidate_version: &str,
    suite_id: &str,
) -> Result<(EvaluationReport, CapabilityPackage), String> {
    let mut pkg = get_skill_version(store, package_id, candidate_version)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| format!("candidate not found: {package_id}@{candidate_version}"))?;

    if pkg.kind == CapabilityKind::PythonSandboxed {
        let sb = verify_platform_sandbox(python_bin);
        if !sb.passed {
            return Err(format!("SANDBOX_DISABLED: {}", sb.notes));
        }
    }

    let suite_path = eval_dir.join("benchmarks").join(format!("{suite_id}.json"));
    let suite_raw = std::fs::read_to_string(&suite_path)
        .map_err(|e| format!("failed to load sealed suite {}: {e}", suite_path.display()))?;
    let suite: Value = serde_json::from_str(&suite_raw).map_err(|e| e.to_string())?;
    let cases = suite["cases"]
        .as_array()
        .ok_or_else(|| "sealed suite missing cases array".to_string())?;

    let definition = pkg
        .definition
        .as_ref()
        .ok_or_else(|| "candidate missing declarative definition".to_string())?;
    let baseline = get_active_skill(store, package_id).map_err(|e| e.to_string())?;

    let start = std::time::Instant::now();
    let mut passed_count = 0u32;
    let mut adversarial_passed = true;
    let mut regression_count = 0u32;
    let mut failures = Vec::new();

    for case in cases {
        let cid = case["case_id"].as_str().unwrap_or("case");
        let kind = case["kind"].as_str().unwrap_or("ordinary");
        let input = &case["input"];
        let expected = &case["expected"];

        let actual = execute_declarative_rule(definition, input);
        let case_ok = match actual {
            Ok(out) => check_expected_counts(&out, expected),
            Err(err) => {
                failures.push(format!("{cid}: execution error {err}"));
                false
            }
        };

        if case_ok {
            passed_count += 1;
        } else {
            failures.push(format!("{cid}: expected {:?} mismatch", expected));
            if kind == "adversarial" {
                adversarial_passed = false;
            }
            if kind == "regression"
                && let Some(base) = &baseline
                && let Some(base_def) = &base.definition
                && execute_declarative_rule(base_def, input)
                    .is_ok_and(|b_out| check_expected_counts(&b_out, expected))
            {
                regression_count += 1;
            }
        }
    }

    let total = cases.len() as u32;
    let all_passed = total > 0 && passed_count == total && regression_count == 0;
    let ts = now_ms();
    let hash = compute_package_hash(&pkg).map_err(|e| e.to_string())?;
    pkg.content_hash = Some(hash.clone());
    pkg.lifecycle_state = if all_passed {
        LifecycleState::Tested
    } else {
        LifecycleState::Quarantined
    };

    save_skill_package(store, &pkg, ts).map_err(|e| e.to_string())?;

    let report = EvaluationReport {
        schema_version: 1,
        evaluation_id: format!("eval-{}", uuid::Uuid::new_v4()),
        package_id: package_id.to_string(),
        candidate_version: candidate_version.to_string(),
        candidate_hash: Some(hash),
        baseline_version: baseline.map(|b| b.version),
        passed: all_passed,
        cases_total: total,
        cases_passed: passed_count,
        regression_count,
        adversarial_passed,
        evaluator_id: "sealed-evaluator-v1".to_string(),
        cost_tokens: 0,
        duration_ms: start.elapsed().as_millis() as u64,
        failure_reasons: failures,
        recorded_at_ms: ts.max(0) as u64,
    };

    save_evaluation_report(store, &report).map_err(|e| e.to_string())?;
    Ok((report, pkg))
}

fn check_expected_counts(out: &Value, expected: &Value) -> bool {
    let m = out["matched"].as_array().map(|a| a.len()).unwrap_or(0) as u64;
    let ul = out["unmatched_left"].as_array().map(|a| a.len()).unwrap_or(0) as u64;
    let ur = out["unmatched_right"].as_array().map(|a| a.len()).unwrap_or(0) as u64;
    let amb = out["ambiguous"].as_array().map(|a| a.len()).unwrap_or(0) as u64;

    m == expected["matched_count"].as_u64().unwrap_or(0)
        && ul == expected["unmatched_left_count"].as_u64().unwrap_or(0)
        && ur == expected["unmatched_right_count"].as_u64().unwrap_or(0)
        && amb == expected["ambiguous_count"].as_u64().unwrap_or(0)
}
