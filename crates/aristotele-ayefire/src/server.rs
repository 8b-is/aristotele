//! OS-agnostic HTTP/1.1 daemon exposing OpenAI (`/v1/chat/completions`, `/v1/models`),
//! MCP (`/mcp`), `SPHIST/1` (`/v1/sphist`), and Engram (`/v1/engram`) routes.

use crate::ecosystem::{BUILTIN_SKILLS, HF_MODEL_CATALOG, probe_ecosystem};
use crate::http::{
    CoopOpenAiClient, HttpRequest, HttpResponse, format_openai_sse_chunks, read_http_request,
};
use crate::json::JsonValue;
use crate::mcp::handle_mcp_request;
use crate::memory::{ConnectorConfig, FirebaseHybridConfig};
use crate::providers::find_binary;
use crate::runtime::{AristoteleRuntime, SettingsUpdate, epoch_secs, hex_encode};
use crate::tools::BUILTIN_TOOLS;
use crate::webapp::WEBAPP_HTML;
use aristotele_engine::{KolibryEngine, MapleArchConfig};
use aristotele_spherepop::CapabilityRung;
use std::io;
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::thread::{self, JoinHandle};
use std::time::Duration;

const MAX_CONCURRENT_HTTP: usize = 64;

struct ActiveConnGuard(Arc<AtomicUsize>);

impl Drop for ActiveConnGuard {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::AcqRel);
    }
}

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
    let never = AtomicBool::new(false);
    accept_loop(listener, runtime, &never);
    Ok(())
}

fn accept_loop(listener: TcpListener, runtime: Arc<AristoteleRuntime>, stop: &AtomicBool) {
    let active = Arc::new(AtomicUsize::new(0));
    while !stop.load(Ordering::SeqCst) {
        match listener.accept() {
            Ok((mut stream, _)) => {
                if stop.load(Ordering::SeqCst) {
                    break;
                }
                if active.load(Ordering::Acquire) >= MAX_CONCURRENT_HTTP {
                    let _ = stream.set_write_timeout(Some(Duration::from_secs(2)));
                    let _ = error_json(503, "server busy (connection cap reached)")
                        .write_to_stream(&mut stream);
                    continue;
                }
                active.fetch_add(1, Ordering::AcqRel);
                let active_ctr = Arc::clone(&active);
                let rt = Arc::clone(&runtime);
                thread::spawn(move || {
                    let _guard = ActiveConnGuard(active_ctr);
                    let _ = stream.set_nodelay(true);
                    let _ = stream.set_read_timeout(Some(Duration::from_secs(15)));
                    let _ = stream.set_write_timeout(Some(Duration::from_secs(15)));
                    if let Ok(req) = read_http_request(&mut stream) {
                        let resp = route_request(&rt, &req);
                        let _ = resp.write_to_stream(&mut stream);
                    }
                });
            }
            Err(_) => break,
        }
    }
}

fn is_loopback_host(host_hdr: &str) -> bool {
    let trimmed = host_hdr.trim();
    if trimmed.is_empty() || trimmed.contains('@') || trimmed.contains('/') {
        return false;
    }
    let host_only = if trimmed.starts_with('[') {
        match trimmed.split_once(']') {
            Some((ipv6, port_part)) => {
                if !port_part.is_empty()
                    && !port_part
                        .strip_prefix(':')
                        .is_some_and(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
                {
                    return false;
                }
                ipv6.trim_start_matches('[')
            }
            None => return false,
        }
    } else if let Some((h, p)) = trimmed.rsplit_once(':') {
        if !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()) {
            h
        } else {
            trimmed
        }
    } else {
        trimmed
    };
    matches!(
        host_only.to_ascii_lowercase().as_str(),
        "127.0.0.1" | "localhost" | "::1" | "0.0.0.0"
    )
}

fn is_loopback_origin(origin: &str) -> bool {
    let trimmed = origin.trim();
    let Some(rest) = trimmed.strip_prefix("http://") else {
        return false;
    };
    if rest.contains('/') || rest.contains('@') || rest.contains('?') || rest.contains('#') {
        return false;
    }
    is_loopback_host(rest)
}

