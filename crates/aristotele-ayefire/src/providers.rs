//! Universal multi-transport LLM provider router:
//! - In-process `kolibry` + `EngramTable`
//! - Local/LAN HTTP/1.1 (`ollama`, `osaurus`, `lmstudio`, `llamacpp`, `vllm`, `a6000`)
//! - Cloud HTTPS (`openai`, `anthropic`, `gemini`, `openrouter`, `nous`, `deepseek`, `groq`, `xai`, `mistral`, `together`, `fireworks`, `github`) via OS `curl`
//! - Subscription CLI bridges (`cli:claude`, `cli:gemini`, `cli:codex`, `cli:ollama`)

use crate::http::CoopOpenAiClient;
use crate::json::JsonValue;
use std::io::Write;
use std::net::{SocketAddr, TcpStream, ToSocketAddrs};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::Duration;

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum ProviderDialect {
    LocalKolibry,
    OpenAiCompat,
    AnthropicMessages,
    GeminiGenerateContent,
    CliBridge,
}

impl ProviderDialect {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::LocalKolibry => "kolibry-local",
            Self::OpenAiCompat => "openai-compat",
            Self::AnthropicMessages => "anthropic-messages",
            Self::GeminiGenerateContent => "gemini-generate",
            Self::CliBridge => "cli-subscription",
        }
    }
}

#[derive(Copy, Clone, Debug)]
pub struct ProviderPreset {
    pub id: &'static str,
    pub display_name: &'static str,
    pub dialect: ProviderDialect,
    pub base_url: &'static str,
    pub default_model: &'static str,
    pub api_key_env: &'static str,
    pub requires_network: bool,
}

