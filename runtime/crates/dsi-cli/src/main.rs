use dsi_core::ipc::{IpcEnvelope, IpcKind, IpcMethod};
use dsi_runtime::envelope::germinate;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().collect();
    let cmd = args.get(1).map(String::as_str).unwrap_or("status");

    let spec_dir = std::env::var("DSI_SPEC_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("specifications"));
    let data_dir = std::env::var("DSI_DATA_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("agent-dsi-data"));

    match cmd {
        "germinate" => match germinate(&spec_dir, &data_dir, false) {
            Ok((status, _dna, profile)) => {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&json!({
                        "status": status,
                        "architecture": profile
                    }))
                    .unwrap()
                );
            }
            Err(err) => fail(&format!("germination error: {err}")),
        },
        "status" => {
            if let Ok(resp) = call_daemon(&data_dir, IpcMethod::GetBrainStatus, json!({})).await {
                println!("{}", serde_json::to_string_pretty(&resp).unwrap());
                return;
            }
            match germinate(&spec_dir, &data_dir, false) {
                Ok((status, _dna, profile)) => {
                    println!(
                        "{}",
                        serde_json::to_string_pretty(&json!({
                            "daemon": "offline",
                            "status": status,
                            "architecture": profile
                        }))
                        .unwrap()
                    );
                }
                Err(err) => fail(&format!("status error: {err}")),
            }
        }
        "configure-brain" => {
            let provider = flag_val(&args, "--provider").unwrap_or_else(|| "gemini".into());
            let model = flag_val(&args, "--model").unwrap_or_else(|| "gemini-2.5-flash".into());
            let api_key = flag_val(&args, "--api-key")
                .unwrap_or_else(|| fail("missing --api-key <key>"));
            let endpoint = flag_val(&args, "--endpoint");
            let payload = json!({
                "provider": provider,
                "model": model,
                "api_key": api_key,
                "endpoint": endpoint
            });
            match call_daemon(&data_dir, IpcMethod::ConfigureBrain, payload).await {
                Ok(resp) => println!("{}", serde_json::to_string_pretty(&resp).unwrap()),
                Err(err) => fail(&err),
            }
        }
        "chat" => {
            let msg = args.get(2).cloned().unwrap_or_else(|| fail("usage: dsi-cli chat <message>"));
            match call_daemon(
                &data_dir,
                IpcMethod::SubmitMessage,
                json!({ "conversation_id": "conv-default", "content": msg }),
            )
            .await
            {
                Ok(resp) => println!("{}", serde_json::to_string_pretty(&resp).unwrap()),
                Err(err) => fail(&err),
            }
        }
        "history" => {
            match call_daemon(
                &data_dir,
                IpcMethod::GetTask,
                json!({ "conversation_id": "conv-default" }),
            )
            .await
            {
                Ok(resp) => println!("{}", serde_json::to_string_pretty(&resp).unwrap()),
                Err(err) => fail(&err),
            }
        }
        "tasks" => match call_daemon(&data_dir, IpcMethod::ListTasks, json!({})).await {
            Ok(resp) => println!("{}", serde_json::to_string_pretty(&resp).unwrap()),
            Err(err) => fail(&err),
        },
        "propose" => {
            let objective = args.get(2).cloned().unwrap_or_else(|| fail("usage: dsi-cli propose <objective>"));
            match call_daemon(&data_dir, IpcMethod::ProposeTask, json!({ "objective": objective })).await {
                Ok(resp) => println!("{}", serde_json::to_string_pretty(&resp).unwrap()),
                Err(err) => fail(&err),
            }
        }
        "approve" => {
            let id = args.get(2).cloned().unwrap_or_else(|| fail("usage: dsi-cli approve <approval_id>"));
            match call_daemon(&data_dir, IpcMethod::ApproveAction, json!({ "approval_id": id })).await {
                Ok(resp) => println!("{}", serde_json::to_string_pretty(&resp).unwrap()),
                Err(err) => fail(&err),
            }
        }
        "deny" => {
            let id = args.get(2).cloned().unwrap_or_else(|| fail("usage: dsi-cli deny <approval_id>"));
            match call_daemon(&data_dir, IpcMethod::DenyAction, json!({ "approval_id": id })).await {
                Ok(resp) => println!("{}", serde_json::to_string_pretty(&resp).unwrap()),
                Err(err) => fail(&err),
            }
        }
        "artefacts" => match call_daemon(&data_dir, IpcMethod::GetArtefact, json!({})).await {
            Ok(resp) => println!("{}", serde_json::to_string_pretty(&resp).unwrap()),
            Err(err) => fail(&err),
        },
        "reconcile" => {
            let tid = args.get(2).cloned().unwrap_or_else(|| fail("usage: dsi-cli reconcile <task_id> <complete|retry|cancel>"));
            let res = args.get(3).cloned().unwrap_or_else(|| "complete".to_string());
            match call_daemon(&data_dir, IpcMethod::ReconcileTask, json!({ "task_id": tid, "resolution": res })).await {
                Ok(resp) => println!("{}", serde_json::to_string_pretty(&resp).unwrap()),
                Err(err) => fail(&err),
            }
        }
        "backup" => match call_daemon(&data_dir, IpcMethod::ExportData, json!({ "action": "backup" })).await {
            Ok(resp) => println!("{}", serde_json::to_string_pretty(&resp).unwrap()),
            Err(err) => fail(&err),
        },
        "restore" => {
            let dir = args.get(2).cloned().unwrap_or_else(|| fail("usage: dsi-cli restore <backup_dir>"));
            match call_daemon(&data_dir, IpcMethod::ExportData, json!({ "action": "restore", "backup_dir": dir })).await {
                Ok(resp) => println!("{}", serde_json::to_string_pretty(&resp).unwrap()),
                Err(err) => fail(&err),
            }
        }
        "export" => match call_daemon(&data_dir, IpcMethod::ExportData, json!({ "action": "export" })).await {
            Ok(resp) => println!("{}", serde_json::to_string_pretty(&resp).unwrap()),
            Err(err) => fail(&err),
        },
        "reflect" => match call_daemon(&data_dir, IpcMethod::Reflect, json!({})).await {
            Ok(resp) => println!("{}", serde_json::to_string_pretty(&resp).unwrap()),
            Err(err) => fail(&err),
        },
        "render-view" => {
            let intent = args.get(2).cloned().unwrap_or_else(|| "inventory_exceptions".to_string());
            let task_id = args.get(3).cloned().unwrap_or_else(|| "task-ui".to_string());
            match call_daemon(
                &data_dir,
                IpcMethod::RenderView,
                json!({ "intent": intent, "task_id": task_id }),
            )
            .await
            {
                Ok(resp) => println!("{}", serde_json::to_string_pretty(&resp).unwrap()),
                Err(err) => fail(&err),
            }
        }
        "views" => {
            match call_daemon(&data_dir, IpcMethod::RenderView, json!({ "action": "list" })).await {
                Ok(resp) => println!("{}", serde_json::to_string_pretty(&resp).unwrap()),
                Err(err) => fail(&err),
            }
        }
        "skills" => match call_daemon(&data_dir, IpcMethod::ListSkills, json!({ "check_sandbox": true })).await {
            Ok(resp) => println!("{}", serde_json::to_string_pretty(&resp).unwrap()),
            Err(err) => fail(&err),
        },
        "propose-skill" => {
            let objective = args.get(2).cloned().unwrap_or_else(|| fail("usage: dsi-cli propose-skill <objective>"));
            match call_daemon(&data_dir, IpcMethod::ProposeSkill, json!({ "objective": objective })).await {
                Ok(resp) => println!("{}", serde_json::to_string_pretty(&resp).unwrap()),
                Err(err) => fail(&err),
            }
        }
        "evaluate-skill" => {
            let pid = args.get(2).cloned().unwrap_or_else(|| fail("usage: dsi-cli evaluate-skill <package_id> <version> <suite_id>"));
            let ver = args.get(3).cloned().unwrap_or_else(|| "0.1.0".into());
            let suite = args.get(4).cloned().unwrap_or_else(|| "inventory_reconciliation_v1".into());
            match call_daemon(&data_dir, IpcMethod::EvaluateSkill, json!({ "package_id": pid, "version": ver, "suite_id": suite })).await {
                Ok(resp) => println!("{}", serde_json::to_string_pretty(&resp).unwrap()),
                Err(err) => fail(&err),
            }
        }
        "promote-skill" => {
            let pid = args.get(2).cloned().unwrap_or_else(|| fail("usage: dsi-cli promote-skill <package_id> <version>"));
            let ver = args.get(3).cloned().unwrap_or_else(|| "0.1.0".into());
            match call_daemon(&data_dir, IpcMethod::PromoteSkill, json!({ "package_id": pid, "version": ver })).await {
                Ok(resp) => println!("{}", serde_json::to_string_pretty(&resp).unwrap()),
                Err(err) => fail(&err),
            }
        }
        "rollback-skill" => {
            let pid = args.get(2).cloned().unwrap_or_else(|| fail("usage: dsi-cli rollback-skill <package_id>"));
            match call_daemon(&data_dir, IpcMethod::RollbackSkill, json!({ "package_id": pid })).await {
                Ok(resp) => println!("{}", serde_json::to_string_pretty(&resp).unwrap()),
                Err(err) => fail(&err),
            }
        }
        "instances" => match call_daemon(&data_dir, IpcMethod::ListInstances, json!({})).await {
            Ok(resp) => println!("{}", serde_json::to_string_pretty(&resp).unwrap()),
            Err(err) => fail(&err),
        },
        "propagate" => {
            let child = args.get(2).cloned().unwrap_or_else(|| fail("usage: dsi-cli propagate <child_agent_id> [budget_usd]"));
            let budget: f64 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(2.0);
            match call_daemon(
                &data_dir,
                IpcMethod::ApprovePropagation,
                json!({ "child_agent_id": child, "budget_usd": budget, "can_propagate": true }),
            )
            .await
            {
                Ok(resp) => println!("{}", serde_json::to_string_pretty(&resp).unwrap()),
                Err(err) => fail(&err),
            }
        }
        "halt" => {
            let target = args.get(2).cloned();
            match call_daemon(
                &data_dir,
                IpcMethod::EmergencyStop,
                json!({ "target_agent_id": target, "recursive": true }),
            )
            .await
            {
                Ok(resp) => println!("{}", serde_json::to_string_pretty(&resp).unwrap()),
                Err(err) => fail(&err),
            }
        }
        "stop" => match call_daemon(&data_dir, IpcMethod::EmergencyStop, json!({})).await {
            Ok(resp) => println!("{}", serde_json::to_string_pretty(&resp).unwrap()),
            Err(err) => fail(&err),
        },
        _ => {
            eprintln!("Usage: dsi-cli [germinate|status|configure-brain|chat|history|tasks|propose|approve|deny|artefacts|reconcile|backup|restore|export|reflect|render-view|views|stop]");
            std::process::exit(2);
        }
    }
}

