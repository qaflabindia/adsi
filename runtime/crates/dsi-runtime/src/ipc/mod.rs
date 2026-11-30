use crate::daemon::DaemonState;
use dsi_core::ipc::{ErrorCode, IpcEnvelope, IpcError, IpcKind};
use serde_json::json;
use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};

const MAX_BODY_BYTES: usize = 262_144;

#[derive(Debug, Clone)]
pub struct BoundServer {
    pub addr: String,
    pub token: String,
}

/// Generate a high-entropy bearer token and persist `daemon.token` and `daemon.addr` with `0600` perms.
pub async fn start_ipc_server(
    state: Arc<DaemonState>,
    bind_addr: &str,
) -> Result<(BoundServer, tokio::task::JoinHandle<()>), String> {
    let listener = TcpListener::bind(bind_addr)
        .await
        .map_err(|e| format!("failed to bind {bind_addr}: {e}"))?;
    let local_addr = listener.local_addr().map_err(|e| e.to_string())?.to_string();
    let token = format!("{}{}", uuid::Uuid::new_v4().simple(), uuid::Uuid::new_v4().simple());

    write_owner_only(&state.data_dir.join("daemon.addr"), &local_addr)?;
    write_owner_only(&state.data_dir.join("daemon.token"), &token)?;

    let bound = BoundServer {
        addr: local_addr,
        token: token.clone(),
    };
    let handle = tokio::spawn(async move {
        loop {
            match listener.accept().await {
                Ok((stream, _)) => {
                    let st = Arc::clone(&state);
                    let tok = token.clone();
                    tokio::spawn(async move {
                        let _ = handle_connection(stream, st, &tok).await;
                    });
                }
                Err(_) => break,
            }
        }
    });

    Ok((bound, handle))
}

fn write_owner_only(path: &Path, content: &str) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    std::fs::write(path, content).map_err(|e| e.to_string())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

async fn handle_connection(
    mut stream: TcpStream,
    state: Arc<DaemonState>,
    expected_token: &str,
) -> Result<(), std::io::Error> {
    let (reader_half, mut writer_half) = stream.split();
    let mut reader = BufReader::new(reader_half);
    let mut request_line = String::new();
    if reader.read_line(&mut request_line).await? == 0 {
        return Ok(());
    }
    let parts: Vec<&str> = request_line.trim_end().split_whitespace().collect();
    if parts.len() < 2 {
        return write_json(&mut writer_half, 400, "http://127.0.0.1", json!({"error": "bad request"})).await;
    }
    let http_method = parts[0];
    let target = parts[1];

    let mut headers = HashMap::new();
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line).await? == 0 {
            break;
        }
        let trimmed = line.trim();
        if trimmed.is_empty() {
            break;
        }
        if let Some((k, v)) = trimmed.split_once(':') {
            headers.insert(k.trim().to_ascii_lowercase(), v.trim().to_string());
        }
    }

    let origin = headers.get("origin").map(String::as_str).unwrap_or("");
    let cors_origin = if is_allowed_local_origin(origin) {
        origin
    } else {
        "http://127.0.0.1"
    };

    if http_method == "OPTIONS" {
        let resp = format!(
            "HTTP/1.1 204 No Content\r\nAccess-Control-Allow-Origin: {cors_origin}\r\nAccess-Control-Allow-Headers: Authorization, Content-Type\r\nAccess-Control-Allow-Methods: GET, POST, OPTIONS\r\nContent-Length: 0\r\n\r\n"
        );
        return writer_half.write_all(resp.as_bytes()).await;
    }

    let (path, query) = target.split_once('?').unwrap_or((target, ""));
    if http_method == "GET"
        && (path == "/" || path == "/index.html" || path.starts_with("/assets/"))
        && let Some(ui_root) = state.ui_dir.as_deref()
        && try_serve_ui_asset(&mut writer_half, ui_root, path).await?
    {
        return Ok(());
    }

    let bearer = headers
        .get("authorization")
        .and_then(|v| v.strip_prefix("Bearer "))
        .map(str::trim)
        .or_else(|| extract_query_param(query, "token"));

    if !bearer.is_some_and(|t| constant_time_eq(t.as_bytes(), expected_token.as_bytes())) {
        let err = IpcEnvelope {
            protocol_version: 1,
            message_id: uuid::Uuid::new_v4().to_string(),
            correlation_id: None,
            agent_id: None,
            task_id: None,
            timestamp_ms: None,
            kind: IpcKind::Error,
            method: None,
            timeout_ms: None,
            payload: json!({}),
            error: Some(IpcError {
                code: ErrorCode::UnauthorizedPeer,
                message: "missing or invalid bearer token".into(),
                retryable: false,
            }),
            event_id: None,
        };
        return write_json(&mut writer_half, 401, cors_origin, serde_json::to_value(err).unwrap()).await;
    }

    if http_method == "POST" && path == "/rpc" {
        let content_len: usize = headers
            .get("content-length")
            .and_then(|v| v.parse().ok())
            .unwrap_or(0);
        if content_len > MAX_BODY_BYTES {
            return write_json(
                &mut writer_half,
                413,
                cors_origin,
                json!({ "error": { "code": "PAYLOAD_TOO_LARGE", "message": "payload exceeds 256 KiB", "retryable": false } }),
            )
            .await;
        }
        let mut body = vec![0u8; content_len];
        reader.read_exact(&mut body).await?;
        let env: IpcEnvelope = match serde_json::from_slice(&body) {
            Ok(e) => e,
            Err(e) => {
                return write_json(
                    &mut writer_half,
                    400,
                    cors_origin,
                    json!({ "error": { "code": "INVALID_SCHEMA", "message": e.to_string(), "retryable": false } }),
                )
                .await;
            }
        };
        let resp_env = state.handle_envelope(env).await;
        let status = if resp_env.error.is_some() { 400 } else { 200 };
        return write_json(&mut writer_half, status, cors_origin, serde_json::to_value(resp_env).unwrap()).await;
    }

    if http_method == "GET" && path == "/events" {
        let since: i64 = extract_query_param(query, "since_event_id")
            .and_then(|s| s.parse().ok())
            .unwrap_or(0);
        let head = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nAccess-Control-Allow-Origin: {cors_origin}\r\nCache-Control: no-cache\r\nConnection: keep-alive\r\n\r\n"
        );
        writer_half.write_all(head.as_bytes()).await?;

        let replay = state
            .store
            .lock()
            .ok()
            .and_then(|s| s.list_events_since(since).ok())
            .unwrap_or_default();
        let mut last_id = since;
        for ev in replay {
            last_id = ev.event_id;
            let frame = format!("id: {}\nevent: {}\ndata: {}\n\n", ev.event_id, ev.event_type, ev.payload_json);
            writer_half.write_all(frame.as_bytes()).await?;
        }
        writer_half.flush().await?;

        let mut rx = state.event_tx.subscribe();
        while let Ok(ev) = rx.recv().await {
            if ev.event_id <= last_id {
                continue;
            }
            last_id = ev.event_id;
            let frame = format!("id: {}\nevent: {}\ndata: {}\n\n", ev.event_id, ev.event_type, ev.payload_json);
            if writer_half.write_all(frame.as_bytes()).await.is_err() {
                break;
            }
            let _ = writer_half.flush().await;
        }
        return Ok(());
    }

    write_json(&mut writer_half, 404, cors_origin, json!({ "error": "not found" })).await
}

