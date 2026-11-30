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
async fn phase4_declarative_transfiguration_authority_and_rejection() {
    let root = repo_root();
    let temp_base = std::env::temp_dir().join(format!("agent-dsi-p4-{}", uuid::Uuid::new_v4()));
    let data_dir = temp_base.join("data");
    let vault_dir = temp_base.join("keychain");

    let keychain = CredentialStore::for_test_dir(&vault_dir);
    let state = Arc::new(
        DaemonState::bootstrap(root.clone(), root.join("specifications"), data_dir.clone(), keychain)
            .expect("bootstrap"),
    );
    let (bound, handle) = start_ipc_server(Arc::clone(&state), "127.0.0.1:0")
        .await
        .expect("bind");
    let client = reqwest::Client::new();

    // 1. Transfiguration must remain locked until brain API key is acquired
    let (st_locked, _) = rpc(
        &client,
        &bound.addr,
        &bound.token,
        IpcMethod::RenderView,
        json!({ "intent": "inventory_exceptions", "task_id": "task-inv-1" }),
    )
    .await;
    assert_eq!(st_locked, 400);

    // Acquire brain
    let (st_cfg, _) = rpc(
        &client,
        &bound.addr,
        &bound.token,
        IpcMethod::ConfigureBrain,
        json!({ "provider": "mock_echo", "model": "mock-1", "api_key": "sk-p4-key" }),
    )
    .await;
    assert_eq!(st_cfg, 200);

    // 2. Render two distinct declarative forms for the same task without UI rebuild
    let (st_v1, v1) = rpc(
        &client,
        &bound.addr,
        &bound.token,
        IpcMethod::RenderView,
        json!({ "intent": "parameter_form", "task_id": "task-inv-1" }),
    )
    .await;
    assert_eq!(st_v1, 200);
    assert_eq!(v1["payload"]["view"]["spec"]["view_id"], "task-inv-1-params");

    let (st_v2, v2) = rpc(
        &client,
        &bound.addr,
        &bound.token,
        IpcMethod::RenderView,
        json!({
            "intent": "inventory_exceptions",
            "task_id": "task-inv-1",
            "data": {
                "rows": [["SKU-101", "WHB-0101", "Servo Valve", "0.94"]]
            }
        }),
    )
    .await;
    assert_eq!(st_v2, 200);
    let view_id = v2["payload"]["view"]["spec"]["view_id"]
        .as_str()
        .unwrap()
        .to_string();
    assert_eq!(view_id, "task-inv-1-exceptions");
    assert!(data_dir
        .join("instances/agent-root-01/interfaces/task-inv-1-exceptions.v1.json")
        .exists());

    // 3. Read-only role can inspect the view, but every mutation is DENIED
    let (st_get, get_val) = rpc(
        &client,
        &bound.addr,
        &bound.token,
        IpcMethod::RenderView,
        json!({ "action": "get", "view_id": view_id }),
    )
    .await;
    assert_eq!(st_get, 200);
    assert_eq!(get_val["payload"]["view"]["title"], "Resolve Inventory Exceptions");

    let (st_ro_mut, ro_val) = rpc(
        &client,
        &bound.addr,
        &bound.token,
        IpcMethod::SubmitViewAction,
        json!({
            "view_id": view_id,
            "action_id": "accept_pair",
            "values": { "selected_pair": "SKU-101" },
            "actor_role": "read_only"
        }),
    )
    .await;
    assert_eq!(st_ro_mut, 400);
    assert_eq!(ro_val["error"]["code"], "PERMISSION_DENIED");

    // 4. Owner resolves exception and contracts back to compact mode
    let (st_own, own_val) = rpc(
        &client,
        &bound.addr,
        &bound.token,
        IpcMethod::SubmitViewAction,
        json!({
            "view_id": view_id,
            "action_id": "accept_pair",
            "values": { "selected_pair": "SKU-101" },
            "actor_role": "owner"
        }),
    )
    .await;
    assert_eq!(st_own, 200);
    assert_eq!(own_val["payload"]["decision"]["decision_status"], "accepted");

    let (st_con, con_val) = rpc(
        &client,
        &bound.addr,
        &bound.token,
        IpcMethod::SubmitViewAction,
        json!({
            "view_id": view_id,
            "action_id": "contract_ui",
            "values": {},
            "actor_role": "owner"
        }),
    )
    .await;
    assert_eq!(st_con, 200);
    assert_eq!(con_val["payload"]["contracted"], true);

    // Verify decision history records both denied read_only attempt and accepted owner resolution
    let (st_hist, hist_val) = rpc(
        &client,
        &bound.addr,
        &bound.token,
        IpcMethod::RenderView,
        json!({ "action": "get", "view_id": view_id }),
    )
    .await;
    assert_eq!(st_hist, 200);
    let decisions = hist_val["payload"]["decisions"].as_array().unwrap();
    assert_eq!(decisions.len(), 3);
    assert_eq!(decisions[0]["decision_status"], "denied");
    assert_eq!(decisions[1]["decision_status"], "accepted");

    // 5. Reject XSS, unknown component types, and unregistered operations
    let (st_xss, _) = rpc(
        &client,
        &bound.addr,
        &bound.token,
        IpcMethod::RenderView,
        json!({
            "spec": {
                "schema_version": 1,
                "view_id": "bad-xss",
                "task_id": "task-inv-1",
                "kind": "focused_tool",
                "title": "Evil",
                "components": [{ "id": "c1", "type": "text", "data": "<script>alert(1)</script>" }],
                "actions": []
            }
        }),
    )
    .await;
    assert_eq!(st_xss, 400);

    let (st_unreg, _) = rpc(
        &client,
        &bound.addr,
        &bound.token,
        IpcMethod::RenderView,
        json!({
            "spec": {
                "schema_version": 1,
                "view_id": "bad-op",
                "task_id": "task-inv-1",
                "kind": "focused_tool",
                "title": "Privilege Escalation",
                "components": [{ "id": "c1", "type": "text", "data": "ok" }],
                "actions": [{ "id": "a1", "operation": "shell.exec", "label": "Run" }]
            }
        }),
    )
    .await;
    assert_eq!(st_unreg, 400);

    handle.abort();
    let _ = std::fs::remove_dir_all(&temp_base);
}