async fn call_daemon(data_dir: &Path, method: IpcMethod, payload: Value) -> Result<Value, String> {
    let addr = std::fs::read_to_string(data_dir.join("daemon.addr"))
        .map_err(|e| format!("daemon not running (daemon.addr): {e}"))?;
    let token = std::fs::read_to_string(data_dir.join("daemon.token"))
        .map_err(|e| format!("daemon token missing: {e}"))?;

    let env = IpcEnvelope {
        protocol_version: 1,
        message_id: uuid::Uuid::new_v4().to_string(),
        correlation_id: None,
        agent_id: Some("agent-root-01".to_string()),
        task_id: None,
        timestamp_ms: None,
        kind: IpcKind::Request,
        method: Some(method),
        timeout_ms: Some(90_000),
        payload,
        error: None,
        event_id: None,
    };

    let client = reqwest::Client::new();
    let res = client
        .post(format!("http://{}/rpc", addr.trim()))
        .bearer_auth(token.trim())
        .json(&env)
        .send()
        .await
        .map_err(|e| format!("daemon RPC error: {e}"))?;
    let val: Value = res.json().await.map_err(|e| e.to_string())?;
    if let Some(err) = val.get("error").filter(|v| !v.is_null()) {
        return Err(format!("daemon error: {err}"));
    }
    Ok(val["payload"].clone())
}

fn flag_val(args: &[String], flag: &str) -> Option<String> {
    args.windows(2).find(|w| w[0] == flag).map(|w| w[1].clone())
}

fn fail(msg: &str) -> ! {
    eprintln!("{msg}");
    std::process::exit(1);
}