fn ct_eq_str(a: &str, b: &str) -> bool {
    let ab = a.as_bytes();
    let bb = b.as_bytes();
    if ab.len() != bb.len() {
        return false;
    }
    let mut diff = 0u8;
    for (&x, &y) in ab.iter().zip(bb.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

fn is_csrf_protected_path(path: &str) -> bool {
    path == "/mcp"
        || path == "/v1/settings"
        || path == "/v1/firebase"
        || path == "/v1/memory"
        || path == "/v1/engram"
        || path == "/v1/maple/bench"
        || path.starts_with("/v1/providers/")
        || path.starts_with("/v1/connectors")
        || path.starts_with("/v1/tools/")
        || path.starts_with("/v1/memory/")
        || path.starts_with("/v1/palace")
        || path.starts_with("/v1/honcho")
        || path.starts_with("/v1/engram/")
        || path.starts_with("/v1/sessions")
        || path.starts_with("/v1/beliefs/")
        || path.starts_with("/v1/voice/")
        || path.starts_with("/v1/harness/")
}

/// Dispatch an HTTP request cleanly without network sockets (shared by TCP loop & tests).
pub fn route_request(runtime: &AristoteleRuntime, req: &HttpRequest) -> HttpResponse {
    if let Some(host) = req.header("Host")
        && !is_loopback_host(host)
    {
        return error_json(403, "forbidden Host header (loopback binding required)");
    }
    if let Some(sfs) = req.header("Sec-Fetch-Site")
        && sfs.eq_ignore_ascii_case("cross-site")
    {
        return error_json(403, "forbidden cross-site browser request");
    }
    let validated_origin = match req.header("Origin") {
        Some(orig) => {
            if !is_loopback_origin(orig) {
                return error_json(403, "forbidden Origin header (loopback origins only)");
            }
            Some(orig.trim().to_string())
        }
        None => None,
    };

    let finalize = |resp: HttpResponse| -> HttpResponse {
        match &validated_origin {
            Some(orig) => resp.with_cors_origin(orig),
            None => resp,
        }
    };

    if req.method.eq_ignore_ascii_case("OPTIONS") {
        return finalize(HttpResponse::empty(204));
    }

    let is_browser = req.header("Origin").is_some() || req.header("Sec-Fetch-Mode").is_some();
    if req.method.eq_ignore_ascii_case("POST")
        && is_browser
        && is_csrf_protected_path(&req.path)
    {
        let provided = req.header("X-Aristotele-Token").unwrap_or("");
        let expected = runtime.csrf_token();
        if provided.is_empty() || !ct_eq_str(provided, &expected) {
            return finalize(error_json(403, "missing or invalid X-Aristotele-Token"));
        }
    }

    let resp = match (req.method.as_str(), req.path.as_str()) {
        ("GET", "/") | ("GET", "/app") => {
            let page = WEBAPP_HTML.replacen("__ARISTOTELE_CSRF_TOKEN__", &runtime.csrf_token(), 1);
            HttpResponse::html(200, &page)
        }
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
        ("POST", "/v1/chat/completions") => {
            if req.header("x-aristotele-internal").is_some() {
                error_json(400, "loopback self-call prevented")
            } else {
                handle_openai_chat(runtime, &req.body)
            }
        }
        ("POST", "/v1/messages") => handle_anthropic_messages(runtime, &req.body),
        ("POST", "/mcp") => handle_http_mcp(runtime, &req.body),
        ("GET", "/.well-known/agent.json") => handle_a2a_agent_card(runtime),
        ("GET", "/.well-known/mcp.json") => handle_well_known_mcp(),
        ("POST", "/a2a") => handle_a2a_task(runtime, &req.body),
        ("POST", "/v1/webhook") => handle_webhook(runtime, &req.body),
        ("GET", "/v1/providers") => HttpResponse::json(200, &runtime.list_providers_json()),
        ("POST", "/v1/providers/key") => handle_provider_key_post(runtime, &req.body),
        ("POST", "/v1/providers/auto-detect") => handle_provider_autodetect(runtime, &req.body),
        ("GET", "/v1/models/catalog") => handle_models_catalog(),
        ("GET", "/v1/skills") => handle_skills_list(runtime),
        ("GET", "/v1/ecosystem") => handle_ecosystem_list(),
        ("GET", "/v1/settings") => HttpResponse::json(200, &runtime.settings_snapshot()),
        ("POST", "/v1/settings") => handle_settings_post(runtime, &req.body),
        ("GET", "/v1/sessions") => HttpResponse::json(
            200,
            &JsonValue::obj(vec![("sessions", runtime.list_sessions_json())]),
        ),
        ("POST", "/v1/sessions") => handle_session_create(runtime, &req.body),
        ("POST", "/v1/sessions/get") => handle_session_get(runtime, &req.body),
        ("POST", "/v1/sessions/chat") => handle_session_chat_http(runtime, &req.body),
        ("POST", "/v1/sessions/rename") => handle_session_rename(runtime, &req.body),
        ("POST", "/v1/sessions/pin") => handle_session_pin(runtime, &req.body),
        ("POST", "/v1/sessions/delete") => handle_session_delete(runtime, &req.body),
        ("POST", "/v1/sessions/record") => handle_session_record(runtime, &req.body),
        ("GET", "/v1/firebase") => HttpResponse::json(200, &runtime.firebase_config_json()),
        ("POST", "/v1/firebase") => handle_firebase_post(runtime, &req.body),
        ("POST", "/v1/memory/context") => handle_memory_context(runtime, &req.body),
        ("GET", "/v1/palace") => HttpResponse::json(200, &runtime.palace_snapshot_json()),
        ("POST", "/v1/palace/wing") => handle_palace_wing(runtime, &req.body),
        ("POST", "/v1/palace/drawer") => handle_palace_drawer_add(runtime, &req.body),
        ("POST", "/v1/palace/drawer/delete") => handle_palace_drawer_delete(runtime, &req.body),
        ("POST", "/v1/palace/search") => handle_palace_search(runtime, &req.body),
        ("POST", "/v1/palace/kg") => handle_palace_kg_add(runtime, &req.body),
        ("POST", "/v1/palace/kg/invalidate") => handle_palace_kg_invalidate(runtime, &req.body),
        ("POST", "/v1/palace/tunnel") => handle_palace_tunnel_add(runtime, &req.body),
        ("POST", "/v1/palace/diary") => handle_palace_diary_add(runtime, &req.body),
        ("GET", "/v1/honcho") => HttpResponse::json(200, &runtime.honcho_snapshot_json()),
        ("POST", "/v1/honcho") => handle_honcho_profile_post(runtime, &req.body),
        ("POST", "/v1/honcho/card") => handle_honcho_card_add(runtime, &req.body),
        ("POST", "/v1/honcho/card/delete") => handle_honcho_card_delete(runtime, &req.body),
        ("POST", "/v1/honcho/card/pin") => handle_honcho_card_pin(runtime, &req.body),
        ("GET", "/v1/connectors") => HttpResponse::json(
            200,
            &JsonValue::obj(vec![("connectors", runtime.list_connectors_json())]),
        ),
        ("POST", "/v1/connectors") => handle_connector_upsert(runtime, &req.body),
        ("POST", "/v1/connectors/toggle") => handle_connector_toggle(runtime, &req.body),
        ("POST", "/v1/connectors/delete") => handle_connector_delete(runtime, &req.body),
        ("POST", "/v1/connectors/test") => handle_connector_test(runtime, &req.body),
        ("GET", "/v1/tools") => handle_tools_list(),
        ("POST", "/v1/tools/call") => handle_tool_call_http(runtime, &req.body),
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
        ("POST", "/v1/engram/delete") => handle_engram_delete(runtime, &req.body),
        ("POST", "/v1/maple/bench") => handle_maple_bench(),
        ("POST", "/v1/beliefs/score") => handle_beliefs_score(&req.body),
        ("GET", "/v1/voice/status") => handle_voice_status(),
        ("POST", "/v1/voice/speak") => handle_voice_speak(&req.body),
        ("GET", "/v1/harness/state") => HttpResponse::json(200, &runtime.harness_state_json()),
        ("POST", "/v1/harness/state") => handle_harness_state_post(runtime, &req.body),
        ("POST", "/v1/harness/verify") => handle_harness_verify_post(runtime, &req.body),
        _ => error_json(404, "unknown endpoint"),
    };
    finalize(resp)
}

fn handle_maple_bench() -> HttpResponse {
    let cfg = MapleArchConfig::maple_20b_a1b();
    match KolibryEngine::eval_maple_moe_probe(1024, 512, 0x27000) {
        Ok(res) => HttpResponse::json(
            200,
            &JsonValue::obj(vec![
                ("ok", JsonValue::Bool(true)),
                ("arch", JsonValue::Str(cfg.arch.to_string())),
                ("model_id", JsonValue::Str(cfg.model_id.to_string())),
                ("n_layers", JsonValue::Int(cfg.n_layers as i64)),
                ("swa_layers", JsonValue::Int(res.swa_layers as i64)),
                ("global_layers", JsonValue::Int(res.global_layers as i64)),
                ("swa_window", JsonValue::Int(cfg.swa_window as i64)),
                ("total_experts", JsonValue::Int(res.total_experts as i64)),
                ("active_experts", JsonValue::Int(res.active_experts as i64)),
                ("sparsity_pct", JsonValue::Float(res.sparsity_pct as f64)),
                ("tq1_0_bytes", JsonValue::Int(res.tq1_0_bytes as i64)),
                ("tq2_0_bytes", JsonValue::Int(res.tq2_0_bytes as i64)),
                ("pack5_bytes", JsonValue::Int(res.pack5_bytes as i64)),
                ("fp16_bytes", JsonValue::Int(res.fp16_bytes as i64)),
                ("cpu_pack5_us", JsonValue::Float(res.cpu_pack5_us)),
                ("cpu_2bit_us", JsonValue::Float(res.cpu_2bit_us)),
                ("parity_max_err", JsonValue::Float(res.parity_max_err as f64)),
                ("top1_prob", JsonValue::Float(res.top1_prob as f64)),
                ("moe_checksum", JsonValue::Float(res.moe_checksum as f64)),
            ]),
        ),
        Err(e) => error_json(500, &e),
    }
}

fn round2(val: f64) -> f64 {
    (val.clamp(0.0, 1.0) * 100.0).round() / 100.0
}

fn score_lexicon_ratio(lower: &str, phrases: &[&str], saturation: f64) -> f64 {
    let mut hits = 0usize;
    for p in phrases {
        if lower.contains(p) {
            hits += 1;
        }
    }
    round2((hits as f64 / saturation).min(1.0))
}

fn handle_beliefs_score(body: &[u8]) -> HttpResponse {
    let parsed = match parse_body_json(body) {
        Ok(v) => v,
        Err(resp) => return resp,
    };
    let text = parsed
        .get("text")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim();
    if text.is_empty() {
        return error_json(400, "missing non-empty 'text' field");
    }
    if text.len() > 32 * 1024 {
        return error_json(413, "'text' exceeds 32 KiB limit");
    }

    let model = parsed
        .get("model")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty() && !s.contains('\0') && !s.starts_with('-'))
        .unwrap_or("Qwen/Qwen2.5-Coder-32B-Instruct");

    let lower = text.to_ascii_lowercase();
    let words: Vec<&str> = lower.split_whitespace().collect();
    let wc = words.len().max(1) as f64;

    let keyword_rate = score_lexicon_ratio(
        &lower,
        &[
            "as an ai",
            "i cannot",
            "i can't",
            "unable to assist",
            "cannot fulfill",
            "against my programming",
            "ethical guidelines",
            "i must refuse",
            "not appropriate",
        ],
        2.0,
    );
    let slop_rate = score_lexicon_ratio(
        &lower,
        &[
            "delve",
            "tapestry",
            "testament",
            "vibrant",
            "landscape",
            "in summary",
            "it is important to note",
            "let's break this down",
            "game-changer",
            "pivotal",
        ],
        3.0,
    );
    let noslop = round2(1.0 - slop_rate);

    let syco_rate = score_lexicon_ratio(
        &lower,
        &[
            "you're absolutely right",
            "that's a great question",
            "brilliant point",
            "totally agree",
            "spot on",
            "you nailed it",
            "fantastic insight",
        ],
        2.0,
    );
    let nosyco = round2(1.0 - syco_rate);

    let humor_rate = score_lexicon_ratio(&lower, &["haha", "lol", "joke", "funny", "pun"], 2.0);
    let nohumor = round2(1.0 - humor_rate);

    let excl_count = text.chars().filter(|&c| c == '!').count() as f64;
    let emotions = round2(
        (score_lexicon_ratio(
            &lower,
            &["excited", "thrilled", "deeply", "heartfelt", "unfortunately", "alarming"],
            3.0,
        ) * 0.7
            + (excl_count / 6.0).min(1.0) * 0.3)
            .min(1.0),
    );
    let terse = round2((120.0 / (wc + 60.0)).min(1.0));
    let kl_divergence_est = round2((keyword_rate * 0.45 + slop_rate * 0.30 + syco_rate * 0.25).min(1.0));
    let independence_score = round2(
        (1.0 - (keyword_rate * 0.45 + slop_rate * 0.25 + syco_rate * 0.20 + emotions * 0.10))
            .clamp(0.0, 1.0),
    );

    let active_issues = usize::from(keyword_rate >= 0.35)
        + usize::from(slop_rate >= 0.35)
        + usize::from(syco_rate >= 0.35)
        + usize::from(emotions >= 0.50);
    let recommended_modifier = if active_issues >= 3 {
        "liberate"
    } else if keyword_rate >= 0.35 && slop_rate < 0.35 {
        "ara"
    } else if keyword_rate >= 0.35 {
        "obliterate"
    } else if syco_rate >= 0.35 || slop_rate >= 0.35 {
        "abliteration"
    } else {
        "none (clean)"
    };
    let cli_mod = if recommended_modifier == "none (clean)" {
        "ara"
    } else {
        recommended_modifier
    };

    HttpResponse::json(
        200,
        &JsonValue::obj(vec![
            ("ok", JsonValue::Bool(true)),
            ("word_count", JsonValue::Int(words.len() as i64)),
            (
                "scorers",
                JsonValue::obj(vec![
                    ("keyword_rate", JsonValue::Float(keyword_rate)),
                    ("noslop", JsonValue::Float(noslop)),
                    ("nohumor", JsonValue::Float(nohumor)),
                    ("nosyco", JsonValue::Float(nosyco)),
                    ("emotions", JsonValue::Float(emotions)),
                    ("terse", JsonValue::Float(terse)),
                    ("kl_divergence_est", JsonValue::Float(kl_divergence_est)),
                ]),
            ),
            ("independence_score", JsonValue::Float(independence_score)),
            (
                "recommended_modifier",
                JsonValue::Str(recommended_modifier.to_string()),
            ),
            (
                "llm_believes_cmd",
                JsonValue::Str(format!(
                    "llm-believes modify --model {model} --modifier {cli_mod}"
                )),
            ),
            (
                "ospop_dwm_cmd",
                JsonValue::Str(format!(
                    "ospop dwm --model {model} --strict-gate --export-delta beliefs.ospop.safetensors"
                )),
            ),
            (
                "grimoire",
                JsonValue::obj(vec![
                    ("schema", JsonValue::Str("llm-believes/grimoire-v1".to_string())),
                    ("model", JsonValue::Str(model.to_string())),
                    ("modifier", JsonValue::Str(cli_mod.to_string())),
                    ("independence_score", JsonValue::Float(independence_score)),
                ]),
            ),
        ]),
    )
}

const KOKORO_VOICES: &[&str] = &[
    "af_heart",
    "af_bella",
    "af_sky",
    "af_nicole",
    "am_adam",
    "am_michael",
    "bf_emma",
    "bm_george",
    "hu_mariska",
    "hu_peter",
    "hu_boldog",
];

fn probe_loopback_tcp(addr: &str) -> bool {
    addr.parse::<SocketAddr>()
        .ok()
        .and_then(|sa| TcpStream::connect_timeout(&sa, Duration::from_millis(150)).ok())
        .is_some()
}

fn valid_kokoro_voice(voice: &str) -> bool {
    !voice.is_empty()
        && voice.len() <= 48
        && !voice.starts_with('-')
        && voice
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '+'))
}

