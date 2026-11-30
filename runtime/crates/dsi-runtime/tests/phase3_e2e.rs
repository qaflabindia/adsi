use dsi_core::ipc::{IpcEnvelope, IpcKind, IpcMethod};
use dsi_runtime::capability::keychain::CredentialStore;
use dsi_runtime::daemon::DaemonState;
use dsi_runtime::envelope::now_ms;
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
async fn phase3_crash_recovery_scheduler_memory_revoke_and_backup_restore() {
    let root = repo_root();
    let temp_base = std::env::temp_dir().join(format!("agent-dsi-p3-{}", uuid::Uuid::new_v4()));
    let data_dir = temp_base.join("data");
    let vault_dir = temp_base.join("keychain");
    let spec_dir = root.join("specifications");

    let keychain = CredentialStore::for_test_dir(&vault_dir);
    let state1 = Arc::new(
        DaemonState::bootstrap(root.clone(), spec_dir.clone(), data_dir.clone(), keychain.clone())
            .expect("bootstrap"),
    );
    let (bound1, h1) = start_ipc_server(Arc::clone(&state1), "127.0.0.1:0")
        .await
        .expect("bind");
    let client = reqwest::Client::new();

    // 1. Start task and leave an in_flight action attempt before simulated crash
    let (st_p, p_val) = rpc(
        &client,
        &bound1.addr,
        &bound1.token,
        IpcMethod::ProposeTask,
        json!({ "objective": "Simulate mid-task crash", "steps": ["step 1"] }),
    )
    .await;
    assert_eq!(st_p, 200);
    let task_id = p_val["payload"]["task"]["task_id"].as_str().unwrap().to_string();

    let (st_a, a_val) = rpc(
        &client,
        &bound1.addr,
        &bound1.token,
        IpcMethod::AuthoriseTask,
        json!({
            "task_id": task_id,
            "grants": [{ "capability": "calc.eval", "scope": "*", "reversibility": "reversible" }]
        }),
    )
    .await;
    assert_eq!(st_a, 200);
    let grant_id = a_val["payload"]["grants"][0]["grant_id"]
        .as_str()
        .unwrap()
        .to_string();

    // Verify grant works, then revoke it mid-flight
    let (st_c1, _) = rpc(
        &client,
        &bound1.addr,
        &bound1.token,
        IpcMethod::RequestTool,
        json!({ "task_id": task_id, "tool": "calc.eval", "args": { "expression": "2+2" } }),
    )
    .await;
    assert_eq!(st_c1, 200);

    let (st_rev, _) = rpc(
        &client,
        &bound1.addr,
        &bound1.token,
        IpcMethod::RevokeGrant,
        json!({ "grant_id": grant_id }),
    )
    .await;
    assert_eq!(st_rev, 200);

    let (st_c2, _) = rpc(
        &client,
        &bound1.addr,
        &bound1.token,
        IpcMethod::RequestTool,
        json!({ "task_id": task_id, "tool": "calc.eval", "args": { "expression": "3+3" } }),
    )
    .await;
    assert_eq!(st_c2, 400);

    // Record an in_flight action attempt to simulate crash right before completion
    {
        let store = state1.store.lock().unwrap();
        store
            .record_action_attempt(
                "attempt-inflight-1",
                &task_id,
                "net.fetch",
                "{}",
                "allowed",
                "in_flight",
                None,
                now_ms(),
            )
            .unwrap();
    }

    // Simulated daemon crash & restart
    h1.abort();
    drop(state1);

    let state2 = Arc::new(
        DaemonState::bootstrap(root, spec_dir, data_dir.clone(), keychain).expect("restart"),
    );
    let (bound2, h2) = start_ipc_server(Arc::clone(&state2), "127.0.0.1:0")
        .await
        .expect("rebind");

    // Task must now be in `reconciling` state (not running or blindly retried)
    let (st_gt, gt_val) = rpc(
        &client,
        &bound2.addr,
        &bound2.token,
        IpcMethod::GetTask,
        json!({ "task_id": task_id }),
    )
    .await;
    assert_eq!(st_gt, 200);
    assert_eq!(gt_val["payload"]["task"]["state"], "reconciling");

    let (st_rec, rec_val) = rpc(
        &client,
        &bound2.addr,
        &bound2.token,
        IpcMethod::ReconcileTask,
        json!({ "task_id": task_id, "resolution": "complete", "note": "verified manually" }),
    )
    .await;
    assert_eq!(st_rec, 200);
    assert_eq!(rec_val["payload"]["task"]["state"], "completed");

    // 2. Scheduler: on-time reminder vs missed offline reminder
    let base_t = 1_764_500_000_000i64;
    let (_, s1) = rpc(
        &client,
        &bound2.addr,
        &bound2.token,
        IpcMethod::ManageSchedule,
        json!({ "action": "create", "label": "On-time check", "next_run_ms": base_t }),
    )
    .await;
    let (_, s2) = rpc(
        &client,
        &bound2.addr,
        &bound2.token,
        IpcMethod::ManageSchedule,
        json!({ "action": "create", "label": "Missed offline check", "next_run_ms": base_t - 500_000 }),
    )
    .await;
    assert!(s1["payload"]["schedule"]["schedule_id"].is_string());
    assert!(s2["payload"]["schedule"]["schedule_id"].is_string());

    let (st_tick, tick_val) = rpc(
        &client,
        &bound2.addr,
        &bound2.token,
        IpcMethod::ManageSchedule,
        json!({ "action": "tick", "now_ms": base_t + 5_000, "grace_ms": 60_000 }),
    )
    .await;
    assert_eq!(st_tick, 200);
    assert_eq!(tick_val["payload"]["report"]["fired"].as_array().unwrap().len(), 1);
    assert_eq!(tick_val["payload"]["report"]["missed"].as_array().unwrap().len(), 1);
    assert_eq!(tick_val["payload"]["report"]["missed"][0]["status"], "missed");

    // 3. Reflection + Memory inspect / correct / delete with disclosure
    let (st_refl, refl_val) = rpc(
        &client,
        &bound2.addr,
        &bound2.token,
        IpcMethod::Reflect,
        json!({}),
    )
    .await;
    assert_eq!(st_refl, 200);
    assert!(!refl_val["payload"]["stored_hypotheses"].as_array().unwrap().is_empty());

    let (st_add, add_val) = rpc(
        &client,
        &bound2.addr,
        &bound2.token,
        IpcMethod::ManageMemory,
        json!({ "action": "add", "content": "Warehouse A uses prefix WH-", "epistemic_label": "observation" }),
    )
    .await;
    assert_eq!(st_add, 200);
    let mem_id = add_val["payload"]["memory"]["memory_id"].as_str().unwrap().to_string();

    let (st_corr, corr_val) = rpc(
        &client,
        &bound2.addr,
        &bound2.token,
        IpcMethod::ManageMemory,
        json!({ "action": "correct", "memory_id": mem_id, "content": "Warehouse A uses prefix WHA-" }),
    )
    .await;
    assert_eq!(st_corr, 200);
    assert_eq!(corr_val["payload"]["memory"]["corrected_from_id"], mem_id);
    let corrected_id = corr_val["payload"]["memory"]["memory_id"]
        .as_str()
        .unwrap()
        .to_string();

    // 4. Backup snapshot + Export + Delete + Restore
    let (st_bak, bak_val) = rpc(
        &client,
        &bound2.addr,
        &bound2.token,
        IpcMethod::ExportData,
        json!({ "action": "backup" }),
    )
    .await;
    assert_eq!(st_bak, 200);
    let backup_dir = bak_val["payload"]["backup_dir"].as_str().unwrap().to_string();

    let (st_exp, exp_val) = rpc(
        &client,
        &bound2.addr,
        &bound2.token,
        IpcMethod::ExportData,
        json!({ "action": "export" }),
    )
    .await;
    assert_eq!(st_exp, 200);
    assert!(std::path::Path::new(exp_val["payload"]["export_path"].as_str().unwrap()).exists());

    // Delete memory record and check disclosure
    let (st_del, del_val) = rpc(
        &client,
        &bound2.addr,
        &bound2.token,
        IpcMethod::ManageMemory,
        json!({ "action": "delete", "memory_id": corrected_id }),
    )
    .await;
    assert_eq!(st_del, 200);
    assert!(del_val["payload"]["backup_disclosure"]
        .as_str()
        .unwrap()
        .contains("backup"));

    // Restore from backup and confirm corrected memory record returns
    let (st_res, _) = rpc(
        &client,
        &bound2.addr,
        &bound2.token,
        IpcMethod::ExportData,
        json!({ "action": "restore", "backup_dir": backup_dir }),
    )
    .await;
    assert_eq!(st_res, 200);

    let (st_mem_list, mem_list) = rpc(
        &client,
        &bound2.addr,
        &bound2.token,
        IpcMethod::ManageMemory,
        json!({ "action": "list" }),
    )
    .await;
    assert_eq!(st_mem_list, 200);
    assert!(mem_list["payload"]["records"]
        .as_array()
        .unwrap()
        .iter()
        .any(|r| r["memory_id"] == corrected_id));

    h2.abort();
    let _ = std::fs::remove_dir_all(&temp_base);
}
