use dsi_core::ipc::{IpcEnvelope, IpcKind, IpcMethod};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::process::{Child, Command};

#[derive(Debug, Clone)]
pub struct WorkerConfig {
    pub python_bin: String,
    pub intelligence_dir: PathBuf,
    pub spec_dir: PathBuf,
    pub workspace_dir: PathBuf,
}

/// Invoke the isolated Python worker on demand with a scrubbed environment (`env_clear`).
/// Note: The worker never receives Keychain keys, SQLite DB handles, or daemon bearer tokens.
pub async fn run_worker_step(
    cfg: &WorkerConfig,
    method: IpcMethod,
    payload: Value,
) -> Result<Value, String> {
    let mut cmd = Command::new(&cfg.python_bin);
    cmd.arg("-m")
        .arg("agent_dsi.worker")
        .arg("--stdio")
        .env_clear()
        .env("PATH", "/opt/homebrew/bin:/usr/local/bin:/usr/bin:/bin")
        .env("PYTHONPATH", &cfg.intelligence_dir)
        .env("DSI_SPEC_DIR", &cfg.spec_dir)
        .current_dir(&cfg.workspace_dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true);

    let mut child: Child = cmd
        .spawn()
        .map_err(|e| format!("failed to spawn python worker: {e}"))?;

    let req = IpcEnvelope {
        protocol_version: 1,
        message_id: uuid::Uuid::new_v4().to_string(),
        correlation_id: None,
        agent_id: Some("agent-root-01".to_string()),
        task_id: None,
        timestamp_ms: None,
        kind: IpcKind::Request,
        method: Some(method),
        timeout_ms: Some(15_000),
        payload,
        error: None,
        event_id: None,
    };

    if let Some(mut stdin) = child.stdin.take() {
        let line = serde_json::to_string(&req).map_err(|e| e.to_string())?;
        stdin
            .write_all(format!("{line}\n").as_bytes())
            .await
            .map_err(|e| format!("worker stdin write error: {e}"))?;
        stdin.shutdown().await.map_err(|e| e.to_string())?;
    }

    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| "missing worker stdout".to_string())?;
    let mut reader = BufReader::new(stdout).lines();
    let response_line = reader
        .next_line()
        .await
        .map_err(|e| format!("worker stdout read error: {e}"))?
        .ok_or_else(|| "worker exited without response".to_string())?;

    let status = child.wait().await.map_err(|e| e.to_string())?;
    if !status.success() {
        return Err(format!("worker exited with status {status}"));
    }

    let env: IpcEnvelope = serde_json::from_str(&response_line)
        .map_err(|e| format!("invalid worker response JSON: {e}"))?;
    if let Some(err) = env.error {
        return Err(format!("{:?}: {}", err.code, err.message));
    }
    Ok(env.payload)
}

pub fn default_python_bin(repo_root: &Path) -> String {
    let venv_py = repo_root.join(".venv/bin/python3");
    if venv_py.exists() {
        return venv_py.to_string_lossy().to_string();
    }
    "python3".to_string()
}