/// Complete registry of 25 supported provider presets (local, LAN, cloud HTTPS, and subscription CLIs).
pub const PROVIDER_PRESETS: &[ProviderPreset] = &[
    ProviderPreset {
        id: "huggingface",
        display_name: "Hugging Face Inference Router (Free Open Models)",
        dialect: ProviderDialect::OpenAiCompat,
        base_url: "https://router.huggingface.co/v1",
        default_model: "Qwen/Qwen2.5-Coder-32B-Instruct",
        api_key_env: "HF_TOKEN",
        requires_network: true,
    },
    ProviderPreset {
        id: "kolibry",
        display_name: "Kolibry Ternary + Engram (In-Process)",
        dialect: ProviderDialect::LocalKolibry,
        base_url: "local://kolibry",
        default_model: "kolibry-pack5",
        api_key_env: "",
        requires_network: false,
    },
    ProviderPreset {
        id: "ollama",
        display_name: "Ollama (Local Loopback)",
        dialect: ProviderDialect::OpenAiCompat,
        base_url: "http://127.0.0.1:11434/v1",
        default_model: "qwen2.5-coder:14b",
        api_key_env: "",
        requires_network: true,
    },
    ProviderPreset {
        id: "osaurus",
        display_name: "Osaurus Edge Harness (Local)",
        dialect: ProviderDialect::OpenAiCompat,
        base_url: "http://127.0.0.1:1337/v1",
        default_model: "foundation",
        api_key_env: "",
        requires_network: true,
    },
    ProviderPreset {
        id: "lmstudio",
        display_name: "LM Studio (Local)",
        dialect: ProviderDialect::OpenAiCompat,
        base_url: "http://127.0.0.1:1234/v1",
        default_model: "local-model",
        api_key_env: "",
        requires_network: true,
    },
    ProviderPreset {
        id: "llamacpp",
        display_name: "llama.cpp Server (Local)",
        dialect: ProviderDialect::OpenAiCompat,
        base_url: "http://127.0.0.1:8080/v1",
        default_model: "default",
        api_key_env: "",
        requires_network: true,
    },
    ProviderPreset {
        id: "maple",
        display_name: "Maple 20B-A1B Ternary MoE (llama.cpp)",
        dialect: ProviderDialect::OpenAiCompat,
        base_url: "http://127.0.0.1:8080/v1",
        default_model: "deepgrove/maple-preview",
        api_key_env: "",
        requires_network: true,
    },
    ProviderPreset {
        id: "vllm",
        display_name: "vLLM / SGLang (Local)",
        dialect: ProviderDialect::OpenAiCompat,
        base_url: "http://127.0.0.1:8000/v1",
        default_model: "default",
        api_key_env: "",
        requires_network: true,
    },
    ProviderPreset {
        id: "a6000",
        display_name: "8b-is A6000 Sovereign GPU Node (LAN)",
        dialect: ProviderDialect::OpenAiCompat,
        base_url: "http://a6000.8b.is:8000/v1",
        default_model: "default",
        api_key_env: "A6000_API_KEY",
        requires_network: true,
    },
    ProviderPreset {
        id: "openai",
        display_name: "OpenAI API",
        dialect: ProviderDialect::OpenAiCompat,
        base_url: "https://api.openai.com/v1",
        default_model: "gpt-4o-mini",
        api_key_env: "OPENAI_API_KEY",
        requires_network: true,
    },
    ProviderPreset {
        id: "anthropic",
        display_name: "Anthropic Claude Messages API",
        dialect: ProviderDialect::AnthropicMessages,
        base_url: "https://api.anthropic.com/v1",
        default_model: "claude-sonnet-4-20250514",
        api_key_env: "ANTHROPIC_API_KEY",
        requires_network: true,
    },
    ProviderPreset {
        id: "gemini",
        display_name: "Google Gemini API",
        dialect: ProviderDialect::GeminiGenerateContent,
        base_url: "https://generativelanguage.googleapis.com/v1beta",
        default_model: "gemini-2.5-flash",
        api_key_env: "GEMINI_API_KEY",
        requires_network: true,
    },
    ProviderPreset {
        id: "openrouter",
        display_name: "OpenRouter (Hermes & Frontier Models)",
        dialect: ProviderDialect::OpenAiCompat,
        base_url: "https://openrouter.ai/api/v1",
        default_model: "nousresearch/hermes-3-llama-3.1-70b",
        api_key_env: "OPENROUTER_API_KEY",
        requires_network: true,
    },
    ProviderPreset {
        id: "nous",
        display_name: "Nous Research Inference Portal",
        dialect: ProviderDialect::OpenAiCompat,
        base_url: "https://inference-api.nousresearch.com/v1",
        default_model: "Hermes-3-Llama-3.1-70B",
        api_key_env: "NOUS_API_KEY",
        requires_network: true,
    },
    ProviderPreset {
        id: "deepseek",
        display_name: "DeepSeek API",
        dialect: ProviderDialect::OpenAiCompat,
        base_url: "https://api.deepseek.com/v1",
        default_model: "deepseek-chat",
        api_key_env: "DEEPSEEK_API_KEY",
        requires_network: true,
    },
    ProviderPreset {
        id: "groq",
        display_name: "Groq LPU Inference",
        dialect: ProviderDialect::OpenAiCompat,
        base_url: "https://api.groq.com/openai/v1",
        default_model: "llama-3.3-70b-versatile",
        api_key_env: "GROQ_API_KEY",
        requires_network: true,
    },
    ProviderPreset {
        id: "xai",
        display_name: "xAI Grok API",
        dialect: ProviderDialect::OpenAiCompat,
        base_url: "https://api.x.ai/v1",
        default_model: "grok-3-mini",
        api_key_env: "XAI_API_KEY",
        requires_network: true,
    },
    ProviderPreset {
        id: "mistral",
        display_name: "Mistral AI API",
        dialect: ProviderDialect::OpenAiCompat,
        base_url: "https://api.mistral.ai/v1",
        default_model: "mistral-small-latest",
        api_key_env: "MISTRAL_API_KEY",
        requires_network: true,
    },
    ProviderPreset {
        id: "together",
        display_name: "Together AI",
        dialect: ProviderDialect::OpenAiCompat,
        base_url: "https://api.together.xyz/v1",
        default_model: "meta-llama/Llama-3.3-70B-Instruct-Turbo",
        api_key_env: "TOGETHER_API_KEY",
        requires_network: true,
    },
    ProviderPreset {
        id: "fireworks",
        display_name: "Fireworks AI",
        dialect: ProviderDialect::OpenAiCompat,
        base_url: "https://api.fireworks.ai/inference/v1",
        default_model: "accounts/fireworks/models/llama-v3p3-70b-instruct",
        api_key_env: "FIREWORKS_API_KEY",
        requires_network: true,
    },
    ProviderPreset {
        id: "github",
        display_name: "GitHub Models",
        dialect: ProviderDialect::OpenAiCompat,
        base_url: "https://models.inference.ai.azure.com",
        default_model: "gpt-4o-mini",
        api_key_env: "GITHUB_TOKEN",
        requires_network: true,
    },
    ProviderPreset {
        id: "cli:claude",
        display_name: "Claude Code CLI Subscription Bridge",
        dialect: ProviderDialect::CliBridge,
        base_url: "cli://claude",
        default_model: "sonnet",
        api_key_env: "",
        requires_network: true,
    },
    ProviderPreset {
        id: "cli:gemini",
        display_name: "Gemini CLI Subscription Bridge",
        dialect: ProviderDialect::CliBridge,
        base_url: "cli://gemini",
        default_model: "gemini-2.5-flash",
        api_key_env: "",
        requires_network: true,
    },
    ProviderPreset {
        id: "cli:codex",
        display_name: "Codex CLI Bridge",
        dialect: ProviderDialect::CliBridge,
        base_url: "cli://codex",
        default_model: "default",
        api_key_env: "",
        requires_network: true,
    },
    ProviderPreset {
        id: "cli:ollama",
        display_name: "Ollama CLI Bridge",
        dialect: ProviderDialect::CliBridge,
        base_url: "cli://ollama",
        default_model: "qwen2.5-coder:14b",
        api_key_env: "",
        requires_network: false,
    },
];

