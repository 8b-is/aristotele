//! OS-agnostic HTTP/1.1 daemon exposing OpenAI (`/v1/chat/completions`, `/v1/models`),
//! MCP (`/mcp`), `SPHIST/1` (`/v1/sphist`), and Engram (`/v1/engram`) routes.

use crate::ecosystem::probe_ecosystem;
use crate::http::{HttpRequest, HttpResponse, format_openai_sse_chunks, read_http_request};
use crate::json::JsonValue;
use crate::mcp::handle_mcp_request;
use crate::providers::detect_available_providers;
use crate::runtime::{AristoteleRuntime, epoch_secs, hex_encode};
use aristotele_spherepop::CapabilityRung;
use std::io;
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{self, JoinHandle};
use std::time::Duration;

/// Handle to a background HTTP server started with [`spawn_http_server`].
pub struct ServerHandle {
    pub addr: SocketAddr,
    stop: Arc<AtomicBool>,
    join: Option<JoinHandle<()>>,
}

impl ServerHandle {
    pub fn stop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        // Poke the listener once so blocking accept wakes promptly if non-blocking poll didn't catch yet.
        let _ = TcpStream::connect(self.addr);
        if let Some(j) = self.join.take() {
            let _ = j.join();
        }
    }
}

impl Drop for ServerHandle {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Spawn a background multi-threaded AyeFire HTTP server (ideal for integration tests & embedding).
pub fn spawn_http_server(
    runtime: Arc<AristoteleRuntime>,
    bind_addr: &str,
) -> io::Result<ServerHandle> {
    let listener = TcpListener::bind(bind_addr)?;
    listener.set_nonblocking(true)?;
    let addr = listener.local_addr()?;
    let stop = Arc::new(AtomicBool::new(false));
    let stop_flag = Arc::clone(&stop);

    let join = thread::spawn(move || {
        accept_loop(listener, runtime, &stop_flag);
    });

    Ok(ServerHandle {
        addr,
        stop,
        join: Some(join),
    })
}

/// Block the current thread serving AyeFire HTTP endpoints until process termination.
pub fn serve_http(runtime: Arc<AristoteleRuntime>, bind_addr: &str) -> io::Result<()> {
    let listener = TcpListener::bind(bind_addr)?;
    listener.set_nonblocking(true)?;
    let never = AtomicBool::new(false);
    accept_loop(listener, runtime, &never);
    Ok(())
}

fn accept_loop(listener: TcpListener, runtime: Arc<AristoteleRuntime>, stop: &AtomicBool) {
    while !stop.load(Ordering::SeqCst) {
        match listener.accept() {
            Ok((mut stream, _)) => {
                if stop.load(Ordering::SeqCst) {
                    break;
                }
                let rt = Arc::clone(&runtime);
                thread::spawn(move || {
                    let _ = stream.set_nonblocking(false);
                    let _ = stream.set_read_timeout(Some(Duration::from_secs(15)));
                    let _ = stream.set_write_timeout(Some(Duration::from_secs(15)));
                    if let Ok(req) = read_http_request(&mut stream) {
                        let resp = route_request(&rt, &req);
                        let _ = resp.write_to_stream(&mut stream);
                    }
                });
            }
            Err(err) if err.kind() == io::ErrorKind::WouldBlock => {
                thread::sleep(Duration::from_millis(10));
            }
            Err(_) => break,
        }
    }
}

/// Dispatch an HTTP request cleanly without network sockets (shared by TCP loop & tests).
pub fn route_request(runtime: &AristoteleRuntime, req: &HttpRequest) -> HttpResponse {
    if req.method.eq_ignore_ascii_case("OPTIONS") {
        return HttpResponse::empty(204);
    }

    match (req.method.as_str(), req.path.as_str()) {
        ("GET", "/") => HttpResponse::html(200, CONSOLE_HTML),
        ("GET", "/health") => {
            let hw = AristoteleRuntime::hardware_profile();
            let sum = runtime.sphist_summary();
            let (events, head) = match sum {
                Ok(s) => (s.events as i64, hex_encode(&s.audit_head)),
                Err(_) => (0, String::new()),
            };
            HttpResponse::json(
                200,
                &JsonValue::obj(vec![
                    ("status", JsonValue::Str("ok".to_string())),
                    ("assistant", JsonValue::Str("aristotele".to_string())),
                    ("version", JsonValue::Str(env!("CARGO_PKG_VERSION").to_string())),
                    ("os", JsonValue::Str(hw.os.to_string())),
                    ("arch", JsonValue::Str(hw.arch.to_string())),
                    ("cpu_isa", JsonValue::Str(hw.cpu_isa.to_string())),
                    ("gpu_backend", JsonValue::Str(hw.gpu_backend.to_string())),
                    ("metal_active", JsonValue::Bool(hw.metal_active)),
                    ("memory_ready", JsonValue::Bool(runtime.has_memory_store())),
                    ("sphist_events", JsonValue::Int(events)),
                    ("audit_head", JsonValue::Str(head)),
                    ("engrams", JsonValue::Int(runtime.engram_count() as i64)),
                ]),
            )
        }
        ("GET", "/v1/models") => HttpResponse::json(
            200,
            &JsonValue::obj(vec![
                ("object", JsonValue::Str("list".to_string())),
                (
                    "data",
                    JsonValue::Arr(vec![
                        JsonValue::obj(vec![
                            ("id", JsonValue::Str("aristotele-beehive".to_string())),
                            ("object", JsonValue::Str("model".to_string())),
                            ("owned_by", JsonValue::Str("8b-is".to_string())),
                        ]),
                        JsonValue::obj(vec![
                            ("id", JsonValue::Str("kolibry-pack5".to_string())),
                            ("object", JsonValue::Str("model".to_string())),
                            ("owned_by", JsonValue::Str("8b-is".to_string())),
                        ]),
                    ]),
                ),
            ]),
        ),
        ("POST", "/v1/chat/completions") => handle_openai_chat(runtime, &req.body),
        ("POST", "/v1/messages") => handle_anthropic_messages(runtime, &req.body),
        ("POST", "/mcp") => handle_http_mcp(runtime, &req.body),
        ("GET", "/.well-known/agent.json") => handle_a2a_agent_card(runtime),
        ("POST", "/a2a") => handle_a2a_task(runtime, &req.body),
        ("POST", "/v1/webhook") => handle_webhook(runtime, &req.body),
        ("GET", "/v1/providers") => handle_providers_list(),
        ("GET", "/v1/ecosystem") => handle_ecosystem_list(),
        ("GET", "/v1/memory") => handle_memory_get(runtime),
        ("POST", "/v1/memory") => handle_memory_post(runtime, &req.body),
        ("GET", "/v1/sphist") => match runtime.sphist_summary() {
            Ok(sum) => HttpResponse::json(
                200,
                &JsonValue::obj(vec![
                    ("events", JsonValue::Int(sum.events as i64)),
                    ("committed_ops", JsonValue::Int(sum.committed_ops as i64)),
                    ("refused_ops", JsonValue::Int(sum.refused_ops as i64)),
                    ("collapse_count", JsonValue::Int(sum.collapse_count as i64)),
                    (
                        "origin_zero_collapses",
                        JsonValue::Int(sum.origin_zero_collapses as i64),
                    ),
                    ("audit_head", JsonValue::Str(hex_encode(&sum.audit_head))),
                    (
                        "world_state_hash",
                        JsonValue::Str(hex_encode(&sum.world_state_hash)),
                    ),
                ]),
            ),
            Err(e) => error_json(500, &e),
        },
        ("GET", "/v1/engram") => HttpResponse::json(
            200,
            &JsonValue::obj(vec![
                ("count", JsonValue::Int(runtime.engram_count() as i64)),
                ("entries", runtime.list_engrams_json()),
            ]),
        ),
        ("POST", "/v1/engram") => handle_engram_promote(runtime, &req.body),
        _ => error_json(404, "unknown endpoint"),
    }
}

fn handle_openai_chat(runtime: &AristoteleRuntime, body: &[u8]) -> HttpResponse {
    let raw = match std::str::from_utf8(body) {
        Ok(s) => s,
        Err(_) => return error_json(400, "request body must be UTF-8 JSON"),
    };
    let parsed = match JsonValue::parse(raw) {
        Ok(v) => v,
        Err(e) => return error_json(400, &format!("invalid JSON: {e}")),
    };

    let model = parsed
        .get("model")
        .and_then(|m| m.as_str())
        .unwrap_or("aristotele-beehive");
    let stream = parsed
        .get("stream")
        .and_then(|s| s.as_bool())
        .unwrap_or(false);
    let requested_rung = parsed
        .get("rung")
        .and_then(|r| r.as_u64())
        .and_then(|v| CapabilityRung::from_u8(v as u8));

    let prompt = extract_prompt_from_messages(&parsed).unwrap_or_default();
    if prompt.is_empty() {
        return error_json(400, "missing non-empty messages[].content or prompt");
    }

    match runtime.handle_chat(&prompt, requested_rung) {
        Ok(turn) => {
            let now = epoch_secs();
            let comp_id = format!("chatcmpl-{}", hex_encode(&turn.frame.witness_seal[..8]));
            let mut resp = if stream {
                HttpResponse::sse(format_openai_sse_chunks(&comp_id, model, now, &turn.reply))
            } else {
                let payload = JsonValue::obj(vec![
                    ("id", JsonValue::Str(comp_id)),
                    ("object", JsonValue::Str("chat.completion".to_string())),
                    ("created", JsonValue::Int(now as i64)),
                    ("model", JsonValue::Str(model.to_string())),
                    (
                        "choices",
                        JsonValue::Arr(vec![JsonValue::obj(vec![
                            ("index", JsonValue::Int(0)),
                            (
                                "message",
                                JsonValue::obj(vec![
                                    ("role", JsonValue::Str("assistant".to_string())),
                                    ("content", JsonValue::Str(turn.reply)),
                                ]),
                            ),
                            ("finish_reason", JsonValue::Str("stop".to_string())),
                        ])]),
                    ),
                    (
                        "aristotele",
                        JsonValue::obj(vec![
                            ("engram_hit", JsonValue::Bool(turn.engram_hit)),
                            ("winning_band", JsonValue::Str(turn.winning_band.to_string())),
                            ("worker_mask", JsonValue::Int(turn.worker_mask as i64)),
                            ("latency_us", JsonValue::Int(turn.latency_us as i64)),
                            ("audit_head", JsonValue::Str(hex_encode(&turn.audit_head))),
                            (
                                "world_state_hash",
                                JsonValue::Str(hex_encode(&turn.world_state_hash)),
                            ),
                            (
                                "witness_seal",
                                JsonValue::Str(hex_encode(&turn.frame.witness_seal)),
                            ),
                        ]),
                    ),
                ]);
                HttpResponse::json(200, &payload)
            };
            resp = resp
                .with_header("X-Aristotele-Sphist-Head", hex_encode(&turn.audit_head))
                .with_header(
                    "X-Aristotele-Witness",
                    hex_encode(&turn.frame.witness_seal),
                );
            resp
        }
        Err(e) => error_json(500, &e),
    }
}

fn extract_prompt_from_messages(parsed: &JsonValue) -> Option<String> {
    if let Some(messages) = parsed.get("messages").and_then(|m| m.as_array()) {
        // Pick the last user message if present, else concatenate contents.
        for msg in messages.iter().rev() {
            let role = msg.get("role").and_then(|r| r.as_str()).unwrap_or("");
            if role == "user"
                && let Some(content) = msg.get("content").and_then(|c| c.as_str())
            {
                return Some(content.to_string());
            }
        }
        if let Some(last) = messages.last()
            && let Some(content) = last.get("content").and_then(|c| c.as_str())
        {
            return Some(content.to_string());
        }
    }
    parsed
        .get("prompt")
        .and_then(|p| p.as_str())
        .map(|s| s.to_string())
}

fn handle_http_mcp(runtime: &AristoteleRuntime, body: &[u8]) -> HttpResponse {
    let raw = match std::str::from_utf8(body) {
        Ok(s) => s,
        Err(_) => return error_json(400, "MCP request must be UTF-8 JSON"),
    };
    let parsed = match JsonValue::parse(raw) {
        Ok(v) => v,
        Err(e) => return error_json(400, &format!("invalid MCP JSON: {e}")),
    };
    match handle_mcp_request(runtime, &parsed) {
        Some(resp) => HttpResponse::json(200, &resp),
        None => HttpResponse::empty(204),
    }
}

fn handle_engram_promote(runtime: &AristoteleRuntime, body: &[u8]) -> HttpResponse {
    let raw = match std::str::from_utf8(body) {
        Ok(s) => s,
        Err(_) => return error_json(400, "body must be UTF-8 JSON"),
    };
    let parsed = match JsonValue::parse(raw) {
        Ok(v) => v,
        Err(e) => return error_json(400, &format!("invalid JSON: {e}")),
    };
    let Some(prompt) = parsed.get("prompt").and_then(|v| v.as_str()) else {
        return error_json(400, "missing 'prompt'");
    };
    let Some(response) = parsed.get("response").and_then(|v| v.as_str()) else {
        return error_json(400, "missing 'response'");
    };
    let skill = parsed
        .get("skill")
        .and_then(|v| v.as_str())
        .unwrap_or("promoted-engram");

    match runtime.promote_engram(prompt, response, skill) {
        Ok(seal) => HttpResponse::json(
            200,
            &JsonValue::obj(vec![
                ("ok", JsonValue::Bool(true)),
                ("witness_seal", JsonValue::Str(hex_encode(&seal))),
                ("engrams", JsonValue::Int(runtime.engram_count() as i64)),
            ]),
        ),
        Err(e) => error_json(500, &e),
    }
}

fn error_json(status: u16, msg: &str) -> HttpResponse {
    HttpResponse::json(
        status,
        &JsonValue::obj(vec![(
            "error",
            JsonValue::obj(vec![("message", JsonValue::Str(msg.to_string()))]),
        )]),
    )
}

fn handle_anthropic_messages(runtime: &AristoteleRuntime, body: &[u8]) -> HttpResponse {
    let raw = match std::str::from_utf8(body) {
        Ok(s) => s,
        Err(_) => return error_json(400, "request body must be UTF-8 JSON"),
    };
    let parsed = match JsonValue::parse(raw) {
        Ok(v) => v,
        Err(e) => return error_json(400, &format!("invalid JSON: {e}")),
    };
    let model = parsed
        .get("model")
        .and_then(|m| m.as_str())
        .unwrap_or("aristotele-beehive");
    let prompt = extract_prompt_from_messages(&parsed).unwrap_or_default();
    if prompt.is_empty() {
        return error_json(400, "missing non-empty messages[].content");
    }
    match runtime.handle_chat(&prompt, None) {
        Ok(turn) => {
            let msg_id = format!("msg_{}", hex_encode(&turn.frame.witness_seal[..8]));
            HttpResponse::json(
                200,
                &JsonValue::obj(vec![
                    ("id", JsonValue::Str(msg_id)),
                    ("type", JsonValue::Str("message".to_string())),
                    ("role", JsonValue::Str("assistant".to_string())),
                    ("model", JsonValue::Str(model.to_string())),
                    (
                        "content",
                        JsonValue::Arr(vec![JsonValue::obj(vec![
                            ("type", JsonValue::Str("text".to_string())),
                            ("text", JsonValue::Str(turn.reply)),
                        ])]),
                    ),
                    ("stop_reason", JsonValue::Str("end_turn".to_string())),
                    (
                        "usage",
                        JsonValue::obj(vec![
                            ("input_tokens", JsonValue::Int((prompt.len() / 4).max(1) as i64)),
                            ("output_tokens", JsonValue::Int(64)),
                        ]),
                    ),
                ]),
            )
            .with_header("X-Aristotele-Sphist-Head", hex_encode(&turn.audit_head))
            .with_header(
                "X-Aristotele-Witness",
                hex_encode(&turn.frame.witness_seal),
            )
        }
        Err(e) => error_json(500, &e),
    }
}

fn handle_a2a_agent_card(runtime: &AristoteleRuntime) -> HttpResponse {
    let hw = AristoteleRuntime::hardware_profile();
    HttpResponse::json(
        200,
        &JsonValue::obj(vec![
            ("name", JsonValue::Str("Aristotele Sovereign BeeHive".to_string())),
            ("version", JsonValue::Str(env!("CARGO_PKG_VERSION").to_string())),
            (
                "description",
                JsonValue::Str(
                    "OS-agnostic zero-dep Rust Sovereign Assistant powered by kolibry, SPHIST/1 0x62 witnesses, F_TOSS BeeHive routing, and persistent default memory."
                        .to_string(),
                ),
            ),
            (
                "capabilities",
                JsonValue::obj(vec![
                    ("streaming", JsonValue::Bool(true)),
                    ("mcp", JsonValue::Bool(true)),
                    ("openaiCompat", JsonValue::Bool(true)),
                    ("anthropicMessages", JsonValue::Bool(true)),
                    ("sphistWitness", JsonValue::Bool(true)),
                ]),
            ),
            (
                "runtime",
                JsonValue::obj(vec![
                    ("os", JsonValue::Str(hw.os.to_string())),
                    ("arch", JsonValue::Str(hw.arch.to_string())),
                    ("cpuIsa", JsonValue::Str(hw.cpu_isa.to_string())),
                    ("gpuBackend", JsonValue::Str(hw.gpu_backend.to_string())),
                    ("engrams", JsonValue::Int(runtime.engram_count() as i64)),
                ]),
            ),
        ]),
    )
}

fn handle_a2a_task(runtime: &AristoteleRuntime, body: &[u8]) -> HttpResponse {
    let raw = match std::str::from_utf8(body) {
        Ok(s) => s,
        Err(_) => return error_json(400, "A2A payload must be UTF-8 JSON"),
    };
    let parsed = match JsonValue::parse(raw) {
        Ok(v) => v,
        Err(e) => return error_json(400, &format!("invalid A2A JSON: {e}")),
    };
    let rpc_id = parsed.get("id").cloned().unwrap_or(JsonValue::Int(1));
    let prompt = parsed
        .get("params")
        .and_then(|p| p.get("message"))
        .and_then(|m| m.get("parts"))
        .and_then(|ps| ps.as_array())
        .and_then(|arr| arr.first())
        .and_then(|p0| p0.get("text"))
        .and_then(|t| t.as_str())
        .or_else(|| parsed.get("prompt").and_then(|p| p.as_str()))
        .unwrap_or("");
    if prompt.is_empty() {
        return error_json(400, "missing A2A params.message.parts[0].text or prompt");
    }
    match runtime.handle_chat(prompt, None) {
        Ok(turn) => HttpResponse::json(
            200,
            &JsonValue::obj(vec![
                ("jsonrpc", JsonValue::Str("2.0".to_string())),
                ("id", rpc_id),
                (
                    "result",
                    JsonValue::obj(vec![
                        (
                            "id",
                            JsonValue::Str(format!("task_{}", hex_encode(&turn.frame.witness_seal[..8]))),
                        ),
                        (
                            "status",
                            JsonValue::obj(vec![("state", JsonValue::Str("completed".to_string()))]),
                        ),
                        (
                            "artifacts",
                            JsonValue::Arr(vec![JsonValue::obj(vec![(
                                "parts",
                                JsonValue::Arr(vec![JsonValue::obj(vec![
                                    ("type", JsonValue::Str("text".to_string())),
                                    ("text", JsonValue::Str(turn.reply)),
                                ])]),
                            )])]),
                        ),
                        (
                            "witness_seal",
                            JsonValue::Str(hex_encode(&turn.frame.witness_seal)),
                        ),
                    ]),
                ),
            ]),
        ),
        Err(e) => error_json(500, &e),
    }
}

fn handle_webhook(runtime: &AristoteleRuntime, body: &[u8]) -> HttpResponse {
    let raw = match std::str::from_utf8(body) {
        Ok(s) => s,
        Err(_) => return error_json(400, "webhook body must be UTF-8 JSON"),
    };
    let parsed = match JsonValue::parse(raw) {
        Ok(v) => v,
        Err(e) => return error_json(400, &format!("invalid webhook JSON: {e}")),
    };
    let text = parsed
        .get("text")
        .and_then(|v| v.as_str())
        .or_else(|| parsed.get("content").and_then(|v| v.as_str()))
        .or_else(|| {
            parsed
                .get("message")
                .and_then(|m| m.get("text"))
                .and_then(|v| v.as_str())
        })
        .unwrap_or("");
    if text.is_empty() {
        return error_json(400, "missing webhook text/content/message.text");
    }
    match runtime.handle_chat(text, None) {
        Ok(turn) => HttpResponse::json(
            200,
            &JsonValue::obj(vec![
                ("ok", JsonValue::Bool(true)),
                ("reply", JsonValue::Str(turn.reply)),
                ("provider", JsonValue::Str(turn.provider_used)),
                ("audit_head", JsonValue::Str(hex_encode(&turn.audit_head))),
                (
                    "witness_seal",
                    JsonValue::Str(hex_encode(&turn.frame.witness_seal)),
                ),
            ]),
        ),
        Err(e) => error_json(500, &e),
    }
}

fn handle_providers_list() -> HttpResponse {
    let items: Vec<JsonValue> = detect_available_providers()
        .into_iter()
        .map(|p| {
            JsonValue::obj(vec![
                ("id", JsonValue::Str(p.id.to_string())),
                ("name", JsonValue::Str(p.display_name.to_string())),
                ("dialect", JsonValue::Str(p.dialect.to_string())),
                ("base_url", JsonValue::Str(p.base_url.to_string())),
                ("default_model", JsonValue::Str(p.default_model.to_string())),
                ("available", JsonValue::Bool(p.available)),
                ("detail", JsonValue::Str(p.detail)),
            ])
        })
        .collect();
    HttpResponse::json(200, &JsonValue::obj(vec![("providers", JsonValue::Arr(items))]))
}

fn handle_ecosystem_list() -> HttpResponse {
    let items: Vec<JsonValue> = probe_ecosystem()
        .into_iter()
        .map(|e| {
            JsonValue::obj(vec![
                ("name", JsonValue::Str(e.name.to_string())),
                ("repo", JsonValue::Str(e.repo.to_string())),
                ("role", JsonValue::Str(e.role.to_string())),
                ("wire_mode", JsonValue::Str(e.wire_mode.to_string())),
                ("in_process", JsonValue::Bool(e.in_process)),
                (
                    "binary",
                    match e.detected_binary {
                        Some(p) => JsonValue::Str(p.display().to_string()),
                        None => JsonValue::Null,
                    },
                ),
                ("mcp_hint", JsonValue::Str(e.mcp_hint.to_string())),
            ])
        })
        .collect();
    HttpResponse::json(200, &JsonValue::obj(vec![("ecosystem", JsonValue::Arr(items))]))
}

fn handle_memory_get(runtime: &AristoteleRuntime) -> HttpResponse {
    match runtime.read_memory_doc("MEMORY.md") {
        Ok(content) => HttpResponse::json(
            200,
            &JsonValue::obj(vec![
                ("configured", JsonValue::Bool(true)),
                ("doc", JsonValue::Str("MEMORY.md".to_string())),
                ("content", JsonValue::Str(content)),
            ]),
        ),
        Err(_) => HttpResponse::json(
            200,
            &JsonValue::obj(vec![
                ("configured", JsonValue::Bool(false)),
                ("content", JsonValue::Str(String::new())),
            ]),
        ),
    }
}

fn handle_memory_post(runtime: &AristoteleRuntime, body: &[u8]) -> HttpResponse {
    let raw = match std::str::from_utf8(body) {
        Ok(s) => s,
        Err(_) => return error_json(400, "body must be UTF-8 JSON"),
    };
    let parsed = match JsonValue::parse(raw) {
        Ok(v) => v,
        Err(e) => return error_json(400, &format!("invalid JSON: {e}")),
    };
    let section = parsed
        .get("section")
        .and_then(|v| v.as_str())
        .unwrap_or("Verified Insights");
    let Some(note) = parsed.get("note").and_then(|v| v.as_str()) else {
        return error_json(400, "missing 'note'");
    };
    match runtime.append_memory_note(section, note) {
        Ok(path) => HttpResponse::json(
            200,
            &JsonValue::obj(vec![
                ("ok", JsonValue::Bool(true)),
                ("path", JsonValue::Str(path.display().to_string())),
            ]),
        ),
        Err(e) => error_json(400, &e),
    }
}

const CONSOLE_HTML: &str = r##"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>Aristotele — Sovereign BeeHive Console</title>
<style>
body{margin:0;font:14px/1.5 ui-monospace,SFMono-Regular,Menlo,monospace;background:#0d0e11;color:#eef0f4;padding:24px;max-width:980px;margin-inline:auto}
h1{color:#f5c542;margin:0 0 8px} .sub{color:#9ca3af;margin-bottom:20px}
.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(260px,1fr));gap:12px;margin-bottom:20px}
.card{background:#16181d;border:1px solid #262933;border-radius:10px;padding:14px}
textarea,button{font:inherit;border-radius:8px;border:1px solid #303441;background:#101216;color:#eef0f4;padding:10px}
button{background:#f5c542;color:#0d0e11;font-weight:700;cursor:pointer;border:none}
pre{white-space:pre-wrap;background:#101216;border:1px solid #262933;border-radius:8px;padding:12px;max-height:360px;overflow:auto}
</style>
</head>
<body>
<h1>Aristotele Sovereign BeeHive</h1>
<div class="sub">Zero-dep Rust · kolibry ASM/Metal · SPHIST/1 0x62 Witnesses · OpenAI + Anthropic + MCP + A2A</div>
<div class="grid">
  <div class="card"><strong>Node Health</strong><pre id="health">loading...</pre></div>
  <div class="card"><strong>Providers</strong><pre id="providers">loading...</pre></div>
</div>
<div class="card">
  <strong>Ask Aristotele</strong>
  <div style="display:flex;gap:8px;margin-top:8px">
    <textarea id="prompt" rows="2" style="flex:1" placeholder="Ask about workspace, run kolibry_eval, or query connected LLMs..."></textarea>
    <button onclick="sendChat()">Send</button>
  </div>
  <pre id="out" style="margin-top:10px">Ready.</pre>
</div>
<script>
async function refresh(){
  const h=await fetch('/health').then(r=>r.json());
  document.getElementById('health').textContent=JSON.stringify(h,null,2);
  const p=await fetch('/v1/providers').then(r=>r.json());
  const ready=p.providers.filter(x=>x.available).map(x=>x.id+' ('+x.dialect+')');
  document.getElementById('providers').textContent='Available ('+ready.length+'/'+p.providers.length+'):\n'+ready.join('\n');
}
async function sendChat(){
  const p=document.getElementById('prompt').value;
  const r=await fetch('/v1/chat/completions',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({model:'aristotele-beehive',messages:[{role:'user',content:p}]})}).then(r=>r.json());
  document.getElementById('out').textContent=JSON.stringify(r,null,2);
  refresh();
}
refresh();
</script>
</body>
</html>
"##;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runtime::RuntimeConfig;
    use std::io::{Read, Write};

    fn http_exchange(addr: SocketAddr, method: &str, path: &str, body: Option<&str>) -> String {
        let mut stream = TcpStream::connect(addr).unwrap();
        let body_bytes = body.unwrap_or("");
        let req = if body.is_some() {
            format!(
                "{method} {path} HTTP/1.1\r\nHost: {addr}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body_bytes}",
                body_bytes.len()
            )
        } else {
            format!("{method} {path} HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\n\r\n")
        };
        stream.write_all(req.as_bytes()).unwrap();
        let mut resp = String::new();
        stream.read_to_string(&mut resp).unwrap();
        resp
    }

    #[test]
    fn live_loopback_openai_and_mcp_server_roundtrip() {
        let root = std::env::current_dir().unwrap();
        let rt = Arc::new(
            AristoteleRuntime::open(RuntimeConfig::for_workspace(
                root,
                CapabilityRung::Rung1WorkspaceRead,
            ))
            .unwrap(),
        );
        let mut srv = spawn_http_server(Arc::clone(&rt), "127.0.0.1:0").unwrap();
        let addr = srv.addr;

        // 1. /health and /v1/models
        let health = http_exchange(addr, "GET", "/health", None);
        assert!(health.starts_with("HTTP/1.1 200 OK"));
        assert!(health.contains("\"assistant\":\"aristotele\""));

        let models = http_exchange(addr, "GET", "/v1/models", None);
        assert!(models.contains("aristotele-beehive"));

        // 2. /v1/chat/completions (non-streaming and SSE)
        let chat = http_exchange(
            addr,
            "POST",
            "/v1/chat/completions",
            Some(r#"{"model":"aristotele-beehive","messages":[{"role":"user","content":"verify status"}]}"#),
        );
        assert!(chat.contains("\"object\":\"chat.completion\""));
        assert!(chat.contains("X-Aristotele-Witness:"));

        let sse = http_exchange(
            addr,
            "POST",
            "/v1/chat/completions",
            Some(r#"{"model":"aristotele-beehive","stream":true,"messages":[{"role":"user","content":"check engram"}]}"#),
        );
        assert!(sse.contains("text/event-stream"));
        assert!(sse.contains("data: [DONE]"));

        // 3. /mcp initialize + authorized tools/call + unauthorized REFUSE test
        let mcp_init = http_exchange(
            addr,
            "POST",
            "/mcp",
            Some(r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#),
        );
        assert!(mcp_init.contains("\"protocolVersion\":\"2024-11-05\""));

        let mcp_ok = http_exchange(
            addr,
            "POST",
            "/mcp",
            Some(r#"{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"kolibry_info","arguments":{}}}"#),
        );
        assert!(mcp_ok.contains("\"isError\":false"));
        assert!(mcp_ok.contains(r#"\"cpu_isa\""#));

        // Rung1 session calling Rung2 run_command MUST be REFUSEd and preserve world_state_hash!
        let before_refuse = rt.sphist_summary().unwrap();
        let mcp_refused = http_exchange(
            addr,
            "POST",
            "/mcp",
            Some(r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"run_command","arguments":{"program":"echo","args":["hi"]}}}"#),
        );
        assert!(mcp_refused.contains("\"isError\":true"));
        assert!(mcp_refused.contains("REFUSE"));
        let after_refuse = rt.sphist_summary().unwrap();
        assert_eq!(after_refuse.world_state_hash, before_refuse.world_state_hash);
        assert_eq!(after_refuse.refused_ops, before_refuse.refused_ops + 1);
        assert_ne!(after_refuse.audit_head, before_refuse.audit_head);

        // 4. Engram promotion & O(1) hit verification
        let promote = http_exchange(
            addr,
            "POST",
            "/v1/engram",
            Some(r#"{"prompt":"what is gate magic?","response":"0x62 Spherepop/wupz witness","skill":"gate-magic"}"#),
        );
        assert!(promote.contains("\"ok\":true"));

        let hit_chat = http_exchange(
            addr,
            "POST",
            "/v1/chat/completions",
            Some(r#"{"messages":[{"role":"user","content":"What is gate magic?"}]}"#),
        );
        assert!(hit_chat.contains("\"engram_hit\":true"));
        assert!(hit_chat.contains("0x62 Spherepop/wupz witness"));

        // 4b. Web Console, Anthropic /v1/messages, A2A /.well-known/agent.json + /a2a, providers, ecosystem, webhook
        let console = http_exchange(addr, "GET", "/", None);
        assert!(console.contains("Aristotele Sovereign BeeHive"));

        let anth = http_exchange(
            addr,
            "POST",
            "/v1/messages",
            Some(r#"{"model":"claude-sonnet-4","max_tokens":128,"messages":[{"role":"user","content":"What is gate magic?"}]}"#),
        );
        assert!(anth.contains("\"type\":\"message\""));
        assert!(anth.contains("0x62 Spherepop/wupz witness"));

        let card = http_exchange(addr, "GET", "/.well-known/agent.json", None);
        assert!(card.contains("\"anthropicMessages\":true"));

        let a2a = http_exchange(
            addr,
            "POST",
            "/a2a",
            Some(r#"{"jsonrpc":"2.0","id":7,"method":"tasks/send","params":{"message":{"parts":[{"type":"text","text":"verify status"}]}}}"#),
        );
        assert!(a2a.contains("\"state\":\"completed\""));

        let prov = http_exchange(addr, "GET", "/v1/providers", None);
        assert!(prov.contains("\"kolibry\""));

        let eco = http_exchange(addr, "GET", "/v1/ecosystem", None);
        assert!(eco.contains("\"smart-tree\""));

        let hook = http_exchange(
            addr,
            "POST",
            "/v1/webhook",
            Some(r#"{"text":"What is gate magic?"}"#),
        );
        assert!(hook.contains("\"ok\":true"));

        srv.stop();

        // 5. Persistent WAL round-trip + default memory dir + multi-session hydrate resume.
        let tmp_home =
            std::env::temp_dir().join(format!("aristotele_ayefire_home_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp_home);
        let wal_path = tmp_home.join("sessions").join("default.wal");
        let mut cfg = RuntimeConfig::for_workspace(
            std::env::current_dir().unwrap(),
            CapabilityRung::Rung1WorkspaceRead,
        );
        cfg.home_dir = Some(tmp_home.clone());
        cfg.wal_path = Some(wal_path.clone());
        {
            let wal_rt = AristoteleRuntime::open(cfg.clone()).unwrap();
            assert!(wal_rt.has_memory_store());
            let _ = wal_rt.handle_chat("verify wal session", None).unwrap();
            let refused_tool = wal_rt
                .invoke_tool("run_command", &JsonValue::obj(vec![]), None)
                .unwrap();
            assert!(!refused_tool.allowed);
        }
        // Reopen same home + WAL to verify monotonic sequence continuation.
        {
            let resumed = AristoteleRuntime::open(cfg).unwrap();
            let _ = resumed.handle_chat("second session turn", None).unwrap();
            let (wal_entries, wal_sum) =
                crate::runtime::audit_wal_file(&wal_path, &resumed.secret_key()).unwrap();
            assert_eq!(wal_entries.len(), 7);
            assert_eq!(wal_sum.refused_ops, 1);
            assert_eq!(wal_sum.collapse_count, 2);
        }
        let _ = std::fs::remove_dir_all(&tmp_home);
    }
}
