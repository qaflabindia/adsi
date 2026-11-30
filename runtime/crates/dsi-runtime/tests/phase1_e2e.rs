use dsi_core::ipc::{IpcEnvelope, IpcKind, IpcMethod};
use dsi_runtime::capability::keychain::CredentialStore;
use dsi_runtime::daemon::DaemonState;
use dsi_runtime::governance::audit::redact_secrets;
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

async fn rpc(client: &reqwest::Client, addr: &str, token: &str, method: IpcMethod, payload: Value) -> (u16, Value) {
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
async fn phase1_brain_gate_ipc_auth_chat_secret_isolation_and_restart_recovery() {
    let root = repo_root();
    let temp_base = std::env::temp_dir().join(format!("agent-dsi-p1-{}", uuid::Uuid::new_v4()));
    let data_dir = temp_base.join("data");
    let vault_dir = temp_base.join("keychain");
    let spec_dir = root.join("specifications");

    let keychain = CredentialStore::for_test_dir(&vault_dir);
    let state = Arc::new(
        DaemonState::bootstrap(root.clone(), spec_dir.clone(), data_dir.clone(), keychain.clone())
            .expect("bootstrap"),
    );
    let (bound, server_handle) = start_ipc_server(Arc::clone(&state), "127.0.0.1:0")
        .await
        .expect("bind ipc");
    let client = reqwest::Client::new();

    // 1. Unauthorized IPC peer rejected
    let (unauth_code, _) = rpc(&client, &bound.addr, "wrong-token", IpcMethod::GetBrainStatus, json!({})).await;
    assert_eq!(unauth_code, 401);

    // 2. Dormant mode blocks chat, transmutation, and transfiguration
    let (st, val) = rpc(&client, &bound.addr, &bound.token, IpcMethod::GetBrainStatus, json!({})).await;
    assert_eq!(st, 200);
    assert_eq!(val["payload"]["status"]["brain_readiness"], "dormant_no_brain");
    assert_eq!(val["payload"]["status"]["dna_files_verified"], 9);

    let (st_transmute, _) = rpc(&client, &bound.addr, &bound.token, IpcMethod::ProposeSkill, json!({})).await;
    assert_eq!(st_transmute, 400);
    let (st_transfig, _) = rpc(&client, &bound.addr, &bound.token, IpcMethod::RenderView, json!({})).await;
    assert_eq!(st_transfig, 400);

    // 3. Configure brain (LLM API key stored strictly in Keychain/vault)
    let test_secret = "sk-secret-phase1-do-not-leak";
    let (st_cfg, cfg_val) = rpc(
        &client,
        &bound.addr,
        &bound.token,
        IpcMethod::ConfigureBrain,
        json!({
            "provider": "mock_echo",
            "model": "mock-seed-1",
            "api_key": test_secret
        }),
    )
    .await;
    assert_eq!(st_cfg, 200);
    assert_eq!(cfg_val["payload"]["status"]["brain_readiness"], "brain_acquired");
    assert_eq!(cfg_val["payload"]["status"]["transmutation_unlocked"], true);
    assert_eq!(cfg_val["payload"]["status"]["transfiguration_unlocked"], true);

    // 4. Environment discovery + live chat through isolated Python worker + Rust broker
    let (st_disc, disc_val) = rpc(&client, &bound.addr, &bound.token, IpcMethod::DiscoverEnvironment, json!({})).await;
    assert_eq!(st_disc, 200);
    assert_eq!(disc_val["payload"]["worker_discovery"]["brain_ready"], true);

    let (st_chat, chat_val) = rpc(
        &client,
        &bound.addr,
        &bound.token,
        IpcMethod::SubmitMessage,
        json!({ "conversation_id": "conv-default", "content": "Hello Digital Seed" }),
    )
    .await;
    assert_eq!(st_chat, 200);
    let reply_text = chat_val["payload"]["message"]["content"].as_str().unwrap();
    assert!(reply_text.contains("Hello Digital Seed"));
    assert!(!reply_text.contains(test_secret));

    // 5. Verify secret never leaked to SQLite state or events
    let db_bytes = std::fs::read(data_dir.join("instances/agent-root-01/state.sqlite")).unwrap();
    let db_lossy = String::from_utf8_lossy(&db_bytes);
    assert!(!db_lossy.contains(test_secret));
    assert_eq!(
        redact_secrets(&format!("err with {test_secret}"), &[test_secret]),
        "err with [REDACTED]"
    );

    // 6. Restart daemon over the same data_dir and verify history + brain + audit chain survive
    server_handle.abort();
    drop(state);

    let state2 = Arc::new(
        DaemonState::bootstrap(root, spec_dir, data_dir.clone(), keychain).expect("restart bootstrap"),
    );
    let (bound2, server_handle2) = start_ipc_server(Arc::clone(&state2), "127.0.0.1:0")
        .await
        .expect("rebind ipc");

    let (st2, val2) = rpc(&client, &bound2.addr, &bound2.token, IpcMethod::GetBrainStatus, json!({})).await;
    assert_eq!(st2, 200);
    assert_eq!(val2["payload"]["status"]["brain_readiness"], "brain_acquired");
    assert!(val2["payload"]["audit_entries_verified"].as_u64().unwrap() >= 3);

    let (st_hist, hist_val) = rpc(
        &client,
        &bound2.addr,
        &bound2.token,
        IpcMethod::GetTask,
        json!({ "conversation_id": "conv-default" }),
    )
    .await;
    assert_eq!(st_hist, 200);
    assert_eq!(hist_val["payload"]["messages"].as_array().unwrap().len(), 2);

    // 7. Emergency stop (AGT-09) blocks subsequent chat
    let (st_stop, _) = rpc(&client, &bound2.addr, &bound2.token, IpcMethod::EmergencyStop, json!({})).await;
    assert_eq!(st_stop, 200);
    let (st_blocked, _) = rpc(
        &client,
        &bound2.addr,
        &bound2.token,
        IpcMethod::SubmitMessage,
        json!({ "conversation_id": "conv-default", "content": "After stop" }),
    )
    .await;
    assert_eq!(st_blocked, 400);

    server_handle2.abort();
    let _ = std::fs::remove_dir_all(&temp_base);
}
