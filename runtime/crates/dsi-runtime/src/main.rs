use dsi_runtime::capability::keychain::CredentialStore;
use dsi_runtime::daemon::DaemonState;
use dsi_runtime::ipc::start_ipc_server;
use std::path::PathBuf;
use std::sync::Arc;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let repo_root = std::env::var("DSI_REPO_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|_| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
    let spec_dir = std::env::var("DSI_SPEC_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| repo_root.join("specifications"));
    let data_dir = std::env::var("DSI_DATA_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| repo_root.join("agent-dsi-data"));
    let bind_addr =
        std::env::var("DSI_BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:47100".to_string());
    let agent_id = std::env::var("DSI_AGENT_ID").unwrap_or_else(|_| "agent-root-01".to_string());

    let state = match DaemonState::bootstrap_agent(
        repo_root,
        spec_dir,
        data_dir,
        CredentialStore::from_env(),
        &agent_id,
    ) {
        Ok(s) => Arc::new(s),
        Err(err) => {
            tracing::error!(error = %err, "Failed to bootstrap Agent-DSI daemon");
            std::process::exit(1);
        }
    };

    let (bound, _handle) = match start_ipc_server(Arc::clone(&state), &bind_addr).await {
        Ok(res) => res,
        Err(err) => {
            tracing::error!(error = %err, "Failed to start IPC server");
            std::process::exit(1);
        }
    };

    let (status, _, _) = state.current_status().expect("status");
    tracing::info!(
        addr = %bound.addr,
        brain_readiness = ?status.brain_readiness,
        dna_files = status.dna_files_verified,
        "Agent-DSI daemon listening"
    );

    let tick_state = Arc::clone(&state);
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(std::time::Duration::from_secs(15));
        loop {
            interval.tick().await;
            let now = dsi_runtime::envelope::now_ms();
            if let Ok(store) = tick_state.store.lock() {
                let _ = dsi_runtime::envelope::scheduler::tick_schedules(
                    &store,
                    &tick_state.agent_id,
                    now,
                    None,
                );
            }
        }
    });

    let _ = tokio::signal::ctrl_c().await;
    tracing::info!("Shutting down Agent-DSI daemon");
}
