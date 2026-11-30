use dsi_core::ipc::{IpcEnvelope, IpcKind, IpcMethod};
use dsi_runtime::capability::keychain::CredentialStore;
use dsi_runtime::daemon::DaemonState;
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
        agent_id: None,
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
async fn phase6_banyan_propagation_isolation_quotas_and_subtree_halt() {
    let root = repo_root();
    let temp_base = std::env::temp_dir().join(format!("agent-dsi-p6-{}", uuid::Uuid::new_v4()));
    let data_dir = temp_base.join("data");
    let vault_dir = temp_base.join("keychain");
    let spec_dir = root.join("specifications");

    let keychain = CredentialStore::for_test_dir(&vault_dir);
    let parent = Arc::new(
        DaemonState::bootstrap(root.clone(), spec_dir.clone(), data_dir.clone(), keychain.clone())
            .expect("bootstrap parent"),
    );
    let (bound_p, h_p) = start_ipc_server(Arc::clone(&parent), "127.0.0.1:0")
        .await
        .expect("bind parent");
    let client = reqwest::Client::new();

    // 1. Parent acquires brain, writes parent-only file, and promotes verified skill
    assert_eq!(
        rpc(
            &client,
            &bound_p.addr,
            &bound_p.token,
            IpcMethod::ConfigureBrain,
            json!({ "provider": "mock_echo", "model": "mock-1", "api_key": "sk-parent-only-secret" }),
        )
        .await
        .0,
        200
    );
    assert_eq!(
        rpc(
            &client,
            &bound_p.addr,
            &bound_p.token,
            IpcMethod::SubmitMessage,
            json!({ "conversation_id": "conv-default", "content": "Parent confidential memo" }),
        )
        .await
        .0,
        200
    );
    std::fs::write(
        data_dir.join("instances/agent-root-01/workspace/parent_only_ledger.csv"),
        "parent_secret_row,100",
    )
    .unwrap();

    assert_eq!(
        rpc(
            &client,
            &bound_p.addr,
            &bound_p.token,
            IpcMethod::ProposeSkill,
            json!({
                "objective": "Reconcile inventory records across SKU and WHB prefixes",
                "version": "0.1.0",
                "sample_input": {
                    "left_records": [{ "id": "SKU-101" }],
                    "right_records": [{ "id": "WHB-101" }]
                }
            }),
        )
        .await
        .0,
        200
    );
    assert_eq!(
        rpc(
            &client,
            &bound_p.addr,
            &bound_p.token,
            IpcMethod::EvaluateSkill,
            json!({
                "package_id": "reconcile.key_normaliser",
                "version": "0.1.0",
                "suite_id": "inventory_reconciliation_v1"
            }),
        )
        .await
        .0,
        200
    );
    assert_eq!(
        rpc(
            &client,
            &bound_p.addr,
            &bound_p.token,
            IpcMethod::PromoteSkill,
            json!({ "package_id": "reconcile.key_normaliser", "version": "0.1.0" }),
        )
        .await
        .0,
        200
    );

    // 2. Provision child agent-wh-b-01 (depth=1, max_depth=2, budget=3.0)
    let (st_prop_call, _) = rpc(
        &client,
        &bound_p.addr,
        &bound_p.token,
        IpcMethod::ProposePropagation,
        json!({
            "domain": "Warehouse B",
            "child_agent_id": "agent-wh-b-01",
            "inherited_packages": ["reconcile.key_normaliser"]
        }),
    )
    .await;
    assert_eq!(st_prop_call, 200);

    let (st_child, child_val) = rpc(
        &client,
        &bound_p.addr,
        &bound_p.token,
        IpcMethod::ApprovePropagation,
        json!({
            "child_agent_id": "agent-wh-b-01",
            "budget_usd": 3.0,
            "max_depth": 2,
            "can_propagate": true,
            "inherited_packages": ["reconcile.key_normaliser"]
        }),
    )
    .await;
    assert_eq!(st_child, 200);
    assert_eq!(child_val["payload"]["lineage"]["generation_depth"], 1);

    // Quota check: attempting another child requesting $8.0 > remaining $7.0 must fail
    let (st_over_bud, _) = rpc(
        &client,
        &bound_p.addr,
        &bound_p.token,
        IpcMethod::ApprovePropagation,
        json!({
            "child_agent_id": "agent-over-budget",
            "budget_usd": 8.0,
            "max_depth": 2
        }),
    )
    .await;
    assert_eq!(st_over_bud, 400);

    // 3. Stop parent process completely; boot child independently
    h_p.abort();
    drop(parent);

    let child = Arc::new(
        DaemonState::bootstrap_agent(
            root.clone(),
            spec_dir.clone(),
            data_dir.clone(),
            keychain.clone(),
            "agent-wh-b-01",
        )
        .expect("boot child independently"),
    );
    let (bound_c, h_c) = start_ipc_server(Arc::clone(&child), "127.0.0.1:0")
        .await
        .expect("bind child");

    // Child does NOT inherit parent's Keychain API key or conversation history (AGT-06)
    let (st_c_brain, c_brain_val) =
        rpc(&client, &bound_c.addr, &bound_c.token, IpcMethod::GetBrainStatus, json!({})).await;
    assert_eq!(st_c_brain, 200);
    assert_eq!(c_brain_val["payload"]["status"]["brain_readiness"], "dormant_no_brain");

    let (st_c_hist, c_hist_val) = rpc(
        &client,
        &bound_c.addr,
        &bound_c.token,
        IpcMethod::GetTask,
        json!({ "conversation_id": "conv-default" }),
    )
    .await;
    assert_eq!(st_c_hist, 200);
    assert!(c_hist_val["payload"]["messages"].as_array().unwrap().is_empty());

    // Child executes its inherited verified skill while parent is stopped
    let (st_c_inv, c_inv_val) = rpc(
        &client,
        &bound_c.addr,
        &bound_c.token,
        IpcMethod::InvokeSkill,
        json!({
            "package_id": "reconcile.key_normaliser",
            "input": {
                "left_records": [{ "id": "SKU-500" }],
                "right_records": [{ "id": "WHB-500" }]
            }
        }),
    )
    .await;
    assert_eq!(st_c_inv, 200);
    assert_eq!(c_inv_val["payload"]["output"]["matched"].as_array().unwrap().len(), 1);

    // Child cannot read parent-only workspace files
    let (st_c_task, c_task_val) = rpc(
        &client,
        &bound_c.addr,
        &bound_c.token,
        IpcMethod::ProposeTask,
        json!({ "objective": "Warehouse B check", "steps": ["check"] }),
    )
    .await;
    assert_eq!(st_c_task, 200);
    let c_tid = c_task_val["payload"]["task"]["task_id"].as_str().unwrap().to_string();
    assert_eq!(
        rpc(
            &client,
            &bound_c.addr,
            &bound_c.token,
            IpcMethod::AuthoriseTask,
            json!({
                "task_id": c_tid,
                "grants": [{ "capability": "fs.read", "scope": "*", "reversibility": "reversible" }]
            }),
        )
        .await
        .0,
        200
    );
    let (st_parent_read, _) = rpc(
        &client,
        &bound_c.addr,
        &bound_c.token,
        IpcMethod::RequestTool,
        json!({
            "task_id": c_tid,
            "tool": "fs.read",
            "args": { "path": "../../agent-root-01/workspace/parent_only_ledger.csv" }
        }),
    )
    .await;
    assert_eq!(st_parent_read, 400);

    // 4. Child provisions grandchild (depth=2 <= max_depth=2); grandchild cannot exceed depth 2
    let (st_gc, gc_val) = rpc(
        &client,
        &bound_c.addr,
        &bound_c.token,
        IpcMethod::ApprovePropagation,
        json!({
            "child_agent_id": "agent-wh-c-02",
            "budget_usd": 1.0,
            "max_depth": 2,
            "can_propagate": true,
            "inherited_packages": ["reconcile.key_normaliser"]
        }),
    )
    .await;
    assert_eq!(st_gc, 200);
    assert_eq!(gc_val["payload"]["lineage"]["generation_depth"], 2);
    assert_eq!(gc_val["payload"]["lineage"]["can_propagate"], false);

    // Attempt depth-3 propagation from grandchild -> must be denied (AGT-08)
    let (st_depth3, _) = rpc(
        &client,
        &bound_c.addr,
        &bound_c.token,
        IpcMethod::ApprovePropagation,
        json!({
            "parent_agent_id": "agent-wh-c-02",
            "child_agent_id": "agent-depth3-forbidden",
            "budget_usd": 0.5,
            "max_depth": 2
        }),
    )
    .await;
    assert_eq!(st_depth3, 400);

    // 5. Emergency stop on subtree (AGT-09) halts child and grandchild immediately
    let (st_halt, halt_val) = rpc(
        &client,
        &bound_c.addr,
        &bound_c.token,
        IpcMethod::EmergencyStop,
        json!({ "target_agent_id": "agent-wh-b-01", "recursive": true }),
    )
    .await;
    assert_eq!(st_halt, 200);
    let terminated = halt_val["payload"]["terminated"].as_array().unwrap();
    assert!(terminated.iter().any(|v| v == "agent-wh-b-01"));
    assert!(terminated.iter().any(|v| v == "agent-wh-c-02"));

    // Subsequent call to terminated child is denied fail-closed
    let (st_after_halt, _) =
        rpc(&client, &bound_c.addr, &bound_c.token, IpcMethod::GetBrainStatus, json!({})).await;
    assert_eq!(st_after_halt, 400);

    h_c.abort();
    let _ = std::fs::remove_dir_all(&temp_base);
}
