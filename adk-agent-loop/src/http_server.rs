use crate::bigquery::{
    TelemetryIngestRequest, TelemetryStore, flush_spool_to_bigquery, normalize_row,
};
use crate::config::LoopConfig;
use crate::{build_mock_model, resolve_model_from_env, run_agent_turn};
use serde::Deserialize;
use serde_json::{Value, json};
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::Mutex;

const MAX_REQUEST_BYTES: usize = 256 * 1024;

pub struct AppState {
    pub cfg: LoopConfig,
    pub store: Mutex<TelemetryStore>,
}

#[derive(Debug, Deserialize)]
struct AgentTurnRequest {
    prompt: String,
    user_id: Option<String>,
    #[serde(default)]
    mock: bool,
}

fn allowed_cors_origin(origin: Option<&str>) -> Option<&str> {
    let o = origin?.trim();
    if matches!(
        o,
        "https://ailogic-74fae.web.app"
            | "https://ailogic-74fae.firebaseapp.com"
            | "https://aristotele.vaked.dev"
            | "https://8b-is.github.io"
    ) {
        return Some(o);
    }
    if o.starts_with("http://127.0.0.1:")
        || o == "http://127.0.0.1"
        || o.starts_with("http://localhost:")
        || o == "http://localhost"
    {
        return Some(o);
    }
    None
}

fn build_http_response(status: u16, origin: Option<&str>, body: &str) -> Vec<u8> {
    let reason = match status {
        200 => "OK",
        204 => "No Content",
        400 => "Bad Request",
        404 => "Not Found",
        413 => "Payload Too Large",
        500 => "Internal Server Error",
        503 => "Service Unavailable",
        _ => "OK",
    };
    let mut head = format!(
        "HTTP/1.1 {status} {reason}\r\nContent-Type: application/json; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\nAccess-Control-Allow-Methods: GET, POST, OPTIONS\r\nAccess-Control-Allow-Headers: Content-Type, Authorization\r\n",
        body.len()
    );
    if let Some(orig) = allowed_cors_origin(origin) {
        head.push_str(&format!(
            "Access-Control-Allow-Origin: {orig}\r\nVary: Origin\r\n"
        ));
    }
    head.push_str("\r\n");
    let mut bytes = head.into_bytes();
    bytes.extend_from_slice(body.as_bytes());
    bytes
}

struct ParsedHttp {
    method: String,
    path: String,
    origin: Option<String>,
    body: Vec<u8>,
}

async fn read_http_request(stream: &mut TcpStream) -> anyhow::Result<Option<ParsedHttp>> {
    let mut buf = Vec::with_capacity(2048);
    let mut tmp = [0u8; 2048];
    let header_end = loop {
        let n = stream.read(&mut tmp).await?;
        if n == 0 {
            return Ok(None);
        }
        buf.extend_from_slice(&tmp[..n]);
        if buf.len() > MAX_REQUEST_BYTES {
            anyhow::bail!("payload too large");
        }
        if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            break pos;
        }
    };

    let head_str = String::from_utf8_lossy(&buf[..header_end]).to_string();
    let mut lines = head_str.split("\r\n");
    let req_line = lines.next().unwrap_or("");
    let mut parts = req_line.split_whitespace();
    let method = parts.next().unwrap_or("GET").to_ascii_uppercase();
    let target = parts.next().unwrap_or("/");
    let path = target.split('?').next().unwrap_or("/").to_string();

    let mut origin = None;
    let mut content_length: usize = 0;
    for line in lines {
        if let Some((k, v)) = line.split_once(':') {
            let k_trim = k.trim();
            let v_trim = v.trim();
            if k_trim.eq_ignore_ascii_case("origin") {
                origin = Some(v_trim.to_string());
            } else if k_trim.eq_ignore_ascii_case("content-length") {
                content_length = v_trim.parse::<usize>().unwrap_or(0);
            }
        }
    }

    if content_length > MAX_REQUEST_BYTES {
        anyhow::bail!("payload too large");
    }

    let body_start = header_end + 4;
    while buf.len() < body_start + content_length {
        let n = stream.read(&mut tmp).await?;
        if n == 0 {
            break;
        }
        buf.extend_from_slice(&tmp[..n]);
        if buf.len() > MAX_REQUEST_BYTES {
            anyhow::bail!("payload too large");
        }
    }
    let body_end = (body_start + content_length).min(buf.len());
    Ok(Some(ParsedHttp {
        method,
        path,
        origin,
        body: buf[body_start..body_end].to_vec(),
    }))
}