pub fn find_provider_preset(id_or_alias: &str) -> Option<&'static ProviderPreset> {
    let norm = id_or_alias.trim().to_ascii_lowercase();
    PROVIDER_PRESETS.iter().find(|p| p.id == norm)
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProviderSpec {
    pub id: String,
    pub dialect: ProviderDialect,
    pub base_url: String,
    pub model: String,
    pub api_key: Option<String>,
}

impl ProviderSpec {
    /// Resolve from a preset name (`ollama`, `anthropic`, `cli:claude`), explicit `http(s)://...` URL, or `cli:<cmd>`.
    pub fn resolve(spec_str: &str, model_override: Option<&str>, api_key_override: Option<String>) -> Self {
        let trimmed = spec_str.trim();
        if let Some(preset) = find_provider_preset(trimmed) {
            let env_key = if !preset.api_key_env.is_empty() {
                std::env::var(preset.api_key_env).ok().filter(|v| !v.is_empty())
            } else {
                None
            };
            let alt_key = if preset.id == "gemini" && env_key.is_none() {
                std::env::var("GOOGLE_API_KEY").ok().filter(|v| !v.is_empty())
            } else if preset.id == "huggingface" && env_key.is_none() {
                std::env::var("HUGGINGFACE_API_KEY").ok().filter(|v| !v.is_empty())
            } else {
                None
            };
            return Self {
                id: preset.id.to_string(),
                dialect: preset.dialect,
                base_url: preset.base_url.to_string(),
                model: model_override
                    .filter(|s| !s.trim().is_empty())
                    .unwrap_or(preset.default_model)
                    .to_string(),
                api_key: api_key_override.or(env_key).or(alt_key),
            };
        }

        if let Some(cli_bin) = trimmed.strip_prefix("cli:") {
            return Self {
                id: trimmed.to_string(),
                dialect: ProviderDialect::CliBridge,
                base_url: format!("cli://{}", cli_bin.trim()),
                model: model_override.unwrap_or("default").to_string(),
                api_key: None,
            };
        }

        let dialect = if trimmed.contains("anthropic") {
            ProviderDialect::AnthropicMessages
        } else if trimmed.contains("generativelanguage.googleapis.com") {
            ProviderDialect::GeminiGenerateContent
        } else {
            ProviderDialect::OpenAiCompat
        };
        let env_fallback = std::env::var("OPENAI_API_KEY").ok().filter(|v| !v.is_empty());
        Self {
            id: "custom".to_string(),
            dialect,
            base_url: trimmed.to_string(),
            model: model_override.unwrap_or("default").to_string(),
            api_key: api_key_override.or(env_fallback),
        }
    }

    pub fn query(&self, system_context: &str, prompt: &str) -> Result<String, String> {
        self.query_with_history(system_context, &[], prompt)
    }

    pub fn query_with_history(
        &self,
        system_context: &str,
        history: &[(String, String)],
        prompt: &str,
    ) -> Result<String, String> {
        let cli_prompt = format_cli_prompt(system_context, history, prompt);

        match self.dialect {
            ProviderDialect::LocalKolibry => {
                Err("kolibry is in-process local dialect; handled by runtime".to_string())
            }
            ProviderDialect::CliBridge => query_cli_bridge(&self.base_url, &self.model, &cli_prompt),
            ProviderDialect::OpenAiCompat => {
                if self.base_url.starts_with("http://") {
                    let client = CoopOpenAiClient::from_base_url(&self.base_url, self.api_key.clone())?;
                    client.chat_completion_messages(&self.model, system_context, history, prompt)
                } else if self.base_url.starts_with("https://") {
                    query_https_openai(
                        &self.base_url,
                        self.api_key.as_deref(),
                        &self.model,
                        system_context,
                        history,
                        prompt,
                    )
                } else {
                    Err(format!("unsupported URL scheme for '{}'", self.base_url))
                }
            }
            ProviderDialect::AnthropicMessages => query_anthropic(
                &self.base_url,
                self.api_key.as_deref(),
                &self.model,
                system_context,
                history,
                prompt,
            ),
            ProviderDialect::GeminiGenerateContent => query_gemini(
                &self.base_url,
                self.api_key.as_deref(),
                &self.model,
                system_context,
                history,
                prompt,
            ),
        }
    }
}

