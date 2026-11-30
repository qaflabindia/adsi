#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use serde::Serialize;
use std::path::PathBuf;

#[derive(Serialize)]
struct DaemonConnection {
    addr: String,
    token: String,
}

#[tauri::command]
fn read_daemon_connection() -> Option<DaemonConnection> {
    let data_dir = std::env::var("DSI_DATA_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("agent-dsi-data"));
    let addr = std::fs::read_to_string(data_dir.join("daemon.addr")).ok()?;
    let token = std::fs::read_to_string(data_dir.join("daemon.token")).ok()?;
    Some(DaemonConnection {
        addr: addr.trim().to_string(),
        token: token.trim().to_string(),
    })
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![read_daemon_connection])
        .run(tauri::generate_context!())
        .expect("error while running Agent-DSI compact UI");
}