async fn route_request(state: Arc<AppState>, req: ParsedHttp) -> (u16, Value) {
    if req.method == "OPTIONS" {
        return (204, json!({}));
    }

    match (req.method.as_str(), req.path.as_str()) {
        ("GET", "/health") => {
            let st = state.store.lock().await;
            let sum = st.summary();
            (
                200,
                json!({
                    "ok": true,
                    "service": "aristotele-adk-loop",
                    "version": env!("CARGO_PKG_VERSION"),
                    "environment": state.cfg.app_env.as_str(),
                    "project_id": state.cfg.firebase_project_id,
                    "bigquery_table": sum.bq_table,
                    "cloud_log_name": sum.cloud_log_name,
                    "provider": state.cfg.provider.as_str(),
                    "model": state.cfg.model,
                    "spooled_events": sum.spooled_events,
                }),
            )
        }
        ("GET", "/v1/savings") => {
            let st = state.store.lock().await;
            let sum = st.summary();
            let recent = st.recent_events(25);
            let cmd = format!(
                "bq load --project_id={} --source_format=NEWLINE_DELIMITED_JSON {}:{}.agent_events {}",
                state.cfg.firebase_project_id,
                state.cfg.firebase_project_id,
                state.cfg.bigquery_dataset,
                st.spool_path.display()
            );
            (
                200,
                json!({
                    "ok": true,
                    "summary": sum,
                    "recent_events": recent,
                    "bq_load_cmd": cmd,
                }),
            )
        }
        ("POST", "/v1/telemetry") => {
            let parsed: TelemetryIngestRequest = match serde_json::from_slice(&req.body) {
                Ok(v) => v,
                Err(e) => {
                    return (
                        400,
                        json!({ "ok": false, "error": format!("invalid JSON: {e}") }),
                    );
                }
            };
            let row = normalize_row(&state.cfg, parsed);
            let event_id = row.event_id.clone();
            let mut st = state.store.lock().await;
            match st.record_event(row) {
                Ok(summary) => (
                    200,
                    json!({
                        "ok": true,
                        "event_id": event_id,
                        "summary": summary,
                    }),
                ),
                Err(e) => (
                    500,
                    json!({ "ok": false, "error": format!("telemetry spool failed: {e}") }),
                ),
            }
        }
        ("POST", "/v1/agent/turn") => {
            let parsed: AgentTurnRequest = match serde_json::from_slice(&req.body) {
                Ok(v) => v,
                Err(e) => {
                    return (
                        400,
                        json!({ "ok": false, "error": format!("invalid JSON: {e}") }),
                    );
                }
            };
            let prompt = parsed.prompt.trim().to_string();
            if prompt.is_empty() {
                return (400, json!({ "ok": false, "error": "prompt cannot be empty" }));
            }
            let user_id = parsed
                .user_id
                .filter(|s| !s.trim().is_empty())
                .unwrap_or_else(|| "cloudrun-user".to_string());
            let t0 = Instant::now();
            let (reply, used_mock, used_model) = if parsed.mock {
                let m = build_mock_model(&format!(
                    "ADK-Rust mock response for: {}",
                    prompt.chars().take(120).collect::<String>()
                ));
                match run_agent_turn(&state.cfg, m, &user_id, &prompt).await {
                    Ok(r) => (r, true, "aristotele-mock".to_string()),
                    Err(e) => {
                        return (
                            500,
                            json!({ "ok": false, "error": format!("mock turn failed: {e}") }),
                        );
                    }
                }
            } else {
                match resolve_model_from_env(&state.cfg) {
                    Ok(model) => match run_agent_turn(&state.cfg, model, &user_id, &prompt).await {
                        Ok(r) => (r, false, state.cfg.model.clone()),
                        Err(e) => {
                            return (
                                500,
                                json!({ "ok": false, "error": format!("agent turn failed: {e}") }),
                            );
                        }
                    },
                    Err(reason) => {
                        let m = build_mock_model(&format!(
                            "ADK-Rust service online (mock fallback because {reason}). Prompt received: {}",
                            prompt.chars().take(100).collect::<String>()
                        ));
                        match run_agent_turn(&state.cfg, m, &user_id, &prompt).await {
                            Ok(r) => (r, true, "aristotele-mock-fallback".to_string()),
                            Err(e) => {
                                return (
                                    500,
                                    json!({ "ok": false, "error": format!("fallback turn failed: {e}") }),
                                );
                            }
                        }
                    }
                }
            };
            let latency_ms = (t0.elapsed().as_secs_f64() * 1000.0 * 100.0).round() / 100.0;
            let row = normalize_row(
                &state.cfg,
                TelemetryIngestRequest {
                    event_id: None,
                    recorded_at: None,
                    environment: Some(state.cfg.app_env.as_str().to_string()),
                    user_uid: Some(user_id),
                    session_id: None,
                    agent_name: Some("aristotele-adk-loop".to_string()),
                    provider: Some(if used_mock {
                        "adk-mock".to_string()
                    } else {
                        state.cfg.provider.as_str().to_string()
                    }),
                    model: Some(used_model.clone()),
                    inference_source: Some(if used_mock {
                        "on_device_mock".to_string()
                    } else {
                        "adk_cloud_run".to_string()
                    }),
                    latency_ms: Some(latency_ms),
                    status: Some("ok".to_string()),
                    metadata: Some(json!({ "mock_fallback": used_mock })),
                },
            );
            let event_id = row.event_id.clone();
            let mut st = state.store.lock().await;
            let _ = st.record_event(row);
            (
                200,
                json!({
                    "ok": true,
                    "reply": reply,
                    "latency_ms": latency_ms,
                    "provider": if used_mock { "adk-mock" } else { state.cfg.provider.as_str() },
                    "model": used_model,
                    "mock_fallback": used_mock,
                    "event_id": event_id,
                }),
            )
        }
        ("POST", "/v1/bigquery/flush") => {
            let mut st = state.store.lock().await;
            let proj = st.cfg.firebase_project_id.clone();
            let ds = st.cfg.bigquery_dataset.clone();
            let spool = st.spool_path.clone();
            match flush_spool_to_bigquery(&proj, &ds, &spool) {
                Ok(detail) => {
                    let _ = fs::write(&spool, b"");
                    st.reset_spool_counter();
                    (
                        200,
                        json!({
                            "ok": true,
                            "table": format!("{proj}.{ds}.agent_events"),
                            "detail": detail,
                        }),
                    )
                }
                Err(e) => (
                    503,
                    json!({
                        "ok": false,
                        "table": format!("{proj}.{ds}.agent_events"),
                        "error": e.to_string(),
                    }),
                ),
            }
        }
        _ => (404, json!({ "ok": false, "error": "not found" })),
    }
}