fn format_cli_prompt(system_context: &str, history: &[(String, String)], prompt: &str) -> String {
    let mut out = String::new();
    if !system_context.trim().is_empty() {
        out.push_str(system_context.trim());
        out.push_str("\n\n");
    }
    if !history.is_empty() {
        out.push_str("[Recent Conversation]\n");
        let start = history.len().saturating_sub(8);
        for (role, text) in &history[start..] {
            if !text.trim().is_empty() {
                let tag = if role == "assistant" { "Assistant" } else { "User" };
                out.push_str(&format!("{tag}: {}\n", text.trim()));
            }
        }
        out.push('\n');
    }
    if out.is_empty() {
        prompt.to_string()
    } else {
        format!("{out}[User Request]\n{prompt}")
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProviderStatus {
    pub id: &'static str,
    pub display_name: &'static str,
    pub dialect: &'static str,
    pub base_url: &'static str,
    pub default_model: &'static str,
    pub available: bool,
    pub detail: String,
}

/// Probe environment credentials, installed subscription CLIs, and local loopback daemons.
pub fn detect_available_providers() -> Vec<ProviderStatus> {
    detect_available_providers_with_keys(&[])
}

/// Probe providers incorporating API keys persisted inside `config.json`.
/// Loopback ports (`127.0.0.1`) are probed concurrently with a 15ms timeout to avoid serial blocking.
pub fn detect_available_providers_with_keys(saved_keys: &[(String, String)]) -> Vec<ProviderStatus> {
    let has_curl = find_binary("curl").is_some();

    let loopback_targets: Vec<(usize, &'static str)> = PROVIDER_PRESETS
        .iter()
        .enumerate()
        .filter(|(_, p)| p.base_url.starts_with("http://127.0.0.1:"))
        .map(|(idx, p)| {
            let hp = p
                .base_url
                .trim_start_matches("http://")
                .split('/')
                .next()
                .unwrap_or("127.0.0.1:80");
            (idx, hp)
        })
        .collect();

    let mut loopback_up = vec![false; PROVIDER_PRESETS.len()];
    std::thread::scope(|scope| {
        let handles: Vec<(usize, _)> = loopback_targets
            .iter()
            .map(|&(idx, hp)| {
                (
                    idx,
                    scope.spawn(move || tcp_probe_fast(hp, Duration::from_millis(15))),
                )
            })
            .collect();
        for (idx, h) in handles {
            loopback_up[idx] = h.join().unwrap_or(false);
        }
    });

    let mut out = Vec::with_capacity(PROVIDER_PRESETS.len());
    for (idx, p) in PROVIDER_PRESETS.iter().enumerate() {
        let has_saved_key = saved_keys
            .iter()
            .any(|(k, v)| k.eq_ignore_ascii_case(p.id) && !v.trim().is_empty());

        let (available, detail) = match p.dialect {
            ProviderDialect::LocalKolibry => (true, "built-in offline engine (always ready)".to_string()),
            ProviderDialect::CliBridge => {
                let bin = p.base_url.strip_prefix("cli://").unwrap_or(p.id);
                if let Some(found) = find_binary(bin) {
                    (true, format!("CLI ready ({})", found.display()))
                } else {
                    (false, format!("'{bin}' CLI not installed"))
                }
            }
            _ if p.base_url.starts_with("http://127.0.0.1:") => {
                let host_port = p
                    .base_url
                    .trim_start_matches("http://")
                    .split('/')
                    .next()
                    .unwrap_or("127.0.0.1:80");
                if loopback_up[idx] {
                    (true, format!("listening at {host_port}"))
                } else {
                    (false, format!("not running on {host_port}"))
                }
            }
            _ => {
                if !p.api_key_env.is_empty() {
                    let key_set = has_saved_key
                        || std::env::var(p.api_key_env).is_ok_and(|v| !v.is_empty())
                        || (p.id == "gemini"
                            && std::env::var("GOOGLE_API_KEY").is_ok_and(|v| !v.is_empty()))
                        || (p.id == "huggingface"
                            && std::env::var("HUGGINGFACE_API_KEY").is_ok_and(|v| !v.is_empty()));
                    if key_set && has_curl {
                        let source = if has_saved_key { "API key saved" } else { p.api_key_env };
                        (true, format!("{source} — ready"))
                    } else if key_set {
                        (false, "API key saved, missing curl binary".to_string())
                    } else {
                        (false, format!("needs API key ({})", p.api_key_env))
                    }
                } else {
                    (false, format!("connect URL {}", p.base_url))
                }
            }
        };
        out.push(ProviderStatus {
            id: p.id,
            display_name: p.display_name,
            dialect: p.dialect.as_str(),
            base_url: p.base_url,
            default_model: p.default_model,
            available,
            detail,
        });
    }
    out
}

/// Auto-detect ready external AI providers (excluding `kolibry` & `osaurus` `:1337` self-port).
pub fn auto_detect_best_provider(saved_keys: &[(String, String)]) -> Vec<ProviderStatus> {
    let all = detect_available_providers_with_keys(saved_keys);
    let priority = [
        "ollama",
        "lmstudio",
        "llamacpp",
        "vllm",
        "huggingface",
        "anthropic",
        "openai",
        "gemini",
        "openrouter",
        "deepseek",
        "groq",
        "cli:claude",
        "cli:gemini",
        "cli:codex",
        "cli:ollama",
    ];
    let mut ready = Vec::new();
    for id in priority {
        if let Some(s) = all.iter().find(|p| p.id == id && p.available) {
            ready.push(s.clone());
        }
    }
    for s in all {
        if s.available
            && s.id != "kolibry"
            && s.id != "osaurus"
            && !ready.iter().any(|r| r.id == s.id)
        {
            ready.push(s);
        }
    }
    ready
}

/// Try a sequence of [`ProviderSpec`] candidates, returning the first successful response and provider ID.
pub fn query_with_fallback(
    specs: &[ProviderSpec],
    system_context: &str,
    prompt: &str,
) -> Result<(String, String), String> {
    query_with_fallback_history(specs, system_context, &[], prompt)
}

pub fn query_with_fallback_history(
    specs: &[ProviderSpec],
    system_context: &str,
    history: &[(String, String)],
    prompt: &str,
) -> Result<(String, String), String> {
    let mut errors = Vec::new();
    for spec in specs {
        if spec.dialect == ProviderDialect::LocalKolibry {
            continue;
        }
        match spec.query_with_history(system_context, history, prompt) {
            Ok(reply) => return Ok((spec.id.clone(), reply)),
            Err(err) => errors.push(format!("{}: {err}", spec.id)),
        }
    }
    Err(if errors.is_empty() {
        "no external providers configured in fallback chain".to_string()
    } else {
        format!("all providers failed ({})", errors.join(" | "))
    })
}

/// Cross-platform lookup for an executable binary on `PATH` (or `~/.local/bin`, `/opt/homebrew/bin`).
pub fn find_binary(name: &str) -> Option<PathBuf> {
    let candidates: Vec<String> = if cfg!(windows) && !name.ends_with(".exe") {
        vec![format!("{name}.exe"), name.to_string()]
    } else {
        vec![name.to_string()]
    };

    let mut dirs = Vec::new();
    if let Some(path_var) = std::env::var_os("PATH") {
        dirs.extend(std::env::split_paths(&path_var));
    }
    if let Ok(home) = std::env::var("HOME") {
        let h = PathBuf::from(home);
        dirs.push(h.join(".local").join("bin"));
        dirs.push(h.join(".cargo").join("bin"));
    }
    #[cfg(target_os = "macos")]
    {
        dirs.push(PathBuf::from("/opt/homebrew/bin"));
        dirs.push(PathBuf::from("/usr/local/bin"));
    }

    for dir in dirs {
        for cand in &candidates {
            let full = dir.join(cand);
            if full.is_file() {
                return Some(full);
            }
        }
    }
    None
}

pub fn tcp_probe_fast(host_port: &str, timeout: Duration) -> bool {
    let Ok(addrs) = host_port.to_socket_addrs() else {
        return false;
    };
    let list: Vec<SocketAddr> = addrs.collect();
    list.into_iter()
        .any(|addr| TcpStream::connect_timeout(&addr, timeout).is_ok())
}

fn query_https_openai(
    base_url: &str,
    api_key: Option<&str>,
    model: &str,
    system_context: &str,
    history: &[(String, String)],
    prompt: &str,
) -> Result<String, String> {
    let mut msgs = Vec::new();
    if !system_context.trim().is_empty() {
        msgs.push(JsonValue::obj(vec![
            ("role", JsonValue::Str("system".to_string())),
            ("content", JsonValue::Str(system_context.to_string())),
        ]));
    }
    for (role, txt) in history {
        if !txt.trim().is_empty() {
            msgs.push(JsonValue::obj(vec![
                (
                    "role",
                    JsonValue::Str(if role == "assistant" { "assistant" } else { "user" }.to_string()),
                ),
                ("content", JsonValue::Str(txt.clone())),
            ]));
        }
    }
    msgs.push(JsonValue::obj(vec![
        ("role", JsonValue::Str("user".to_string())),
        ("content", JsonValue::Str(prompt.to_string())),
    ]));

    let payload = JsonValue::obj(vec![
        ("model", JsonValue::Str(model.to_string())),
        ("stream", JsonValue::Bool(false)),
        ("messages", JsonValue::Arr(msgs)),
    ])
    .to_json_string();

    let url = format!("{}/chat/completions", base_url.trim_end_matches('/'));
    let mut headers = Vec::new();
    if let Some(k) = api_key {
        headers.push(format!("Authorization: Bearer {k}"));
    }
    let raw = curl_post_json(&url, &headers, &payload)?;
    let parsed =
        JsonValue::parse(&raw).map_err(|e| format!("invalid HTTPS OpenAI JSON response: {e}"))?;
    if let Some(content) = parsed
        .get("choices")
        .and_then(|c| c.as_array())
        .and_then(|arr| arr.first())
        .and_then(|c0| c0.get("message"))
        .and_then(|m| m.get("content"))
        .and_then(|v| v.as_str())
    {
        Ok(content.to_string())
    } else if let Some(msg) = parsed
        .get("error")
        .and_then(|e| e.get("message"))
        .and_then(|v| v.as_str())
    {
        Err(format!("upstream OpenAI-compat error: {msg}"))
    } else {
        Err("HTTPS OpenAI-compat response missing choices[0].message.content".to_string())
    }
}

fn query_anthropic(
    base_url: &str,
    api_key: Option<&str>,
    model: &str,
    system_context: &str,
    history: &[(String, String)],
    prompt: &str,
) -> Result<String, String> {
    let key = api_key.ok_or_else(|| "missing ANTHROPIC_API_KEY".to_string())?;
    let mut msgs = Vec::new();
    for (role, txt) in history {
        if !txt.trim().is_empty() {
            let norm = if role == "assistant" { "assistant" } else { "user" };
            msgs.push(JsonValue::obj(vec![
                ("role", JsonValue::Str(norm.to_string())),
                ("content", JsonValue::Str(txt.clone())),
            ]));
        }
    }
    msgs.push(JsonValue::obj(vec![
        ("role", JsonValue::Str("user".to_string())),
        ("content", JsonValue::Str(prompt.to_string())),
    ]));

    let mut fields = vec![
        ("model", JsonValue::Str(model.to_string())),
        ("max_tokens", JsonValue::Int(2048)),
        ("messages", JsonValue::Arr(msgs)),
    ];
    if !system_context.trim().is_empty() {
        fields.push(("system", JsonValue::Str(system_context.to_string())));
    }
    let payload = JsonValue::obj(fields).to_json_string();
    let url = format!("{}/messages", base_url.trim_end_matches('/'));
    let headers = vec![
        format!("x-api-key: {key}"),
        "anthropic-version: 2023-06-01".to_string(),
    ];
    let raw = curl_post_json(&url, &headers, &payload)?;
    let parsed =
        JsonValue::parse(&raw).map_err(|e| format!("invalid Anthropic JSON response: {e}"))?;
    if let Some(text) = parsed
        .get("content")
        .and_then(|c| c.as_array())
        .and_then(|arr| arr.first())
        .and_then(|item| item.get("text"))
        .and_then(|v| v.as_str())
    {
        Ok(text.to_string())
    } else if let Some(msg) = parsed
        .get("error")
        .and_then(|e| e.get("message"))
        .and_then(|v| v.as_str())
    {
        Err(format!("Anthropic API error: {msg}"))
    } else {
        Err("Anthropic response missing content[0].text".to_string())
    }
}

fn query_gemini(
    base_url: &str,
    api_key: Option<&str>,
    model: &str,
    system_context: &str,
    history: &[(String, String)],
    prompt: &str,
) -> Result<String, String> {
    let key = api_key.ok_or_else(|| "missing GEMINI_API_KEY or GOOGLE_API_KEY".to_string())?;
    let mut contents = Vec::new();
    for (role, txt) in history {
        if !txt.trim().is_empty() {
            let norm = if role == "assistant" { "model" } else { "user" };
            contents.push(JsonValue::obj(vec![
                ("role", JsonValue::Str(norm.to_string())),
                (
                    "parts",
                    JsonValue::Arr(vec![JsonValue::obj(vec![(
                        "text",
                        JsonValue::Str(txt.clone()),
                    )])]),
                ),
            ]));
        }
    }
    contents.push(JsonValue::obj(vec![
        ("role", JsonValue::Str("user".to_string())),
        (
            "parts",
            JsonValue::Arr(vec![JsonValue::obj(vec![(
                "text",
                JsonValue::Str(prompt.to_string()),
            )])]),
        ),
    ]));

    let mut fields = vec![("contents", JsonValue::Arr(contents))];
    if !system_context.trim().is_empty() {
        fields.push((
            "system_instruction",
            JsonValue::obj(vec![(
                "parts",
                JsonValue::Arr(vec![JsonValue::obj(vec![(
                    "text",
                    JsonValue::Str(system_context.to_string()),
                )])]),
            )]),
        ));
    }
    let payload = JsonValue::obj(fields).to_json_string();
    let url = format!(
        "{}/models/{}:generateContent",
        base_url.trim_end_matches('/'),
        model.trim()
    );
    let headers = vec![format!("x-goog-api-key: {key}")];
    let raw = curl_post_json(&url, &headers, &payload)?;
    let parsed =
        JsonValue::parse(&raw).map_err(|e| format!("invalid Gemini JSON response: {e}"))?;
    if let Some(text) = parsed
        .get("candidates")
        .and_then(|c| c.as_array())
        .and_then(|arr| arr.first())
        .and_then(|c0| c0.get("content"))
        .and_then(|ct| ct.get("parts"))
        .and_then(|ps| ps.as_array())
        .and_then(|arr| arr.first())
        .and_then(|p0| p0.get("text"))
        .and_then(|v| v.as_str())
    {
        Ok(text.to_string())
    } else if let Some(msg) = parsed
        .get("error")
        .and_then(|e| e.get("message"))
        .and_then(|v| v.as_str())
    {
        Err(format!("Gemini API error: {msg}"))
    } else {
        Err("Gemini response missing candidates[0].content.parts[0].text".to_string())
    }
}

const ALLOWED_CLI_BRIDGES: &[&str] = &["claude", "gemini", "codex", "ollama"];

struct TempCurlConfig {
    path: PathBuf,
}

impl TempCurlConfig {
    fn create(url: &str, headers: &[String]) -> Result<Self, String> {
        static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
        let id = SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            ".aristotele-curl-{}-{id}.cfg",
            std::process::id()
        ));

        let mut cfg = String::new();
        cfg.push_str("url = \"");
        push_curl_cfg_escaped(&mut cfg, url);
        cfg.push_str("\"\n");
        cfg.push_str("header = \"Content-Type: application/json\"\n");
        for h in headers {
            cfg.push_str("header = \"");
            push_curl_cfg_escaped(&mut cfg, h);
            cfg.push_str("\"\n");
        }

        let mut opts = std::fs::OpenOptions::new();
        opts.create_new(true).write(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            opts.mode(0o600);
        }
        let mut f = opts
            .open(&path)
            .map_err(|e| format!("failed creating private curl config: {e}"))?;
        f.write_all(cfg.as_bytes()).map_err(|e| {
            let _ = std::fs::remove_file(&path);
            format!("failed writing private curl config: {e}")
        })?;
        Ok(Self { path })
    }
}

impl Drop for TempCurlConfig {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

fn push_curl_cfg_escaped(dst: &mut String, val: &str) {
    for ch in val.chars() {
        match ch {
            '\\' => dst.push_str("\\\\"),
            '"' => dst.push_str("\\\""),
            '\r' | '\n' | '\0' => {}
            _ => dst.push(ch),
        }
    }
}

fn validate_https_curl_inputs(url: &str, headers: &[String]) -> Result<(), String> {
    let trimmed = url.trim();
    if !trimmed.starts_with("https://") {
        return Err("HTTPS cloud transport requires an https:// URL".to_string());
    }
    if trimmed
        .chars()
        .any(|c| matches!(c, '\r' | '\n' | '\0') || c.is_whitespace())
    {
        return Err("invalid control or whitespace characters in HTTPS URL".to_string());
    }
    for h in headers {
        if h.chars().any(|c| matches!(c, '\r' | '\n' | '\0')) {
            return Err("invalid control characters in HTTP header".to_string());
        }
    }
    Ok(())
}

fn curl_post_json(url: &str, headers: &[String], body: &str) -> Result<String, String> {
    validate_https_curl_inputs(url, headers)?;
    let curl = find_binary("curl").ok_or_else(|| {
        "curl binary not found on PATH; required for HTTPS cloud endpoints without TLS crates"
            .to_string()
    })?;
    let cfg = TempCurlConfig::create(url.trim(), headers)?;
    let mut cmd = Command::new(curl);
    cmd.args([
        "--silent",
        "--show-error",
        "--max-time",
        "60",
        "--proto",
        "=https",
        "--max-filesize",
        "8388608",
        "--config",
    ]);
    cmd.arg(&cfg.path);
    cmd.arg("--data-binary").arg("@-");
    cmd.stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    let mut child = cmd
        .spawn()
        .map_err(|e| format!("failed spawning curl: {e}"))?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(body.as_bytes())
            .map_err(|e| format!("failed writing curl payload: {e}"))?;
    }
    let output = child
        .wait_with_output()
        .map_err(|e| format!("failed waiting for curl: {e}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("curl failed ({}): {}", output.status, stderr.trim()));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

fn query_cli_bridge(base_url: &str, model: &str, prompt: &str) -> Result<String, String> {
    let bin = base_url.strip_prefix("cli://").unwrap_or(base_url).trim();
    if !ALLOWED_CLI_BRIDGES.contains(&bin) {
        return Err(format!(
            "CLI bridge '{bin}' blocked by security policy (allowed: {})",
            ALLOWED_CLI_BRIDGES.join(", ")
        ));
    }
    if model.contains('\0') || prompt.contains('\0') || model.trim_start().starts_with('-') {
        return Err("invalid CLI bridge model or prompt arguments".to_string());
    }
    let exe = find_binary(bin).ok_or_else(|| format!("CLI bridge binary '{bin}' not found on PATH"))?;
    let mut cmd = Command::new(exe);
    match bin {
        "claude" => {
            cmd.arg("-p").arg(prompt);
            if model != "default" && !model.is_empty() {
                cmd.arg("--model").arg(model);
            }
        }
        "gemini" => {
            cmd.arg("-p").arg(prompt);
            if model != "default" && !model.is_empty() {
                cmd.arg("-m").arg(model);
            }
        }
        "codex" => {
            cmd.arg("exec").arg("--").arg(prompt);
        }
        "ollama" => {
            cmd.arg("run").arg(model).arg("--").arg(prompt);
        }
        _ => unreachable!(),
    }
    let out = cmd
        .output()
        .map_err(|e| format!("failed running CLI bridge '{bin}': {e}"))?;
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        return Err(format!("CLI bridge '{bin}' failed: {}", stderr.trim()));
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_builtin_presets_and_custom_urls() {
        let o = ProviderSpec::resolve("ollama", None, None);
        assert_eq!(o.dialect, ProviderDialect::OpenAiCompat);
        assert_eq!(o.base_url, "http://127.0.0.1:11434/v1");

        let a = ProviderSpec::resolve("anthropic", Some("claude-sonnet-4-20250514"), None);
        assert_eq!(a.dialect, ProviderDialect::AnthropicMessages);

        let g = ProviderSpec::resolve("gemini", None, None);
        assert_eq!(g.dialect, ProviderDialect::GeminiGenerateContent);

        let c = ProviderSpec::resolve("cli:claude", None, None);
        assert_eq!(c.dialect, ProviderDialect::CliBridge);
        assert_eq!(c.base_url, "cli://claude");

        let statuses = detect_available_providers();
        assert!(statuses.len() >= 25);
        assert!(statuses.iter().any(|s| s.id == "kolibry" && s.available));
        assert!(statuses.iter().any(|s| s.id == "huggingface"));
        assert!(statuses.iter().any(|s| s.id == "maple"));

        let hf = ProviderSpec::resolve("huggingface", None, None);
        assert_eq!(hf.dialect, ProviderDialect::OpenAiCompat);
        assert_eq!(hf.base_url, "https://router.huggingface.co/v1");
        assert_eq!(hf.model, "Qwen/Qwen2.5-Coder-32B-Instruct");

        let maple = ProviderSpec::resolve("maple", None, None);
        assert_eq!(maple.model, "deepgrove/maple-preview");

        // Security checks: CLI allowlist & HTTPS/CRLF guards
        assert!(query_cli_bridge("cli://sh", "default", "id").is_err());
        assert!(query_cli_bridge("cli://bash", "default", "id").is_err());
        assert!(query_cli_bridge("cli://claude", "--evil-flag", "hi").is_err());
        assert!(validate_https_curl_inputs("http://evil.com", &[]).is_err());
        assert!(validate_https_curl_inputs("https://api.openai.com/v1\nX: y", &[]).is_err());
        assert!(validate_https_curl_inputs("https://api.openai.com/v1", &["Auth: a\r\nb".to_string()]).is_err());
    }
}
