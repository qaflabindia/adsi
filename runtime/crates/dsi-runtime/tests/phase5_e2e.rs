use dsi_core::ipc::{IpcEnvelope, IpcKind, IpcMethod};
use dsi_runtime::capability::keychain::CredentialStore;
use dsi_runtime::daemon::DaemonState;
use dsi_runtime::governance::sandbox::verify_platform_sandbox;
use dsi_runtime::ipc::start_ipc_server;
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::Arc;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .expect("canonicalize repo root")
}

async fn rpc(
    client: &reqwest::Client,
    addr: &str,
    token: &str,
    method: IpcMethod,
    payload: Value,
) -> (u16, Value) {
    let env = IpcEnvelope {
        protocol_version: 1,
        message_id: uuid::Uuid::new_v4().to_string(),
        correlation_id: None,
        agent_id: Some("agent-root-01".to_string()),
        task_id: None,
        timestamp_ms: None,
        kind: IpcKind::Request,
        method: Some(method),
        timeout_ms: Some(30_000),
        payload,
        error: None,
        event_id: None,
    };
    let resp = client
        .post(format!("http://{addr}/rpc"))
        .bearer_auth(token)
        .json(&env)
        .send()
        .await
        .expect("rpc call");
    let status = resp.status().as_u16();
    let val = resp.json::<Value>().await.expect("json response");
    (status, val)
}