async fn write_json(
    writer: &mut tokio::net::tcp::WriteHalf<'_>,
    status: u16,
    cors_origin: &str,
    val: serde_json::Value,
) -> Result<(), std::io::Error> {
    let body = serde_json::to_vec(&val).unwrap_or_else(|_| b"{}".to_vec());
    let reason = match status {
        200 => "OK",
        400 => "Bad Request",
        401 => "Unauthorized",
        404 => "Not Found",
        413 => "Payload Too Large",
        _ => "Error",
    };
    let head = format!(
        "HTTP/1.1 {status} {reason}\r\nContent-Type: application/json\r\nAccess-Control-Allow-Origin: {cors_origin}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    writer.write_all(head.as_bytes()).await?;
    writer.write_all(&body).await?;
    writer.flush().await
}

fn extract_query_param<'a>(query: &'a str, key: &str) -> Option<&'a str> {
    for pair in query.split('&') {
        if let Some((k, v)) = pair.split_once('=')
            && k == key
        {
            return Some(v);
        }
    }
    None
}

fn is_allowed_local_origin(origin: &str) -> bool {
    origin.starts_with("http://127.0.0.1")
        || origin.starts_with("http://localhost")
        || origin.starts_with("tauri://localhost")
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

async fn try_serve_ui_asset(
    writer: &mut tokio::net::tcp::WriteHalf<'_>,
    ui_root: &Path,
    req_path: &str,
) -> Result<bool, std::io::Error> {
    let rel = if req_path == "/" || req_path == "/index.html" {
        "index.html"
    } else {
        req_path.trim_start_matches('/')
    };
    if rel.contains("..") || rel.contains('\\') {
        return Ok(false);
    }
    let Ok(canon_root) = ui_root.canonicalize() else {
        return Ok(false);
    };
    let Ok(canon_file) = canon_root.join(rel).canonicalize() else {
        return Ok(false);
    };
    if !canon_file.starts_with(&canon_root) || !canon_file.is_file() {
        return Ok(false);
    }
    let bytes = std::fs::read(&canon_file)?;
    let mime = if rel.ends_with(".html") {
        "text/html; charset=utf-8"
    } else if rel.ends_with(".js") {
        "application/javascript; charset=utf-8"
    } else if rel.ends_with(".css") {
        "text/css; charset=utf-8"
    } else if rel.ends_with(".map") || rel.ends_with(".json") {
        "application/json; charset=utf-8"
    } else if rel.ends_with(".svg") {
        "image/svg+xml"
    } else {
        "application/octet-stream"
    };
    let head = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: {mime}\r\nCache-Control: no-cache\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        bytes.len()
    );
    writer.write_all(head.as_bytes()).await?;
    writer.write_all(&bytes).await?;
    writer.flush().await?;
    Ok(true)
}