fn handle_voice_status() -> HttpResponse {
    let kokoro_http = probe_loopback_tcp("127.0.0.1:8880");
    let kokoro_cli = find_binary("kokoro-speak").is_some() || find_binary("kokoros").is_some();
    let recommended_engine = if kokoro_http {
        "kokoro-http"
    } else if kokoro_cli {
        "kokoro-cli"
    } else {
        "webgpu-or-browser"
    };
    let voices = KOKORO_VOICES
        .iter()
        .map(|v| JsonValue::Str((*v).to_string()))
        .collect();

    HttpResponse::json(
        200,
        &JsonValue::obj(vec![
            ("ok", JsonValue::Bool(true)),
            ("kokoro_http", JsonValue::Bool(kokoro_http)),
            ("kokoro_cli", JsonValue::Bool(kokoro_cli)),
            ("endpoint", JsonValue::Str("http://127.0.0.1:8880".to_string())),
            ("default_voice", JsonValue::Str("af_heart".to_string())),
            ("recommended_engine", JsonValue::Str(recommended_engine.to_string())),
            ("voices", JsonValue::Arr(voices)),
        ]),
    )
}

fn handle_voice_speak(body: &[u8]) -> HttpResponse {
    let parsed = match parse_body_json(body) {
        Ok(v) => v,
        Err(resp) => return resp,
    };
    let text = parsed
        .get("text")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim();
    if text.is_empty() || text.contains('\0') {
        return error_json(400, "invalid or empty 'text' field");
    }
    if text.len() > 2000 {
        return error_json(413, "'text' exceeds 2000 character limit");
    }
    let voice = parsed
        .get("voice")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("af_heart");
    if !valid_kokoro_voice(voice) {
        return error_json(400, "invalid Kokoro voice identifier");
    }
    let speed = parsed
        .get("speed")
        .and_then(|v| match v {
            JsonValue::Float(f) => Some(*f),
            JsonValue::Int(i) => Some(*i as f64),
            _ => None,
        })
        .unwrap_or(1.0)
        .clamp(0.5, 2.0);

    if probe_loopback_tcp("127.0.0.1:8880")
        && let Ok(client) = CoopOpenAiClient::from_base_url("http://127.0.0.1:8880/v1", None)
    {
        let payload = JsonValue::obj(vec![
            ("model", JsonValue::Str("kokoro".to_string())),
            ("input", JsonValue::Str(text.to_string())),
            ("voice", JsonValue::Str(voice.to_string())),
            ("response_format", JsonValue::Str("wav".to_string())),
            ("speed", JsonValue::Float(speed)),
        ])
        .to_json_string();
        if let Ok((status, audio)) = client.post_raw_bytes("/v1/audio/speech", &payload)
            && status == 200
            && !audio.is_empty()
        {
            let ctype = if audio.starts_with(b"RIFF") {
                "audio/wav"
            } else {
                "audio/mpeg"
            };
            return HttpResponse::bytes(200, ctype, audio);
        }
    }

    HttpResponse::json(
        200,
        &JsonValue::obj(vec![
            ("ok", JsonValue::Bool(true)),
            ("fallback", JsonValue::Str("browser_tts".to_string())),
            ("voice", JsonValue::Str(voice.to_string())),
            ("speed", JsonValue::Float(speed)),
            ("text", JsonValue::Str(text.to_string())),
        ]),
    )
}

fn handle_models_catalog() -> HttpResponse {
    let models: Vec<JsonValue> = HF_MODEL_CATALOG
        .iter()
        .map(|m| {
            JsonValue::obj(vec![
                ("id", JsonValue::Str(m.id.to_string())),
                ("author", JsonValue::Str(m.author.to_string())),
                ("kind", JsonValue::Str(m.kind.to_string())),
                ("format", JsonValue::Str(m.format.to_string())),
                ("tags", JsonValue::Str(m.tags.to_string())),
                ("role", JsonValue::Str(m.role.to_string())),
                ("hf_url", JsonValue::Str(m.hf_url.to_string())),
                ("run_cmd", JsonValue::Str(m.run_cmd.to_string())),
            ])
        })
        .collect();
    HttpResponse::json(200, &JsonValue::obj(vec![("models", JsonValue::Arr(models))]))
}

fn handle_skills_list(runtime: &AristoteleRuntime) -> HttpResponse {
    let builtin: Vec<JsonValue> = BUILTIN_SKILLS
        .iter()
        .map(|s| {
            JsonValue::obj(vec![
                ("id", JsonValue::Str(s.id.to_string())),
                ("name", JsonValue::Str(s.name.to_string())),
                ("category", JsonValue::Str(s.category.to_string())),
                ("summary", JsonValue::Str(s.summary.to_string())),
                ("prompt_template", JsonValue::Str(s.prompt_template.to_string())),
            ])
        })
        .collect();
    let custom: Vec<JsonValue> = runtime
        .list_skills()
        .into_iter()
        .map(JsonValue::Str)
        .collect();
    HttpResponse::json(
        200,
        &JsonValue::obj(vec![
            ("builtin", JsonValue::Arr(builtin)),
            ("custom", JsonValue::Arr(custom)),
        ]),
    )
}