async fn handle_conn(mut stream: TcpStream, state: Arc<AppState>) {
    let req = match read_http_request(&mut stream).await {
        Ok(Some(r)) => r,
        Ok(None) => return,
        Err(_) => {
            let resp = build_http_response(413, None, r#"{"ok":false,"error":"request too large"}"#);
            let _ = stream.write_all(&resp).await;
            return;
        }
    };
    let origin = req.origin.clone();
    let (status, val) = route_request(state, req).await;
    let body = if status == 204 {
        String::new()
    } else {
        serde_json::to_string(&val).unwrap_or_else(|_| "{}".to_string())
    };
    let resp = build_http_response(status, origin.as_deref(), &body);
    let _ = stream.write_all(&resp).await;
}

pub async fn serve_listener(listener: TcpListener, state: Arc<AppState>) -> anyhow::Result<()> {
    loop {
        let (stream, _) = listener.accept().await?;
        let st = Arc::clone(&state);
        tokio::spawn(async move {
            handle_conn(stream, st).await;
        });
    }
}

pub async fn serve_http(cfg: LoopConfig, port: u16, spool_path: PathBuf) -> anyhow::Result<()> {
    let addr = format!("0.0.0.0:{port}");
    let listener = TcpListener::bind(&addr).await?;
    eprintln!(
        "{}",
        json!({
            "severity": "INFO",
            "component": "aristotele-adk-loop",
            "event": "http_listen",
            "addr": addr,
            "environment": cfg.app_env.as_str(),
            "bigquery_table": format!("{}.{}.agent_events", cfg.firebase_project_id, cfg.bigquery_dataset),
            "spool_path": spool_path.display().to_string(),
        })
    );
    let state = Arc::new(AppState {
        cfg: cfg.clone(),
        store: Mutex::new(TelemetryStore::new(cfg, spool_path)),
    });
    serve_listener(listener, state).await
}