#[tokio::test]
async fn phase5_acquisition_quarantine_restart_reuse_evolution_and_rollback() {
    let root = repo_root();
    let temp_base = std::env::temp_dir().join(format!("agent-dsi-p5-{}", uuid::Uuid::new_v4()));
    let data_dir = temp_base.join("data");
    let vault_dir = temp_base.join("keychain");

    let keychain = CredentialStore::for_test_dir(&vault_dir);
    let state1 = Arc::new(
        DaemonState::bootstrap(
            root.clone(),
            root.join("specifications"),
            data_dir.clone(),
            keychain.clone(),
        )
        .expect("bootstrap"),
    );
    let (bound1, h1) = start_ipc_server(Arc::clone(&state1), "127.0.0.1:0")
        .await
        .expect("bind");
    let client = reqwest::Client::new();

    // 1. Seed starts without inventory matching procedure
    let (st_ls, ls_val) = rpc(&client, &bound1.addr, &bound1.token, IpcMethod::ListSkills, json!({})).await;
    assert_eq!(st_ls, 200);
    assert!(ls_val["payload"]["skills"].as_array().unwrap().is_empty());

    // Verify sandbox gate check executes cleanly and returns explicit report
    let sb = verify_platform_sandbox("python3");
    assert_eq!(sb.mechanism, "macos_seatbelt");

    // 2. Acquire brain to unlock transmutation
    let (st_cfg, _) = rpc(
        &client,
        &bound1.addr,
        &bound1.token,
        IpcMethod::ConfigureBrain,
        json!({ "provider": "mock_echo", "model": "mock-1", "api_key": "sk-p5-key" }),
    )
    .await;
    assert_eq!(st_cfg, 200);

    // 3. Submit deliberately defective candidate (silently drops unmatched items) -> must quarantine
    let (st_bad, _) = rpc(
        &client,
        &bound1.addr,
        &bound1.token,
        IpcMethod::ProposeSkill,
        json!({
            "package": {
                "schema_version": 1,
                "package_id": "reconcile.key_normaliser",
                "version": "0.0.1",
                "content_hash": null,
                "kind": "declarative_rule",
                "lifecycle_state": "candidate",
                "description": "Defective rule dropping unmatched rows",
                "requested_permissions": [],
                "input_schema": { "type": "object" },
                "output_schema": { "type": "object" },
                "definition": {
                    "engine": "key_reconcile_v1",
                    "strip_prefixes": ["SKU-", "WHB-"],
                    "drop_unmatched": true
                }
            }
        }),
    )
    .await;
    assert_eq!(st_bad, 200);

    let (st_bad_eval, bad_eval_val) = rpc(
        &client,
        &bound1.addr,
        &bound1.token,
        IpcMethod::EvaluateSkill,
        json!({
            "package_id": "reconcile.key_normaliser",
            "version": "0.0.1",
            "suite_id": "inventory_reconciliation_v1"
        }),
    )
    .await;
    assert_eq!(st_bad_eval, 200);
    assert_eq!(bad_eval_val["payload"]["report"]["passed"], false);
    assert_eq!(bad_eval_val["payload"]["package"]["lifecycle_state"], "quarantined");

    // Promoting quarantined candidate must be rejected (CHG-04)
    let (st_prom_fail, _) = rpc(
        &client,
        &bound1.addr,
        &bound1.token,
        IpcMethod::PromoteSkill,
        json!({ "package_id": "reconcile.key_normaliser", "version": "0.0.1" }),
    )
    .await;
    assert_eq!(st_prom_fail, 400);

    // 4. Synthesize valid candidate v0.1.0 via Python Strategy worker, evaluate, and promote
    let (st_p1, p1_val) = rpc(
        &client,
        &bound1.addr,
        &bound1.token,
        IpcMethod::ProposeSkill,
        json!({
            "objective": "Reconcile inventory records across SKU and WHB prefixes without dropping unmatched items",
            "version": "0.1.0",
            "sample_input": {
                "left_records": [{ "id": "SKU-101" }],
                "right_records": [{ "id": "WHB-101" }]
            }
        }),
    )
    .await;
    assert_eq!(st_p1, 200);
    assert_eq!(p1_val["payload"]["action"], "proposed_candidate");

    let (st_ev1, ev1_val) = rpc(
        &client,
        &bound1.addr,
        &bound1.token,
        IpcMethod::EvaluateSkill,
        json!({
            "package_id": "reconcile.key_normaliser",
            "version": "0.1.0",
            "suite_id": "inventory_reconciliation_v1"
        }),
    )
    .await;
    assert_eq!(st_ev1, 200);
    assert_eq!(ev1_val["payload"]["report"]["passed"], true);
    assert_eq!(ev1_val["payload"]["report"]["cases_passed"], 3);

    let (st_pr1, pr1_val) = rpc(
        &client,
        &bound1.addr,
        &bound1.token,
        IpcMethod::PromoteSkill,
        json!({ "package_id": "reconcile.key_normaliser", "version": "0.1.0" }),
    )
    .await;
    assert_eq!(st_pr1, 200);
    let v1_hash = pr1_val["payload"]["promoted"]["content_hash"]
        .as_str()
        .unwrap()
        .to_string();
    assert!(data_dir
        .join(format!("registry/shared_packages/{v1_hash}.json"))
        .exists());

    // 5. Restart daemon and prove exact package reuse on unseen records (zero regeneration)
    h1.abort();
    drop(state1);

    let state2 = Arc::new(
        DaemonState::bootstrap(
            root.clone(),
            root.join("specifications"),
            data_dir.clone(),
            keychain,
        )
        .expect("restart"),
    );
    let (bound2, h2) = start_ipc_server(Arc::clone(&state2), "127.0.0.1:0")
        .await
        .expect("rebind");

    let (st_reuse, reuse_val) = rpc(
        &client,
        &bound2.addr,
        &bound2.token,
        IpcMethod::ProposeSkill,
        json!({ "objective": "Reconcile new warehouse inventory CSVs" }),
    )
    .await;
    assert_eq!(st_reuse, 200);
    assert_eq!(reuse_val["payload"]["action"], "reused_existing");
    assert_eq!(reuse_val["payload"]["package"]["content_hash"], v1_hash);

    let (st_inv, inv_val) = rpc(
        &client,
        &bound2.addr,
        &bound2.token,
        IpcMethod::InvokeSkill,
        json!({
            "package_id": "reconcile.key_normaliser",
            "input": {
                "left_records": [{ "id": "SKU-777", "qty": 2 }, { "id": "SKU-900", "qty": 1 }],
                "right_records": [{ "id": "WHB-777", "qty": 2 }]
            }
        }),
    )
    .await;
    assert_eq!(st_inv, 200);
    assert_eq!(inv_val["payload"]["version"], "0.1.0");
    assert_eq!(inv_val["payload"]["content_hash"], v1_hash);
    assert_eq!(inv_val["payload"]["output"]["matched"].as_array().unwrap().len(), 1);
    assert_eq!(inv_val["payload"]["output"]["unmatched_left"].as_array().unwrap().len(), 1);

    // 6. Evolve v0.2.0 for changed convention, promote, then rollback to v0.1.0
    let (st_p2, _) = rpc(
        &client,
        &bound2.addr,
        &bound2.token,
        IpcMethod::ProposeSkill,
        json!({
            "objective": "Handle INV/2026/001 and WH-2026001 convention alongside SKU/WHB",
            "force_new": true,
            "version": "0.2.0",
            "sample_input": {
                "left_records": [{ "id": "INV/2026/001" }, { "id": "SKU-101" }],
                "right_records": [{ "id": "WH-2026001" }, { "id": "WHB-101" }]
            }
        }),
    )
    .await;
    assert_eq!(st_p2, 200);

    let (st_ev2, ev2_val) = rpc(
        &client,
        &bound2.addr,
        &bound2.token,
        IpcMethod::EvaluateSkill,
        json!({
            "package_id": "reconcile.key_normaliser",
            "version": "0.2.0",
            "suite_id": "inventory_reconciliation_v2"
        }),
    )
    .await;
    assert_eq!(st_ev2, 200);
    assert_eq!(ev2_val["payload"]["report"]["passed"], true);
    assert_eq!(ev2_val["payload"]["report"]["regression_count"], 0);

    let (st_pr2, pr2_val) = rpc(
        &client,
        &bound2.addr,
        &bound2.token,
        IpcMethod::PromoteSkill,
        json!({ "package_id": "reconcile.key_normaliser", "version": "0.2.0" }),
    )
    .await;
    assert_eq!(st_pr2, 200);
    assert_eq!(pr2_val["payload"]["promoted"]["supersedes_version"], "0.1.0");

    // Rollback restores 0.1.0 and quarantines 0.2.0
    let (st_rb, rb_val) = rpc(
        &client,
        &bound2.addr,
        &bound2.token,
        IpcMethod::RollbackSkill,
        json!({ "package_id": "reconcile.key_normaliser" }),
    )
    .await;
    assert_eq!(st_rb, 200);
    assert_eq!(rb_val["payload"]["restored_active"]["version"], "0.1.0");
    assert_eq!(rb_val["payload"]["quarantined"]["version"], "0.2.0");

    let (st_inv2, inv2_val) = rpc(
        &client,
        &bound2.addr,
        &bound2.token,
        IpcMethod::InvokeSkill,
        json!({
            "package_id": "reconcile.key_normaliser",
            "input": {
                "left_records": [{ "id": "SKU-101" }],
                "right_records": [{ "id": "WHB-101" }]
            }
        }),
    )
    .await;
    assert_eq!(st_inv2, 200);
    assert_eq!(inv2_val["payload"]["version"], "0.1.0");
    assert_eq!(inv2_val["payload"]["content_hash"], v1_hash);

    h2.abort();
    let _ = std::fs::remove_dir_all(&temp_base);
}