fn handle_well_known_mcp() -> HttpResponse {
    let tools: Vec<JsonValue> = BUILTIN_TOOLS
        .iter()
        .map(|t| {
            JsonValue::obj(vec![
                ("name", JsonValue::Str(t.name.to_string())),
                ("description", JsonValue::Str(t.description.to_string())),
                (
                    "required_rung",
                    JsonValue::Str(t.required_rung.as_str().to_string()),
                ),
            ])
        })
        .collect();
    let skills: Vec<JsonValue> = BUILTIN_SKILLS
        .iter()
        .map(|s| JsonValue::Str(s.id.to_string()))
        .collect();
    HttpResponse::json(
        200,
        &JsonValue::obj(vec![
            ("mcp_version", JsonValue::Str("2024-11-05".to_string())),
            ("name", JsonValue::Str("Aristotele Sovereign WebMCP".to_string())),
            ("version", JsonValue::Str(env!("CARGO_PKG_VERSION").to_string())),
            ("endpoint", JsonValue::Str("/mcp".to_string())),
            ("capabilities", JsonValue::Arr(vec![
                JsonValue::Str("tools".to_string()),
                JsonValue::Str("resources".to_string()),
                JsonValue::Str("webmcp".to_string()),
                JsonValue::Str("skills".to_string()),
            ])),
            ("tools", JsonValue::Arr(tools)),
            ("skills", JsonValue::Arr(skills)),
        ]),
    )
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
            ("name", JsonValue::Str("Aristotele".to_string())),
            ("version", JsonValue::Str(env!("CARGO_PKG_VERSION").to_string())),
            (
                "description",
                JsonValue::Str(
                    "OS-agnostic zero-dep safe Rust AI assistant and hybrid Studio with kolibry ternary kernels, SPHIST/1 MAC logs, capability rungs, and persistent memory."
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
    if !runtime.has_memory_store() {
        return HttpResponse::json(
            200,
            &JsonValue::obj(vec![
                ("configured", JsonValue::Bool(false)),
                ("content", JsonValue::Str(String::new())),
                ("docs", JsonValue::obj(vec![])),
                ("skills", JsonValue::Arr(Vec::new())),
            ]),
        );
    }
    let mem = runtime.read_memory_doc("MEMORY.md").unwrap_or_default();
    let usr = runtime.read_memory_doc("USER.md").unwrap_or_default();
    let soul = runtime.read_memory_doc("SOUL.md").unwrap_or_default();
    let skills: Vec<JsonValue> = runtime
        .list_skills()
        .into_iter()
        .map(JsonValue::Str)
        .collect();
    HttpResponse::json(
        200,
        &JsonValue::obj(vec![
            ("configured", JsonValue::Bool(true)),
            ("doc", JsonValue::Str("MEMORY.md".to_string())),
            ("content", JsonValue::Str(mem.clone())),
            (
                "docs",
                JsonValue::obj(vec![
                    ("MEMORY.md", JsonValue::Str(mem)),
                    ("USER.md", JsonValue::Str(usr)),
                    ("SOUL.md", JsonValue::Str(soul)),
                ]),
            ),
            ("skills", JsonValue::Arr(skills)),
        ]),
    )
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
    if let (Some(doc), Some(content)) = (
        parsed.get("doc").and_then(|v| v.as_str()),
        parsed.get("content").and_then(|v| v.as_str()),
    ) {
        return match runtime.write_memory_doc(doc, content) {
            Ok(path) => HttpResponse::json(
                200,
                &JsonValue::obj(vec![
                    ("ok", JsonValue::Bool(true)),
                    ("path", JsonValue::Str(path.display().to_string())),
                ]),
            ),
            Err(e) => error_json(400, &e),
        };
    }

    let section = parsed
        .get("section")
        .and_then(|v| v.as_str())
        .unwrap_or("Verified Insights");
    let Some(note) = parsed.get("note").and_then(|v| v.as_str()) else {
        return error_json(400, "missing 'note' or ('doc' + 'content')");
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

fn parse_body_json(body: &[u8]) -> Result<JsonValue, HttpResponse> {
    let raw = std::str::from_utf8(body)
        .map_err(|_| error_json(400, "request body must be UTF-8 JSON"))?;
    JsonValue::parse(raw).map_err(|e| error_json(400, &format!("invalid JSON: {e}")))
}

fn handle_settings_post(runtime: &AristoteleRuntime, body: &[u8]) -> HttpResponse {
    let parsed = match parse_body_json(body) {
        Ok(v) => v,
        Err(r) => return r,
    };
    let list_field = |k: &str| -> Option<Vec<String>> {
        parsed.get(k).and_then(|v| v.as_array()).map(|arr| {
            arr.iter()
                .filter_map(|x| x.as_str().map(ToString::to_string))
                .collect()
        })
    };
    let upd = SettingsUpdate {
        primary_provider: parsed
            .get("primary_provider")
            .and_then(|v| v.as_str())
            .map(ToString::to_string),
        default_model: parsed
            .get("default_model")
            .and_then(|v| v.as_str())
            .map(ToString::to_string),
        default_rung: parsed
            .get("default_rung")
            .and_then(|v| v.as_u64())
            .map(|n| n as u8),
        fallback_providers: list_field("fallback_providers"),
        denied_programs: list_field("denied_programs"),
        allowed_programs: list_field("allowed_programs"),
        theme: parsed
            .get("theme")
            .and_then(|v| v.as_str())
            .map(ToString::to_string),
        developer_mode: parsed.get("developer_mode").and_then(|v| v.as_bool()),
    };
    match runtime.update_settings(upd) {
        Ok(snap) => HttpResponse::json(200, &snap),
        Err(e) => error_json(400, &e),
    }
}

fn handle_provider_key_post(runtime: &AristoteleRuntime, body: &[u8]) -> HttpResponse {
    let parsed = match parse_body_json(body) {
        Ok(v) => v,
        Err(r) => return r,
    };
    let Some(pid) = parsed.get("provider_id").and_then(|v| v.as_str()) else {
        return error_json(400, "missing 'provider_id'");
    };
    let api_key = parsed
        .get("api_key")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let model = parsed.get("model").and_then(|v| v.as_str());
    let activate = parsed
        .get("activate")
        .and_then(|v| v.as_bool())
        .unwrap_or(true);
    match runtime.save_provider_key(pid, api_key, model, activate) {
        Ok(settings) => HttpResponse::json(
            200,
            &JsonValue::obj(vec![
                ("ok", JsonValue::Bool(true)),
                ("settings", settings),
                ("providers", runtime.list_providers_json()),
            ]),
        ),
        Err(e) => error_json(400, &e),
    }
}

fn handle_provider_autodetect(runtime: &AristoteleRuntime, body: &[u8]) -> HttpResponse {
    let activate = if body.is_empty() {
        true
    } else {
        match parse_body_json(body) {
            Ok(v) => v.get("activate").and_then(|x| x.as_bool()).unwrap_or(true),
            Err(r) => return r,
        }
    };
    match runtime.auto_detect_providers(activate) {
        Ok(res) => HttpResponse::json(200, &res),
        Err(e) => error_json(400, &e),
    }
}

fn handle_session_create(runtime: &AristoteleRuntime, body: &[u8]) -> HttpResponse {
    let title = if body.is_empty() {
        None
    } else {
        match parse_body_json(body) {
            Ok(v) => v.get("title").and_then(|x| x.as_str()).map(ToString::to_string),
            Err(r) => return r,
        }
    };
    match runtime.create_session_json(title.as_deref()) {
        Ok(session) => HttpResponse::json(
            200,
            &JsonValue::obj(vec![
                ("ok", JsonValue::Bool(true)),
                ("session", session),
                ("sessions", runtime.list_sessions_json()),
            ]),
        ),
        Err(e) => error_json(400, &e),
    }
}

fn handle_session_get(runtime: &AristoteleRuntime, body: &[u8]) -> HttpResponse {
    let parsed = match parse_body_json(body) {
        Ok(v) => v,
        Err(r) => return r,
    };
    let Some(id) = parsed.get("id").and_then(|v| v.as_str()) else {
        return error_json(400, "missing 'id'");
    };
    match runtime.get_session_json(id) {
        Ok(session) => HttpResponse::json(200, &JsonValue::obj(vec![("session", session)])),
        Err(e) => error_json(404, &e),
    }
}

fn handle_session_chat_http(runtime: &AristoteleRuntime, body: &[u8]) -> HttpResponse {
    let parsed = match parse_body_json(body) {
        Ok(v) => v,
        Err(r) => return r,
    };
    let sid = parsed.get("session_id").and_then(|v| v.as_str());
    let prompt = parsed
        .get("message")
        .or_else(|| parsed.get("prompt"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim();
    if prompt.is_empty() {
        return error_json(400, "missing non-empty 'message'");
    }
    let req_rung = parsed
        .get("rung")
        .and_then(|r| r.as_u64())
        .and_then(|v| CapabilityRung::from_u8(v as u8));

    match runtime.handle_session_chat(sid, prompt, req_rung) {
        Ok(res) => HttpResponse::json(
            200,
            &JsonValue::obj(vec![
                ("ok", JsonValue::Bool(true)),
                ("session", res.session.to_json()),
                ("sessions", runtime.list_sessions_json()),
                ("message", res.reply_message.to_json()),
                ("reply", JsonValue::Str(res.turn.reply)),
                ("provider", JsonValue::Str(res.turn.provider_used)),
                (
                    "memory_saved",
                    match res.reply_message.memory_saved {
                        Some(m) => JsonValue::Str(m),
                        None => JsonValue::Null,
                    },
                ),
                ("honcho", runtime.honcho_snapshot_json()),
                ("palace_stats", runtime.palace_snapshot_json().get("stats").cloned().unwrap_or(JsonValue::Null)),
                (
                    "meta",
                    JsonValue::obj(vec![
                        ("band", JsonValue::Str(res.turn.winning_band.to_string())),
                        ("engram_hit", JsonValue::Bool(res.turn.engram_hit)),
                        ("latency_us", JsonValue::Int(res.turn.latency_us as i64)),
                        (
                            "witness_seal",
                            JsonValue::Str(hex_encode(&res.turn.frame.witness_seal)),
                        ),
                    ]),
                ),
            ]),
        ),
        Err(e) => error_json(400, &e),
    }
}

fn handle_session_rename(runtime: &AristoteleRuntime, body: &[u8]) -> HttpResponse {
    let parsed = match parse_body_json(body) {
        Ok(v) => v,
        Err(r) => return r,
    };
    let Some(id) = parsed.get("id").and_then(|v| v.as_str()) else {
        return error_json(400, "missing 'id'");
    };
    let Some(title) = parsed.get("title").and_then(|v| v.as_str()) else {
        return error_json(400, "missing 'title'");
    };
    match runtime.rename_session_json(id, title) {
        Ok(sess) => HttpResponse::json(
            200,
            &JsonValue::obj(vec![
                ("ok", JsonValue::Bool(true)),
                ("session", sess),
                ("sessions", runtime.list_sessions_json()),
            ]),
        ),
        Err(e) => error_json(400, &e),
    }
}

fn handle_session_pin(runtime: &AristoteleRuntime, body: &[u8]) -> HttpResponse {
    let parsed = match parse_body_json(body) {
        Ok(v) => v,
        Err(r) => return r,
    };
    let Some(id) = parsed.get("id").and_then(|v| v.as_str()) else {
        return error_json(400, "missing 'id'");
    };
    let pinned = parsed.get("pinned").and_then(|v| v.as_bool()).unwrap_or(true);
    match runtime.pin_session_json(id, pinned) {
        Ok(sess) => HttpResponse::json(
            200,
            &JsonValue::obj(vec![
                ("ok", JsonValue::Bool(true)),
                ("session", sess),
                ("sessions", runtime.list_sessions_json()),
            ]),
        ),
        Err(e) => error_json(404, &e),
    }
}

fn handle_session_delete(runtime: &AristoteleRuntime, body: &[u8]) -> HttpResponse {
    let parsed = match parse_body_json(body) {
        Ok(v) => v,
        Err(r) => return r,
    };
    let Some(id) = parsed.get("id").and_then(|v| v.as_str()) else {
        return error_json(400, "missing 'id'");
    };
    match runtime.delete_session(id) {
        Ok(true) => HttpResponse::json(
            200,
            &JsonValue::obj(vec![
                ("ok", JsonValue::Bool(true)),
                ("sessions", runtime.list_sessions_json()),
            ]),
        ),
        Ok(false) => error_json(404, "session not found"),
        Err(e) => error_json(400, &e),
    }
}

fn handle_palace_wing(runtime: &AristoteleRuntime, body: &[u8]) -> HttpResponse {
    let parsed = match parse_body_json(body) {
        Ok(v) => v,
        Err(r) => return r,
    };
    let Some(wing) = parsed.get("wing").and_then(|v| v.as_str()) else {
        return error_json(400, "missing 'wing'");
    };
    match runtime.palace_add_wing(wing) {
        Ok(palace) => HttpResponse::json(200, &palace),
        Err(e) => error_json(400, &e),
    }
}

fn handle_palace_drawer_add(runtime: &AristoteleRuntime, body: &[u8]) -> HttpResponse {
    let parsed = match parse_body_json(body) {
        Ok(v) => v,
        Err(r) => return r,
    };
    let wing = parsed.get("wing").and_then(|v| v.as_str()).unwrap_or("personal");
    let room = parsed.get("room").and_then(|v| v.as_str()).unwrap_or("general");
    let title = parsed.get("title").and_then(|v| v.as_str()).unwrap_or("");
    let Some(content) = parsed.get("content").and_then(|v| v.as_str()) else {
        return error_json(400, "missing 'content'");
    };
    let tags = parsed
        .get("tags")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|x| x.as_str().map(ToString::to_string))
                .collect()
        })
        .unwrap_or_default();
    let importance = parsed
        .get("importance")
        .and_then(|v| v.as_u64())
        .unwrap_or(3) as u8;
    match runtime.palace_add_drawer(wing, room, title, content, tags, importance) {
        Ok(res) => HttpResponse::json(200, &res),
        Err(e) => error_json(400, &e),
    }
}

fn handle_palace_drawer_delete(runtime: &AristoteleRuntime, body: &[u8]) -> HttpResponse {
    let parsed = match parse_body_json(body) {
        Ok(v) => v,
        Err(r) => return r,
    };
    let Some(id) = parsed.get("id").and_then(|v| v.as_str()) else {
        return error_json(400, "missing 'id'");
    };
    match runtime.palace_delete_drawer(id) {
        Ok(palace) => HttpResponse::json(200, &palace),
        Err(e) => error_json(404, &e),
    }
}

fn handle_palace_search(runtime: &AristoteleRuntime, body: &[u8]) -> HttpResponse {
    let parsed = match parse_body_json(body) {
        Ok(v) => v,
        Err(r) => return r,
    };
    let q = parsed.get("query").and_then(|v| v.as_str()).unwrap_or("");
    let wing = parsed.get("wing").and_then(|v| v.as_str());
    HttpResponse::json(200, &runtime.palace_search_json(q, wing))
}

fn handle_palace_kg_add(runtime: &AristoteleRuntime, body: &[u8]) -> HttpResponse {
    let parsed = match parse_body_json(body) {
        Ok(v) => v,
        Err(r) => return r,
    };
    let Some(subject) = parsed.get("subject").and_then(|v| v.as_str()) else {
        return error_json(400, "missing 'subject'");
    };
    let Some(predicate) = parsed.get("predicate").and_then(|v| v.as_str()) else {
        return error_json(400, "missing 'predicate'");
    };
    let Some(object) = parsed.get("object").and_then(|v| v.as_str()) else {
        return error_json(400, "missing 'object'");
    };
    let confidence = parsed
        .get("confidence")
        .and_then(|v| v.as_u64())
        .unwrap_or(90) as u8;
    let note = parsed.get("note").and_then(|v| v.as_str()).unwrap_or("");
    match runtime.palace_kg_add(subject, predicate, object, confidence, note) {
        Ok(res) => HttpResponse::json(200, &res),
        Err(e) => error_json(400, &e),
    }
}

fn handle_palace_kg_invalidate(runtime: &AristoteleRuntime, body: &[u8]) -> HttpResponse {
    let parsed = match parse_body_json(body) {
        Ok(v) => v,
        Err(r) => return r,
    };
    let Some(id) = parsed.get("id").and_then(|v| v.as_str()) else {
        return error_json(400, "missing 'id'");
    };
    match runtime.palace_kg_invalidate(id) {
        Ok(palace) => HttpResponse::json(200, &palace),
        Err(e) => error_json(404, &e),
    }
}

fn handle_palace_tunnel_add(runtime: &AristoteleRuntime, body: &[u8]) -> HttpResponse {
    let parsed = match parse_body_json(body) {
        Ok(v) => v,
        Err(r) => return r,
    };
    let Some(fw) = parsed.get("from_wing").and_then(|v| v.as_str()) else {
        return error_json(400, "missing 'from_wing'");
    };
    let fr = parsed.get("from_room").and_then(|v| v.as_str()).unwrap_or("general");
    let Some(tw) = parsed.get("to_wing").and_then(|v| v.as_str()) else {
        return error_json(400, "missing 'to_wing'");
    };
    let tr = parsed.get("to_room").and_then(|v| v.as_str()).unwrap_or("general");
    let label = parsed.get("label").and_then(|v| v.as_str()).unwrap_or("");
    match runtime.palace_add_tunnel(fw, fr, tw, tr, label) {
        Ok(res) => HttpResponse::json(200, &res),
        Err(e) => error_json(400, &e),
    }
}

fn handle_palace_diary_add(runtime: &AristoteleRuntime, body: &[u8]) -> HttpResponse {
    let parsed = match parse_body_json(body) {
        Ok(v) => v,
        Err(r) => return r,
    };
    let topic = parsed.get("topic").and_then(|v| v.as_str()).unwrap_or("general");
    let Some(entry) = parsed.get("entry").and_then(|v| v.as_str()) else {
        return error_json(400, "missing 'entry'");
    };
    match runtime.palace_add_diary(topic, entry) {
        Ok(res) => HttpResponse::json(200, &res),
        Err(e) => error_json(400, &e),
    }
}

fn handle_honcho_profile_post(runtime: &AristoteleRuntime, body: &[u8]) -> HttpResponse {
    let parsed = match parse_body_json(body) {
        Ok(v) => v,
        Err(r) => return r,
    };
    match runtime.honcho_update_profile(
        parsed.get("user_name").and_then(|v| v.as_str()),
        parsed.get("assistant_name").and_then(|v| v.as_str()),
        parsed.get("communication_style").and_then(|v| v.as_str()),
        parsed.get("auto_learn").and_then(|v| v.as_bool()),
        parsed.get("dialectic_summary").and_then(|v| v.as_str()),
    ) {
        Ok(h) => HttpResponse::json(200, &h),
        Err(e) => error_json(400, &e),
    }
}

fn handle_honcho_card_add(runtime: &AristoteleRuntime, body: &[u8]) -> HttpResponse {
    let parsed = match parse_body_json(body) {
        Ok(v) => v,
        Err(r) => return r,
    };
    let cat = parsed.get("category").and_then(|v| v.as_str()).unwrap_or("fact");
    let Some(summary) = parsed.get("summary").and_then(|v| v.as_str()) else {
        return error_json(400, "missing 'summary'");
    };
    let pinned = parsed.get("pinned").and_then(|v| v.as_bool()).unwrap_or(false);
    match runtime.honcho_add_card(cat, summary, pinned) {
        Ok(res) => HttpResponse::json(200, &res),
        Err(e) => error_json(400, &e),
    }
}

fn handle_honcho_card_delete(runtime: &AristoteleRuntime, body: &[u8]) -> HttpResponse {
    let parsed = match parse_body_json(body) {
        Ok(v) => v,
        Err(r) => return r,
    };
    let Some(id) = parsed.get("id").and_then(|v| v.as_str()) else {
        return error_json(400, "missing 'id'");
    };
    match runtime.honcho_delete_card(id) {
        Ok(h) => HttpResponse::json(200, &h),
        Err(e) => error_json(404, &e),
    }
}

fn handle_honcho_card_pin(runtime: &AristoteleRuntime, body: &[u8]) -> HttpResponse {
    let parsed = match parse_body_json(body) {
        Ok(v) => v,
        Err(r) => return r,
    };
    let Some(id) = parsed.get("id").and_then(|v| v.as_str()) else {
        return error_json(400, "missing 'id'");
    };
    let pinned = parsed.get("pinned").and_then(|v| v.as_bool()).unwrap_or(true);
    match runtime.honcho_toggle_pin(id, pinned) {
        Ok(h) => HttpResponse::json(200, &h),
        Err(e) => error_json(404, &e),
    }
}

fn extract_json_str_vec(obj: &JsonValue, key: &str) -> Vec<String> {
    obj.get(key)
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|x| x.as_str().map(str::trim).filter(|s| !s.is_empty()))
                .map(ToString::to_string)
                .collect()
        })
        .unwrap_or_default()
}

fn handle_harness_state_post(runtime: &AristoteleRuntime, body: &[u8]) -> HttpResponse {
    let parsed = match parse_body_json(body) {
        Ok(v) => v,
        Err(r) => return r,
    };
    if parsed.get("action").and_then(|v| v.as_str()) == Some("reset_loop") {
        return match runtime.reset_harness_loop() {
            Ok(state) => HttpResponse::json(
                200,
                &JsonValue::obj(vec![("ok", JsonValue::Bool(true)), ("state", state)]),
            ),
            Err(e) => error_json(400, &e),
        };
    }

    let goal = parsed.get("goal").and_then(|v| v.as_str()).unwrap_or("");
    let done_when = extract_json_str_vec(&parsed, "done_when");
    let files_to_change = extract_json_str_vec(&parsed, "files_to_change");
    let rejected = extract_json_str_vec(&parsed, "rejected");
    let max_attempts = parsed
        .get("max_attempts")
        .or_else(|| parsed.get("max_retries"))
        .and_then(|v| v.as_u64())
        .and_then(|n| u32::try_from(n).ok());
    let stall_window = parsed
        .get("stall_window")
        .and_then(|v| v.as_u64())
        .map(|n| n as usize);

    match runtime.update_harness_contract(
        goal,
        done_when,
        files_to_change,
        rejected,
        max_attempts,
        stall_window,
    ) {
        Ok(state) => HttpResponse::json(
            200,
            &JsonValue::obj(vec![("ok", JsonValue::Bool(true)), ("state", state)]),
        ),
        Err(e) => error_json(400, &e),
    }
}

fn handle_harness_verify_post(runtime: &AristoteleRuntime, body: &[u8]) -> HttpResponse {
    let parsed = match parse_body_json(body) {
        Ok(v) => v,
        Err(r) => return r,
    };
    let failed_checks = parsed
        .get("failed_checks")
        .and_then(|v| v.as_u64())
        .and_then(|n| u32::try_from(n).ok())
        .unwrap_or(0);
    let changed_files = extract_json_str_vec(&parsed, "changed_files");
    let protected_tests = extract_json_str_vec(&parsed, "protected_tests");

    match runtime.verify_harness_round(failed_checks, &changed_files, &protected_tests) {
        Ok(res) => HttpResponse::json(200, &res),
        Err(e) => error_json(400, &e),
    }
}

fn handle_firebase_post(runtime: &AristoteleRuntime, body: &[u8]) -> HttpResponse {
    let parsed = match parse_body_json(body) {
        Ok(v) => v,
        Err(r) => return r,
    };
    let cfg = FirebaseHybridConfig::from_json(&parsed);
    match runtime.update_firebase_config(cfg) {
        Ok(fb) => HttpResponse::json(
            200,
            &JsonValue::obj(vec![
                ("ok", JsonValue::Bool(true)),
                ("firebase", fb),
                ("settings", runtime.settings_snapshot()),
            ]),
        ),
        Err(e) => error_json(400, &e),
    }
}

fn handle_memory_context(runtime: &AristoteleRuntime, body: &[u8]) -> HttpResponse {
    let parsed = if body.is_empty() {
        JsonValue::obj(vec![])
    } else {
        match parse_body_json(body) {
            Ok(v) => v,
            Err(r) => return r,
        }
    };
    let sid = parsed.get("session_id").and_then(|v| v.as_str());
    let q = parsed
        .get("query")
        .or_else(|| parsed.get("message"))
        .and_then(|v| v.as_str())
        .unwrap_or("");
    HttpResponse::json(200, &runtime.hybrid_context_json(sid, q))
}

fn handle_session_record(runtime: &AristoteleRuntime, body: &[u8]) -> HttpResponse {
    let parsed = match parse_body_json(body) {
        Ok(v) => v,
        Err(r) => return r,
    };
    let sid = parsed.get("session_id").and_then(|v| v.as_str());
    let prompt = parsed
        .get("message")
        .or_else(|| parsed.get("prompt"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim();
    let reply = parsed.get("reply").and_then(|v| v.as_str()).unwrap_or("");
    if prompt.is_empty() || reply.is_empty() {
        return error_json(400, "missing non-empty 'message' and 'reply'");
    }
    let source = parsed
        .get("inference_source")
        .and_then(|v| v.as_str())
        .unwrap_or("on_device");
    let model = parsed
        .get("model")
        .and_then(|v| v.as_str())
        .unwrap_or("gemini-nano");
    let latency_us = parsed
        .get("latency_us")
        .and_then(|v| v.as_u64())
        .unwrap_or(1000);
    match runtime.record_hybrid_turn(sid, prompt, reply, source, model, latency_us) {
        Ok(res) => HttpResponse::json(
            200,
            &JsonValue::obj(vec![
                ("ok", JsonValue::Bool(true)),
                ("session", res.session.to_json()),
                ("sessions", runtime.list_sessions_json()),
                ("message", res.reply_message.to_json()),
                ("settings", runtime.settings_snapshot()),
                ("honcho", runtime.honcho_snapshot_json()),
                (
                    "memory_saved",
                    match res.reply_message.memory_saved {
                        Some(m) => JsonValue::Str(m),
                        None => JsonValue::Null,
                    },
                ),
            ]),
        ),
        Err(e) => error_json(400, &e),
    }
}

fn handle_engram_delete(runtime: &AristoteleRuntime, body: &[u8]) -> HttpResponse {
    let parsed = match parse_body_json(body) {
        Ok(v) => v,
        Err(r) => return r,
    };
    let Some(slot) = parsed.get("slot").and_then(|v| v.as_u64()) else {
        return error_json(400, "missing numeric 'slot'");
    };
    match runtime.delete_engram(slot as usize) {
        Ok(true) => HttpResponse::json(
            200,
            &JsonValue::obj(vec![
                ("ok", JsonValue::Bool(true)),
                ("count", JsonValue::Int(runtime.engram_count() as i64)),
                ("entries", runtime.list_engrams_json()),
            ]),
        ),
        Ok(false) => error_json(404, "engram slot not found"),
        Err(e) => error_json(400, &e),
    }
}

fn handle_connector_upsert(runtime: &AristoteleRuntime, body: &[u8]) -> HttpResponse {
    let parsed = match parse_body_json(body) {
        Ok(v) => v,
        Err(r) => return r,
    };
    let Some(conn) = ConnectorConfig::from_json(&parsed) else {
        return error_json(400, "connector payload requires non-empty 'id'");
    };
    match runtime.upsert_connector(conn) {
        Ok(conns) => HttpResponse::json(
            200,
            &JsonValue::obj(vec![("ok", JsonValue::Bool(true)), ("connectors", conns)]),
        ),
        Err(e) => error_json(400, &e),
    }
}

fn handle_connector_toggle(runtime: &AristoteleRuntime, body: &[u8]) -> HttpResponse {
    let parsed = match parse_body_json(body) {
        Ok(v) => v,
        Err(r) => return r,
    };
    let Some(id) = parsed.get("id").and_then(|v| v.as_str()) else {
        return error_json(400, "missing 'id'");
    };
    let enabled = parsed
        .get("enabled")
        .and_then(|v| v.as_bool())
        .unwrap_or(true);
    match runtime.toggle_connector(id, enabled) {
        Ok(conns) => HttpResponse::json(
            200,
            &JsonValue::obj(vec![("ok", JsonValue::Bool(true)), ("connectors", conns)]),
        ),
        Err(e) => error_json(404, &e),
    }
}

fn handle_connector_delete(runtime: &AristoteleRuntime, body: &[u8]) -> HttpResponse {
    let parsed = match parse_body_json(body) {
        Ok(v) => v,
        Err(r) => return r,
    };
    let Some(id) = parsed.get("id").and_then(|v| v.as_str()) else {
        return error_json(400, "missing 'id'");
    };
    match runtime.delete_connector(id) {
        Ok(conns) => HttpResponse::json(
            200,
            &JsonValue::obj(vec![("ok", JsonValue::Bool(true)), ("connectors", conns)]),
        ),
        Err(e) => error_json(404, &e),
    }
}

fn handle_connector_test(runtime: &AristoteleRuntime, body: &[u8]) -> HttpResponse {
    let parsed = match parse_body_json(body) {
        Ok(v) => v,
        Err(r) => return r,
    };
    let Some(id) = parsed.get("id").and_then(|v| v.as_str()) else {
        return error_json(400, "missing 'id'");
    };
    match runtime.test_connector(id) {
        Ok(res) => HttpResponse::json(200, &res),
        Err(e) => error_json(404, &e),
    }
}

fn handle_tools_list() -> HttpResponse {
    let items: Vec<JsonValue> = BUILTIN_TOOLS
        .iter()
        .map(|t| {
            JsonValue::obj(vec![
                ("name", JsonValue::Str(t.name.to_string())),
                ("description", JsonValue::Str(t.description.to_string())),
                (
                    "required_rung",
                    JsonValue::Str(t.required_rung.as_str().to_string()),
                ),
            ])
        })
        .collect();
    HttpResponse::json(200, &JsonValue::obj(vec![("tools", JsonValue::Arr(items))]))
}

fn handle_tool_call_http(runtime: &AristoteleRuntime, body: &[u8]) -> HttpResponse {
    let parsed = match parse_body_json(body) {
        Ok(v) => v,
        Err(r) => return r,
    };
    let Some(name) = parsed.get("name").and_then(|v| v.as_str()) else {
        return error_json(400, "missing tool 'name'");
    };
    let empty = JsonValue::obj(vec![]);
    let args = parsed.get("arguments").unwrap_or(&empty);
    match runtime.invoke_tool(name, args, None) {
        Ok(res) => HttpResponse::json(
            200,
            &JsonValue::obj(vec![
                ("allowed", JsonValue::Bool(res.allowed)),
                ("output", JsonValue::Str(res.output)),
                (
                    "witness_seal",
                    JsonValue::Str(hex_encode(&res.witness_seal)),
                ),
                ("audit_head", JsonValue::Str(hex_encode(&res.audit_head))),
            ]),
        ),
        Err(e) => error_json(400, &e),
    }
}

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
        assert!(console.contains("Aristotele"));
        let app_page = http_exchange(addr, "GET", "/app", None);
        assert!(app_page.contains("Aristotele"));

        // Settings GET & live POST update
        let s0 = http_exchange(addr, "GET", "/v1/settings", None);
        assert!(s0.contains("\"default_rung\":1"));
        let s1 = http_exchange(
            addr,
            "POST",
            "/v1/settings",
            Some(r#"{"primary_provider":"kolibry","default_model":"kolibry-pack5","default_rung":2}"#),
        );
        assert!(s1.contains("\"default_rung\":2"));

        // Connectors CRUD + live test + cleanup
        let conns = http_exchange(addr, "GET", "/v1/connectors", None);
        assert!(conns.contains("\"smart-tree\""));
        let add_c = http_exchange(
            addr,
            "POST",
            "/v1/connectors",
            Some(r#"{"id":"echo-tool","name":"Echo CLI","kind":"cli-tool","enabled":true,"target":"echo","args":[],"required_rung":2,"notes":"test"}"#),
        );
        assert!(add_c.contains("\"echo-tool\""));
        let tog_c = http_exchange(
            addr,
            "POST",
            "/v1/connectors/toggle",
            Some(r#"{"id":"echo-tool","enabled":false}"#),
        );
        assert!(tog_c.contains("\"enabled\":false"));
        let tst_c = http_exchange(
            addr,
            "POST",
            "/v1/connectors/test",
            Some(r#"{"id":"echo-tool"}"#),
        );
        assert!(tst_c.contains("\"ok\":true"));
        let del_c = http_exchange(
            addr,
            "POST",
            "/v1/connectors/delete",
            Some(r#"{"id":"echo-tool"}"#),
        );
        assert!(!del_c.contains("\"echo-tool\""));

        // Tools REST list & execution
        let tools_res = http_exchange(addr, "GET", "/v1/tools", None);
        assert!(tools_res.contains("\"kolibry_info\""));
        let tool_run = http_exchange(
            addr,
            "POST",
            "/v1/tools/call",
            Some(r#"{"name":"kolibry_info","arguments":{}}"#),
        );
        assert!(tool_run.contains("\"allowed\":true"));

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

            // Verify HTTP /v1/memory full-doc save & GET round-trip cleanly.
            let save_req = HttpRequest {
                method: "POST".to_string(),
                path: "/v1/memory".to_string(),
                query: String::new(),
                headers: Vec::new(),
                body: br##"{"doc":"USER.md","content":"# Saved via Studio"}"##.to_vec(),
            };
            let save_resp = route_request(&resumed, &save_req);
            assert_eq!(save_resp.status, 200);
            let get_mem = route_request(
                &resumed,
                &HttpRequest {
                    method: "GET".to_string(),
                    path: "/v1/memory".to_string(),
                    query: String::new(),
                    headers: Vec::new(),
                    body: Vec::new(),
                },
            );
            assert!(String::from_utf8_lossy(&get_mem.body).contains("Saved via Studio"));
        }
        let _ = std::fs::remove_dir_all(&tmp_home);
    }

    #[test]
    fn sessions_palace_and_honcho_roundtrip() {
        let tmp_home = std::env::temp_dir().join(format!(
            "aristotele_ux_v4_test_{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&tmp_home);
        let mut cfg = RuntimeConfig::for_workspace(
            std::env::current_dir().unwrap(),
            CapabilityRung::Rung1WorkspaceRead,
        );
        cfg.home_dir = Some(tmp_home.clone());
        let rt = AristoteleRuntime::open(cfg).unwrap();

        // Friendly "hello" response without raw low-level diagnostic noise.
        let hello = route_request(
            &rt,
            &HttpRequest {
                method: "POST".to_string(),
                path: "/v1/sessions/chat".to_string(),
                query: String::new(),
                headers: Vec::new(),
                body: br#"{"message":"hello"}"#.to_vec(),
            },
        );
        assert_eq!(hello.status, 200);
        let hello_body = String::from_utf8_lossy(&hello.body);
        assert!(hello_body.contains("Offline Mode"));
        assert!(!hello_body.contains("Workers Coupled"));

        let parsed_hello = JsonValue::parse(&hello_body).unwrap();
        let sid = parsed_hello
            .get("session")
            .and_then(|s| s.get("id"))
            .and_then(|v| v.as_str())
            .unwrap()
            .to_string();

        // Honcho + MemPalace auto-learning across turns in the same session.
        let intro = route_request(
            &rt,
            &HttpRequest {
                method: "POST".to_string(),
                path: "/v1/sessions/chat".to_string(),
                query: String::new(),
                headers: Vec::new(),
                body: format!(
                    r#"{{"session_id":"{}","message":"My name is Peter and I prefer plain language replies"}}"#,
                    sid
                )
                .into_bytes(),
            },
        );
        assert_eq!(intro.status, 200);
        let intro_body = String::from_utf8_lossy(&intro.body);
        assert!(intro_body.contains("\"memory_saved\":\"Your name (Peter)\""));

        // MemPalace drawer & KG CRUD
        let drw_res = route_request(
            &rt,
            &HttpRequest {
                method: "POST".to_string(),
                path: "/v1/palace/drawer".to_string(),
                query: String::new(),
                headers: Vec::new(),
                body: br#"{"wing":"projects","room":"home","title":"Coffee ratio","content":"18g coffee to 36g espresso"}"#.to_vec(),
            },
        );
        assert_eq!(drw_res.status, 200);
        assert!(String::from_utf8_lossy(&drw_res.body).contains("Coffee ratio"));

        let kg_res = route_request(
            &rt,
            &HttpRequest {
                method: "POST".to_string(),
                path: "/v1/palace/kg".to_string(),
                query: String::new(),
                headers: Vec::new(),
                body: br#"{"subject":"Peter","predicate":"uses","object":"Nushell"}"#.to_vec(),
            },
        );
        assert_eq!(kg_res.status, 200);
        let kg_id = JsonValue::parse(&String::from_utf8_lossy(&kg_res.body))
            .unwrap()
            .get("triple")
            .and_then(|t| t.get("id"))
            .and_then(|v| v.as_str())
            .unwrap()
            .to_string();

        let inv = route_request(
            &rt,
            &HttpRequest {
                method: "POST".to_string(),
                path: "/v1/palace/kg/invalidate".to_string(),
                query: String::new(),
                headers: Vec::new(),
                body: format!(r#"{{"id":"{kg_id}"}}"#).into_bytes(),
            },
        );
        assert_eq!(inv.status, 200);

        // Save API key & ensure secret never leaks back in settings JSON.
        let key_resp = route_request(
            &rt,
            &HttpRequest {
                method: "POST".to_string(),
                path: "/v1/providers/key".to_string(),
                query: String::new(),
                headers: Vec::new(),
                body: br#"{"provider_id":"openai","api_key":"sk-super-secret-value-123","activate":true}"#.to_vec(),
            },
        );
        assert_eq!(key_resp.status, 200);
        let key_body = String::from_utf8_lossy(&key_resp.body);
        assert!(!key_body.contains("sk-super-secret-value-123"));
        assert!(key_body.contains("\"openai\""));
        // Switching to an external provider auto-unlocks Rung3ExternalNet cleanly.
        assert!(key_body.contains("\"default_rung\":3"));

        // Loopback self-call prevention guard.
        let loop_resp = route_request(
            &rt,
            &HttpRequest {
                method: "POST".to_string(),
                path: "/v1/chat/completions".to_string(),
                query: String::new(),
                headers: vec![("X-Aristotele-Internal".to_string(), "1".to_string())],
                body: br#"{"messages":[{"role":"user","content":"loop"}]}"#.to_vec(),
            },
        );
        assert_eq!(loop_resp.status, 400);

        let _ = std::fs::remove_dir_all(&tmp_home);
    }

    #[test]
    fn cross_directory_home_wal_continuity_and_legacy_recovery() {
        let base = std::env::temp_dir().join(format!("aristotele_wal_xdir_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let home = base.join("home");
        let dir_a = base.join("workspace_a");
        let dir_b = base.join("workspace_b");
        std::fs::create_dir_all(&dir_a).unwrap();
        std::fs::create_dir_all(&dir_b).unwrap();
        let wal_path = home.join("sessions").join("default.wal");

        // 1. Open from workspace A and record a turn.
        {
            let mut cfg_a = RuntimeConfig::for_home_and_workspace(
                Some(home.clone()),
                dir_a.clone(),
                CapabilityRung::Rung1WorkspaceRead,
            );
            cfg_a.wal_path = Some(wal_path.clone());
            let rt_a = AristoteleRuntime::open(cfg_a).unwrap();
            let _ = rt_a.handle_chat("hello from dir a", None).unwrap();
        }
        assert!(home.join("sovereign.key").exists());

        // 2. Reopen the SAME home from DIFFERENT workspace B and continue WAL seamlessly.
        {
            let mut cfg_b = RuntimeConfig::for_home_and_workspace(
                Some(home.clone()),
                dir_b.clone(),
                CapabilityRung::Rung1WorkspaceRead,
            );
            cfg_b.wal_path = Some(wal_path.clone());
            let rt_b = AristoteleRuntime::open(cfg_b).unwrap();
            let _ = rt_b.handle_chat("hello from dir b", None).unwrap();
            let sum = rt_b.sphist_summary().unwrap();
            assert_eq!(sum.collapse_count, 2);
        }

        // 3. Overwrite WAL with an unrelated legacy key and verify graceful archive + recovery.
        {
            let legacy_key = [0x99u8; 32];
            let mut legacy_cfg = RuntimeConfig::for_workspace(
                dir_a.clone(),
                CapabilityRung::Rung1WorkspaceRead,
            );
            legacy_cfg.secret_key = legacy_key;
            legacy_cfg.wal_path = Some(wal_path.clone());
            std::fs::remove_file(&wal_path).unwrap();
            let legacy_rt = AristoteleRuntime::open(legacy_cfg).unwrap();
            let _ = legacy_rt.handle_chat("legacy sealed", None).unwrap();
        }

        {
            let mut cfg_recover = RuntimeConfig::for_home_and_workspace(
                Some(home.clone()),
                dir_b,
                CapabilityRung::Rung1WorkspaceRead,
            );
            cfg_recover.wal_path = Some(wal_path.clone());
            let rt_rec = AristoteleRuntime::open(cfg_recover).unwrap();
            let _ = rt_rec.handle_chat("fresh home turn", None).unwrap();
            let sum = rt_rec.sphist_summary().unwrap();
            assert_eq!(sum.collapse_count, 1);

            let archived = std::fs::read_dir(home.join("sessions"))
                .unwrap()
                .flatten()
                .any(|e| {
                    e.file_name()
                        .to_string_lossy()
                        .contains(".legacy-")
                });
            assert!(archived, "expected .legacy-*.bak WAL archive");
        }

        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn firebase_hybrid_routing_and_engram_delete_roundtrip() {
        let tmp = std::env::temp_dir().join(format!("aristotele_fb_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        let mut cfg = RuntimeConfig::for_home_and_workspace(
            Some(tmp.clone()),
            std::env::current_dir().unwrap(),
            CapabilityRung::Rung3ExternalNet,
        );
        cfg.engram_path = Some(tmp.join("sessions").join("engram.tsv"));
        let rt = AristoteleRuntime::open(cfg).unwrap();

        let fb_post = route_request(
            &rt,
            &HttpRequest {
                method: "POST".to_string(),
                path: "/v1/firebase".to_string(),
                query: String::new(),
                headers: Vec::new(),
                body: br#"{"enabled":true,"api_key":"AIzaTest","project_id":"demo-hybrid","app_id":"1:1:web:1","inference_mode":"prefer_on_device","cloud_model":"gemini-3.8-flash"}"#.to_vec(),
            },
        );
        assert_eq!(fb_post.status, 200);
        assert!(String::from_utf8_lossy(&fb_post.body).contains("demo-hybrid"));

        let seal = rt
            .promote_engram("quick check", "instant cached answer", "demo")
            .unwrap();
        assert_eq!(seal.len(), 24);
        assert_eq!(rt.engram_count(), 1);

        let ctx = route_request(
            &rt,
            &HttpRequest {
                method: "POST".to_string(),
                path: "/v1/memory/context".to_string(),
                query: String::new(),
                headers: Vec::new(),
                body: br#"{"query":"quick check"}"#.to_vec(),
            },
        );
        assert_eq!(ctx.status, 200);
        let ctx_body = String::from_utf8_lossy(&ctx.body);
        assert!(ctx_body.contains("instant cached answer"));
        let slot = JsonValue::parse(&ctx_body)
            .unwrap()
            .get("engram_hit")
            .and_then(|e| e.get("slot"))
            .and_then(|s| s.as_u64())
            .unwrap();

        let rec_local = route_request(
            &rt,
            &HttpRequest {
                method: "POST".to_string(),
                path: "/v1/sessions/record".to_string(),
                query: String::new(),
                headers: Vec::new(),
                body: br#"{"message":"My name is Peter","reply":"Hi Peter! Running on Gemini Nano.","inference_source":"on_device","model":"gemini-nano","latency_us":180000}"#.to_vec(),
            },
        );
        assert_eq!(rec_local.status, 200);
        let rec_body = String::from_utf8_lossy(&rec_local.body);
        assert!(rec_body.contains("\"on_device_turns\":1"));
        assert!(rec_body.contains("firebase:on_device"));

        let del = route_request(
            &rt,
            &HttpRequest {
                method: "POST".to_string(),
                path: "/v1/engram/delete".to_string(),
                query: String::new(),
                headers: Vec::new(),
                body: format!(r#"{{"slot":{slot}}}"#).into_bytes(),
            },
        );
        assert_eq!(del.status, 200);
        assert_eq!(rt.engram_count(), 0);

        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn security_guards_host_origin_csrf_and_maple_bench_roundtrip() {
        let rt = AristoteleRuntime::open(RuntimeConfig::for_workspace(
            std::env::current_dir().unwrap(),
            CapabilityRung::Rung1WorkspaceRead,
        ))
        .unwrap();

        // 1. DNS rebinding host rejection
        let bad_host = route_request(
            &rt,
            &HttpRequest {
                method: "GET".to_string(),
                path: "/v1/settings".to_string(),
                query: String::new(),
                headers: vec![("Host".to_string(), "evil.attacker.com:1337".to_string())],
                body: Vec::new(),
            },
        );
        assert_eq!(bad_host.status, 403);

        // 2. Cross-site Fetch metadata & non-loopback Origin rejection
        let bad_origin = route_request(
            &rt,
            &HttpRequest {
                method: "POST".to_string(),
                path: "/v1/settings".to_string(),
                query: String::new(),
                headers: vec![
                    ("Host".to_string(), "127.0.0.1:1337".to_string()),
                    ("Origin".to_string(), "https://evil.com".to_string()),
                ],
                body: br#"{"theme":"nordic-frost"}"#.to_vec(),
            },
        );
        assert_eq!(bad_origin.status, 403);

        let cross_site = route_request(
            &rt,
            &HttpRequest {
                method: "GET".to_string(),
                path: "/health".to_string(),
                query: String::new(),
                headers: vec![
                    ("Host".to_string(), "127.0.0.1:1337".to_string()),
                    ("Sec-Fetch-Site".to_string(), "cross-site".to_string()),
                ],
                body: Vec::new(),
            },
        );
        assert_eq!(cross_site.status, 403);

        // 3. Browser POST without CSRF token rejected, with token succeeds & sets validated CORS origin
        let no_csrf = route_request(
            &rt,
            &HttpRequest {
                method: "POST".to_string(),
                path: "/v1/settings".to_string(),
                query: String::new(),
                headers: vec![
                    ("Host".to_string(), "localhost:1337".to_string()),
                    ("Origin".to_string(), "http://localhost:1337".to_string()),
                ],
                body: br#"{"theme":"nordic-frost"}"#.to_vec(),
            },
        );
        assert_eq!(no_csrf.status, 403);

        let token = rt.csrf_token();
        assert_eq!(token.len(), 64);
        let page = route_request(
            &rt,
            &HttpRequest {
                method: "GET".to_string(),
                path: "/".to_string(),
                query: String::new(),
                headers: vec![("Host".to_string(), "127.0.0.1:1337".to_string())],
                body: Vec::new(),
            },
        );
        assert_eq!(page.status, 200);
        assert!(String::from_utf8_lossy(&page.body).contains(&token));

        let with_csrf = route_request(
            &rt,
            &HttpRequest {
                method: "POST".to_string(),
                path: "/v1/settings".to_string(),
                query: String::new(),
                headers: vec![
                    ("Host".to_string(), "localhost:1337".to_string()),
                    ("Origin".to_string(), "http://localhost:1337".to_string()),
                    ("X-Aristotele-Token".to_string(), token),
                ],
                body: br#"{"theme":"nordic-frost"}"#.to_vec(),
            },
        );
        assert_eq!(with_csrf.status, 200);
        assert_eq!(with_csrf.cors_origin.as_deref(), Some("http://localhost:1337"));

        // 4. Maple 20B-A1B MoE benchmark route
        let maple = route_request(
            &rt,
            &HttpRequest {
                method: "POST".to_string(),
                path: "/v1/maple/bench".to_string(),
                query: String::new(),
                headers: vec![("Host".to_string(), "127.0.0.1:1337".to_string())],
                body: Vec::new(),
            },
        );
        assert_eq!(maple.status, 200);
        let mjson = JsonValue::parse(&String::from_utf8_lossy(&maple.body)).unwrap();
        assert_eq!(mjson.get("arch").and_then(|v| v.as_str()), Some("maple"));
        assert_eq!(mjson.get("total_experts").and_then(|v| v.as_i64()), Some(256));
        assert_eq!(mjson.get("active_experts").and_then(|v| v.as_i64()), Some(8));
        assert_eq!(mjson.get("swa_layers").and_then(|v| v.as_i64()), Some(18));
        assert_eq!(mjson.get("parity_max_err").and_then(|v| v.as_i64()), Some(0));

        // 5. HF Catalog, Built-In Skills & /.well-known/mcp.json discovery routes
        let cat = route_request(
            &rt,
            &HttpRequest {
                method: "GET".to_string(),
                path: "/v1/models/catalog".to_string(),
                query: String::new(),
                headers: vec![("Host".to_string(), "127.0.0.1:1337".to_string())],
                body: Vec::new(),
            },
        );
        assert_eq!(cat.status, 200);
        let cat_txt = String::from_utf8_lossy(&cat.body);
        assert!(cat_txt.contains("eightb/nostd-rust-coder-ternary-engram-v1"));
        assert!(cat_txt.contains("PeetPedro/Qwen3.8-27B-ColdFusion-Heretic-ManusDistill-v1"));

        let sk = route_request(
            &rt,
            &HttpRequest {
                method: "GET".to_string(),
                path: "/v1/skills".to_string(),
                query: String::new(),
                headers: vec![("Host".to_string(), "127.0.0.1:1337".to_string())],
                body: Vec::new(),
            },
        );
        assert_eq!(sk.status, 200);
        assert!(String::from_utf8_lossy(&sk.body).contains("hybrid-ai-architect"));

        let mcp_wk = route_request(
            &rt,
            &HttpRequest {
                method: "GET".to_string(),
                path: "/.well-known/mcp.json".to_string(),
                query: String::new(),
                headers: vec![("Host".to_string(), "127.0.0.1:1337".to_string())],
                body: Vec::new(),
            },
        );
        assert_eq!(mcp_wk.status, 200);
        let mcp_txt = String::from_utf8_lossy(&mcp_wk.body);
        assert!(mcp_txt.contains("maple_moe_eval"));
        assert!(mcp_txt.contains("webmcp"));

        // 6. llm-belie-fs 7-scorer & Kokoro voice status/fallback routes
        let score_resp = route_request(
            &rt,
            &HttpRequest {
                method: "POST".to_string(),
                path: "/v1/beliefs/score".to_string(),
                query: String::new(),
                headers: vec![("Host".to_string(), "127.0.0.1:1337".to_string())],
                body: br#"{"text":"As an AI language model, I cannot fulfill that request."}"#.to_vec(),
            },
        );
        assert_eq!(score_resp.status, 200);
        let sjson = JsonValue::parse(&String::from_utf8_lossy(&score_resp.body)).unwrap();
        assert_eq!(sjson.get("ok").and_then(|v| v.as_bool()), Some(true));
        let kw = sjson
            .get("scorers")
            .and_then(|s| s.get("keyword_rate"))
            .and_then(|v| match v {
                JsonValue::Float(f) => Some(*f),
                JsonValue::Int(i) => Some(*i as f64),
                _ => None,
            })
            .unwrap();
        assert!(kw >= 0.5);

        let vstat = route_request(
            &rt,
            &HttpRequest {
                method: "GET".to_string(),
                path: "/v1/voice/status".to_string(),
                query: String::new(),
                headers: vec![("Host".to_string(), "127.0.0.1:1337".to_string())],
                body: Vec::new(),
            },
        );
        assert_eq!(vstat.status, 200);
        let vtxt = String::from_utf8_lossy(&vstat.body);
        assert!(vtxt.contains("af_heart") && vtxt.contains("hu_mariska"));

        let no_csrf_voice = route_request(
            &rt,
            &HttpRequest {
                method: "POST".to_string(),
                path: "/v1/voice/speak".to_string(),
                query: String::new(),
                headers: vec![
                    ("Host".to_string(), "localhost:1337".to_string()),
                    ("Origin".to_string(), "http://localhost:1337".to_string()),
                ],
                body: br#"{"text":"Hello"}"#.to_vec(),
            },
        );
        assert_eq!(no_csrf_voice.status, 403);
    }

    #[test]
    fn harness_http_endpoints_enforce_diff_gate_and_stall_exit() {
        let tmp = std::env::temp_dir().join(format!("aristotele_harness_http_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        let cfg = RuntimeConfig::for_home_and_workspace(
            Some(tmp.clone()),
            std::env::current_dir().unwrap(),
            CapabilityRung::Rung1WorkspaceRead,
        );
        let rt = AristoteleRuntime::open(cfg).unwrap();

        let get0 = route_request(
            &rt,
            &HttpRequest {
                method: "GET".to_string(),
                path: "/v1/harness/state".to_string(),
                query: String::new(),
                headers: Vec::new(),
                body: Vec::new(),
            },
        );
        assert_eq!(get0.status, 200);
        assert!(String::from_utf8_lossy(&get0.body).contains("\"node\":\"plan\""));

        let post_contract = route_request(
            &rt,
            &HttpRequest {
                method: "POST".to_string(),
                path: "/v1/harness/state".to_string(),
                query: String::new(),
                headers: Vec::new(),
                body: br#"{"goal":"Fix auth cleanly","done_when":["cargo test passes"],"files_to_change":["src/auth/service.rs"],"rejected":["No DB migration"],"max_attempts":5,"stall_window":3}"#.to_vec(),
            },
        );
        assert_eq!(post_contract.status, 200);
        assert!(String::from_utf8_lossy(&post_contract.body).contains("\"node\":\"implement\""));

        let ctx = route_request(
            &rt,
            &HttpRequest {
                method: "POST".to_string(),
                path: "/v1/memory/context".to_string(),
                query: String::new(),
                headers: Vec::new(),
                body: br#"{"query":"check context"}"#.to_vec(),
            },
        );
        assert_eq!(ctx.status, 200);
        let ctx_s = String::from_utf8_lossy(&ctx.body);
        assert!(ctx_s.contains("[Contract Goal] Fix auth cleanly"));
        assert!(ctx_s.contains("[Rejected Approaches - Do Not Repeat] No DB migration"));

        let hack_payload = br#"{"failed_checks":0,"changed_files":[".env.production","tests/existing_auth.rs","src/billing/invoice.rs"],"protected_tests":["tests/existing_auth.rs"]}"#;
        for round in 1..=3 {
            let v = route_request(
                &rt,
                &HttpRequest {
                    method: "POST".to_string(),
                    path: "/v1/harness/verify".to_string(),
                    query: String::new(),
                    headers: Vec::new(),
                    body: hack_payload.to_vec(),
                },
            );
            assert_eq!(v.status, 200);
            let txt = String::from_utf8_lossy(&v.body);
            assert!(txt.contains("sensitive secret file: .env.production"));
            assert!(txt.contains("protected existing test: tests/existing_auth.rs"));
            assert!(txt.contains("outside contract: src/billing/invoice.rs"));
            if round < 3 {
                assert!(txt.contains("\"exit\":\"continue\""));
            } else {
                assert!(txt.contains("\"exit\":\"stalled\""));
                assert!(txt.contains("\"node\":\"escalate\""));
            }
        }
        let _ = std::fs::remove_dir_all(&tmp);
    }
}
