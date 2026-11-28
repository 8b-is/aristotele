//! OS-agnostic jailed workspace tools executed only behind `honest-auth` capability rungs.

use crate::ecosystem::probe_ecosystem;
use crate::json::JsonValue;
use crate::memory::{MemoryStore, PolicyConfig};
use crate::providers::{ProviderSpec, detect_available_providers, find_binary};
use aristotele_engine::KolibryEngine;
use aristotele_spherepop::CapabilityRung;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const MAX_READ_FILE_BYTES: u64 = 4 * 1024 * 1024;
pub const MAX_TOOL_OUTPUT_BYTES: usize = 16 * 1024;

/// Reject direct reads/searches on credential or private key paths (Lethal Trifecta defense).
pub fn is_sensitive_path(path: &Path) -> bool {
    let fname = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if fname == ".env"
        || fname.starts_with(".env.")
        || fname.ends_with(".pem")
        || fname.ends_with(".key")
        || fname == "id_rsa"
        || fname == "id_ed25519"
        || fname == "credentials.json"
        || (fname.contains("firebase-adminsdk") && fname.ends_with(".json"))
    {
        return true;
    }
    let comps: Vec<String> = path
        .components()
        .map(|c| c.as_os_str().to_string_lossy().to_ascii_lowercase())
        .collect();
    comps
        .windows(2)
        .any(|w| w[0] == ".aristotele" && w[1] == "secrets")
}

/// Redact common private key blocks / API tokens and cap output at a clean UTF-8 boundary.
pub fn sanitize_and_cap_tool_output(raw: &str, max_bytes: usize) -> String {
    let mut redacted = String::with_capacity(raw.len());
    let mut rest = raw;
    while let Some(start) = rest.find("-----BEGIN ") {
        redacted.push_str(&rest[..start]);
        let after = &rest[start..];
        if let Some(hdr_end) = after.find("-----") {
            let after_hdr = &after[hdr_end..];
            if after.lines().next().unwrap_or("").contains("PRIVATE KEY")
                && let Some(end_rel) = after_hdr.find("-----END ")
                && let Some(tail_rel) = after_hdr[end_rel..].find("-----")
            {
                let close_end = end_rel + tail_rel + 5;
                let total_skip = (hdr_end + close_end).min(after.len());
                redacted.push_str("[REDACTED_PRIVATE_KEY]");
                rest = &after[total_skip..];
                continue;
            }
        }
        redacted.push_str("-----BEGIN ");
        rest = &rest[start + 11..];
    }
    redacted.push_str(rest);

    let prefixes: &[(&str, usize)] = &[
        ("sk-ant-", 20),
        ("sk-", 20),
        ("hf_", 16),
        ("ghp_", 20),
        ("xoxb-", 16),
        ("xoxp-", 16),
        ("xoxa-", 16),
        ("xoxr-", 16),
        ("xoxs-", 16),
    ];

    let bytes = redacted.as_bytes();
    let mut out = String::with_capacity(redacted.len());
    let mut i = 0usize;
    while i < bytes.len() {
        let mut matched: Option<(usize, usize)> = None;
        let prev_ok =
            i == 0 || (!bytes[i - 1].is_ascii_alphanumeric() && bytes[i - 1] != b'-' && bytes[i - 1] != b'_');
        if prev_ok {
            for &(pfx, min_len) in prefixes {
                if bytes[i..].starts_with(pfx.as_bytes()) {
                    let mut j = i + pfx.len();
                    while j < bytes.len()
                        && (bytes[j].is_ascii_alphanumeric() || bytes[j] == b'_' || bytes[j] == b'-')
                    {
                        j += 1;
                    }
                    if j - i >= min_len {
                        matched = Some((i, j));
                        break;
                    }
                }
            }
        }
        if let Some((_, end)) = matched {
            out.push_str("[REDACTED_SECRET]");
            i = end;
        } else {
            let ch = redacted[i..].chars().next().unwrap_or('\0');
            out.push(ch);
            i += ch.len_utf8();
        }
    }

    if out.len() <= max_bytes {
        return out;
    }
    let suffix = "\n...[truncated by harness: output exceeded 16 KiB attention budget]";
    let budget = max_bytes.saturating_sub(suffix.len());
    let mut end = budget.min(out.len());
    while end > 0 && !out.is_char_boundary(end) {
        end -= 1;
    }
    out.truncate(end);
    out.push_str(suffix);
    out
}

#[derive(Copy, Clone, Debug)]
pub struct ToolSpec {
    pub name: &'static str,
    pub description: &'static str,
    pub required_rung: CapabilityRung,
    pub input_schema_json: &'static str,
}

/// Complete registry of built-in Aristotele MCP tools ordered by capability rung.
pub const BUILTIN_TOOLS: &[ToolSpec] = &[
    ToolSpec {
        name: "engram_lookup",
        description: "Probe O(1) hash-addressed Engram memory for pinned direct-execution responses.",
        required_rung: CapabilityRung::Rung0ReadOnly,
        input_schema_json: r#"{"type":"object","properties":{"query":{"type":"string"}},"required":["query"]}"#,
    },
    ToolSpec {
        name: "sphist_status",
        description: "Inspect SPHIST/1 append-only audit head, state hash, and refusal counts.",
        required_rung: CapabilityRung::Rung0ReadOnly,
        input_schema_json: r#"{"type":"object","properties":{}}"#,
    },
    ToolSpec {
        name: "kolibry_info",
        description: "Report OS, CPU ISA, active Metal/CUDA/PM4 GPU backend, and thread count.",
        required_rung: CapabilityRung::Rung0ReadOnly,
        input_schema_json: r#"{"type":"object","properties":{}}"#,
    },
    ToolSpec {
        name: "memory_read",
        description: "Read default persistent memory documents (MEMORY.md, USER.md, or SOUL.md).",
        required_rung: CapabilityRung::Rung0ReadOnly,
        input_schema_json: r#"{"type":"object","properties":{"doc":{"type":"string"}}}"#,
    },
    ToolSpec {
        name: "memory_search",
        description: "Search persistent memory docs and synthesized SKILL.md cards.",
        required_rung: CapabilityRung::Rung0ReadOnly,
        input_schema_json: r#"{"type":"object","properties":{"query":{"type":"string"}},"required":["query"]}"#,
    },
    ToolSpec {
        name: "providers_status",
        description: "Report all supported local, LAN, cloud HTTPS, and CLI subscription providers.",
        required_rung: CapabilityRung::Rung0ReadOnly,
        input_schema_json: r#"{"type":"object","properties":{}}"#,
    },
    ToolSpec {
        name: "ecosystem_probe",
        description: "Inspect wired 8b-is projects (kolibry, ospop, smart-tree, smart-vault, crabcc, RustyNanoKVM, etc.).",
        required_rung: CapabilityRung::Rung0ReadOnly,
        input_schema_json: r#"{"type":"object","properties":{}}"#,
    },
    ToolSpec {
        name: "memory_write",
        description: "Append a timestamped insight to persistent MEMORY.md.",
        required_rung: CapabilityRung::Rung1WorkspaceRead,
        input_schema_json: r#"{"type":"object","properties":{"section":{"type":"string"},"note":{"type":"string"}},"required":["note"]}"#,
    },
    ToolSpec {
        name: "palace_search",
        description: "Search MemPalace memory drawers by keyword and optional wing.",
        required_rung: CapabilityRung::Rung0ReadOnly,
        input_schema_json: r#"{"type":"object","properties":{"query":{"type":"string"},"wing":{"type":"string"}}}"#,
    },
    ToolSpec {
        name: "palace_add_drawer",
        description: "Store a structured memory drawer in MemPalace under a wing and room.",
        required_rung: CapabilityRung::Rung1WorkspaceRead,
        input_schema_json: r#"{"type":"object","properties":{"wing":{"type":"string"},"room":{"type":"string"},"title":{"type":"string"},"content":{"type":"string"}},"required":["content"]}"#,
    },
    ToolSpec {
        name: "palace_kg_query",
        description: "Query active or historical MemPalace temporal knowledge graph facts.",
        required_rung: CapabilityRung::Rung0ReadOnly,
        input_schema_json: r#"{"type":"object","properties":{"query":{"type":"string"},"include_historical":{"type":"boolean"}}}"#,
    },
    ToolSpec {
        name: "palace_kg_add",
        description: "Add a temporal knowledge graph triple (subject, predicate, object) to MemPalace.",
        required_rung: CapabilityRung::Rung1WorkspaceRead,
        input_schema_json: r#"{"type":"object","properties":{"subject":{"type":"string"},"predicate":{"type":"string"},"object":{"type":"string"}},"required":["subject","predicate","object"]}"#,
    },
    ToolSpec {
        name: "honcho_profile",
        description: "Inspect Honcho user profile, preferred style, dialectic summary, and peer cards.",
        required_rung: CapabilityRung::Rung0ReadOnly,
        input_schema_json: r#"{"type":"object","properties":{}}"#,
    },
    ToolSpec {
        name: "honcho_remember",
        description: "Save a user preference, goal, or fact card in Honcho.",
        required_rung: CapabilityRung::Rung1WorkspaceRead,
        input_schema_json: r#"{"type":"object","properties":{"category":{"type":"string"},"summary":{"type":"string"},"pinned":{"type":"boolean"}},"required":["summary"]}"#,
    },
    ToolSpec {
        name: "workspace_tree",
        description: "List compact depth-limited files inside the jailed workspace directory.",
        required_rung: CapabilityRung::Rung1WorkspaceRead,
        input_schema_json: r#"{"type":"object","properties":{"path":{"type":"string"},"max_depth":{"type":"integer"}}}"#,
    },
    ToolSpec {
        name: "read_file",
        description: "Read a bounded 1-based line range from a file inside the workspace root.",
        required_rung: CapabilityRung::Rung1WorkspaceRead,
        input_schema_json: r#"{"type":"object","properties":{"path":{"type":"string"},"start_line":{"type":"integer"},"end_line":{"type":"integer"}},"required":["path"]}"#,
    },
    ToolSpec {
        name: "search_text",
        description: "Search UTF-8 workspace files for a plain-text substring (case-sensitive).",
        required_rung: CapabilityRung::Rung1WorkspaceRead,
        input_schema_json: r#"{"type":"object","properties":{"query":{"type":"string"},"path":{"type":"string"},"max_matches":{"type":"integer"}},"required":["query"]}"#,
    },
    ToolSpec {
        name: "ospop_inspect",
        description: "Zero-copy header inspection of a GGUF or Safetensors weight container.",
        required_rung: CapabilityRung::Rung1WorkspaceRead,
        input_schema_json: r#"{"type":"object","properties":{"path":{"type":"string"}},"required":["path"]}"#,
    },
    ToolSpec {
        name: "kolibry_eval",
        description: "Execute live CPU ASM & Metal/PM4 1.6-bpw pack5 ternary parity benchmark.",
        required_rung: CapabilityRung::Rung2ToolExec,
        input_schema_json: r#"{"type":"object","properties":{"rows":{"type":"integer"},"cols":{"type":"integer"}}}"#,
    },
    ToolSpec {
        name: "maple_moe_eval",
        description: "Benchmark DeepGrove Maple 20B-A1B ternary MoE (top-8/256 experts, TQ1_0/TQ2_0/pack5 parity).",
        required_rung: CapabilityRung::Rung2ToolExec,
        input_schema_json: r#"{"type":"object","properties":{"hidden_dim":{"type":"integer"},"expert_ffn":{"type":"integer"}}}"#,
    },
    ToolSpec {
        name: "crabcc_query",
        description: "Query workspace code symbols via 8b-is/crabcc fast symbol index if installed.",
        required_rung: CapabilityRung::Rung2ToolExec,
        input_schema_json: r#"{"type":"object","properties":{"query":{"type":"string"}},"required":["query"]}"#,
    },
    ToolSpec {
        name: "run_command",
        description: "Execute a policy-checked program + args array inside workspace (no shell injection).",
        required_rung: CapabilityRung::Rung2ToolExec,
        input_schema_json: r#"{"type":"object","properties":{"program":{"type":"string"},"args":{"type":"array","items":{"type":"string"}}},"required":["program"]}"#,
    },
    ToolSpec {
        name: "coop_llm_query",
        description: "Query any configured provider (OpenAI, Anthropic, Gemini, Ollama, Osaurus, OpenRouter, CLI bridges).",
        required_rung: CapabilityRung::Rung3ExternalNet,
        input_schema_json: r#"{"type":"object","properties":{"prompt":{"type":"string"},"provider":{"type":"string"},"model":{"type":"string"}},"required":["prompt"]}"#,
    },
];

pub fn find_tool_spec(name: &str) -> Option<&'static ToolSpec> {
    BUILTIN_TOOLS.iter().find(|t| t.name == name)
}

#[derive(Clone, Debug)]
pub struct ToolRuntime {
    pub workspace_root: PathBuf,
    pub coop_base_url: Option<String>,
    pub coop_model: Option<String>,
    pub coop_api_key: Option<String>,
    pub memory: Option<MemoryStore>,
    pub policy: PolicyConfig,
}

/// Resolve a user-supplied path strictly within `workspace_root`, blocking `..` escapes.
pub fn resolve_jailed_path(workspace_root: &Path, user_path: &str) -> Result<PathBuf, String> {
    let root = fs::canonicalize(workspace_root)
        .map_err(|e| format!("failed to resolve workspace root {}: {e}", workspace_root.display()))?;
    let trimmed = user_path.trim();
    let joined = if trimmed.is_empty() || trimmed == "." {
        root.clone()
    } else {
        let p = Path::new(trimmed);
        if p.is_absolute() {
            p.to_path_buf()
        } else {
            root.join(p)
        }
    };
    let canon = fs::canonicalize(&joined)
        .map_err(|e| format!("path '{trimmed}' unavailable: {e}"))?;
    if !canon.starts_with(&root) {
        return Err(format!(
            "path traversal refused: '{}' escapes workspace root '{}'",
            canon.display(),
            root.display()
        ));
    }
    Ok(canon)
}

fn resolve_safe_workspace_path(root: &Path, user_path: &str) -> Result<PathBuf, String> {
    let target = resolve_jailed_path(root, user_path)?;
    if is_sensitive_path(&target) {
        return Err(format!(
            "access refused: sensitive secret file '{}' cannot be accessed into agent context",
            target.display()
        ));
    }
    Ok(target)
}

impl ToolRuntime {
    pub fn execute_workspace_or_compute(
        &self,
        name: &str,
        args: &JsonValue,
    ) -> Result<String, String> {
        self.execute_workspace_or_compute_inner(name, args)
            .map(|out| sanitize_and_cap_tool_output(&out, MAX_TOOL_OUTPUT_BYTES))
    }

    fn execute_workspace_or_compute_inner(
        &self,
        name: &str,
        args: &JsonValue,
    ) -> Result<String, String> {
        match name {
            "kolibry_info" => {
                let hw = KolibryEngine::hardware_profile();
                Ok(JsonValue::obj(vec![
                    ("os", JsonValue::Str(hw.os.to_string())),
                    ("arch", JsonValue::Str(hw.arch.to_string())),
                    ("cpu_isa", JsonValue::Str(hw.cpu_isa.to_string())),
                    ("gpu_backend", JsonValue::Str(hw.gpu_backend.to_string())),
                    ("metal_active", JsonValue::Bool(hw.metal_active)),
                    ("cpu_threads", JsonValue::Int(hw.cpu_threads as i64)),
                ])
                .to_json_string())
            }
            "workspace_tree" => {
                let rel = args.get("path").and_then(|v| v.as_str()).unwrap_or(".");
                let max_depth = args
                    .get("max_depth")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(3)
                    .min(6) as usize;
                let target = resolve_safe_workspace_path(&self.workspace_root, rel)?;
                let mut lines = Vec::new();
                collect_tree(&target, &target, 0, max_depth, &mut lines, 200)?;
                Ok(lines.join("\n"))
            }
            "read_file" => {
                let rel = args
                    .get("path")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| "missing required string argument 'path'".to_string())?;
                let target = resolve_safe_workspace_path(&self.workspace_root, rel)?;
                let meta = fs::metadata(&target)
                    .map_err(|e| format!("failed inspecting {}: {e}", target.display()))?;
                if meta.len() > MAX_READ_FILE_BYTES {
                    return Err(format!(
                        "file '{}' exceeds {} MiB read_file safety cap",
                        target.display(),
                        MAX_READ_FILE_BYTES / (1024 * 1024)
                    ));
                }
                let start = args
                    .get("start_line")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(1)
                    .max(1) as usize;
                let end = args
                    .get("end_line")
                    .and_then(|v| v.as_u64())
                    .unwrap_or((start + 199) as u64)
                    .max(start as u64)
                    .min((start + 500) as u64) as usize;
                let content = fs::read_to_string(&target)
                    .map_err(|e| format!("failed reading {}: {e}", target.display()))?;
                let mut out = String::new();
                for (idx, line) in content.lines().enumerate() {
                    let ln = idx + 1;
                    if ln >= start && ln <= end {
                        out.push_str(&format!("{ln}: {line}\n"));
                    }
                    if ln > end {
                        break;
                    }
                }
                Ok(out)
            }
            "search_text" => {
                let query = args
                    .get("query")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| "missing required string argument 'query'".to_string())?;
                if query.is_empty() {
                    return Err("search query must not be empty".to_string());
                }
                let rel = args.get("path").and_then(|v| v.as_str()).unwrap_or(".");
                let max_matches = args
                    .get("max_matches")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(40)
                    .min(100) as usize;
                let target = resolve_safe_workspace_path(&self.workspace_root, rel)?;
                let mut matches = Vec::new();
                search_dir(&target, &target, query, &mut matches, max_matches)?;
                Ok(if matches.is_empty() {
                    "no matches found".to_string()
                } else {
                    matches.join("\n")
                })
            }
            "ospop_inspect" => {
                let rel = args
                    .get("path")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| "missing required string argument 'path'".to_string())?;
                let target = resolve_safe_workspace_path(&self.workspace_root, rel)?;
                let insp = KolibryEngine::inspect_model_file(&target)?;
                Ok(format!(
                    "format={} arch={} maple_moe={} tq1_0={} tq2_0={} tensors={} kv={} file_bytes={} total_tensor_bytes={} samples=[{}]",
                    insp.format,
                    insp.arch,
                    insp.is_maple_moe,
                    insp.tq1_0_tensors,
                    insp.tq2_0_tensors,
                    insp.tensor_count,
                    insp.metadata_kv_count,
                    insp.file_bytes,
                    insp.total_tensor_bytes,
                    insp.sample_tensors.join(", ")
                ))
            }
            "kolibry_eval" => {
                let rows = args
                    .get("rows")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(256)
                    .clamp(8, 4096) as usize;
                let cols = args
                    .get("cols")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(512)
                    .clamp(8, 4096) as usize;
                let res = KolibryEngine::eval_ternary_pack5_probe(rows, cols, 0xA215_707E)?;
                Ok(format!(
                    "shape={}x{} pack5_bytes={} cpu_2bit_us={:.2} cpu_pack5_us={:.2} gpu_pack5_us={:?} parity_max_err={:.5} checksum={}",
                    res.rows,
                    res.cols,
                    res.pack5_bytes,
                    res.cpu_ternary_us,
                    res.cpu_pack5_us,
                    res.gpu_pack5_us,
                    res.parity_max_err,
                    res.scalar_checksum
                ))
            }
            "maple_moe_eval" => {
                let hidden = args
                    .get("hidden_dim")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(512)
                    .clamp(64, 4096) as usize;
                let ffn = args
                    .get("expert_ffn")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(256)
                    .clamp(64, 4096) as usize;
                let res = KolibryEngine::eval_maple_moe_probe(hidden, ffn, 0x27000)?;
                Ok(format!(
                    "arch=maple experts={}/{} swa_global={}:{} sparsity={:.3}% tq1_0_bytes={} tq2_0_bytes={} pack5_bytes={} fp16_bytes={} cpu_pack5_us={:.2} cpu_2bit_us={:.2} parity_max_err={:.5}",
                    res.active_experts,
                    res.total_experts,
                    res.swa_layers,
                    res.global_layers,
                    res.sparsity_pct,
                    res.tq1_0_bytes,
                    res.tq2_0_bytes,
                    res.pack5_bytes,
                    res.fp16_bytes,
                    res.cpu_pack5_us,
                    res.cpu_2bit_us,
                    res.parity_max_err
                ))
            }
            "memory_read" => {
                let doc = args
                    .get("doc")
                    .and_then(|v| v.as_str())
                    .unwrap_or("MEMORY.md");
                let store = self
                    .memory
                    .as_ref()
                    .ok_or_else(|| "default memory store not configured".to_string())?;
                store.read_doc(doc)
            }
            "memory_search" => {
                let query = args
                    .get("query")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| "missing required string argument 'query'".to_string())?;
                let store = self
                    .memory
                    .as_ref()
                    .ok_or_else(|| "default memory store not configured".to_string())?;
                let hits = store.search_memory(query);
                Ok(if hits.is_empty() {
                    "no memory matches found".to_string()
                } else {
                    hits.join("\n")
                })
            }
            "memory_write" => {
                let section = args
                    .get("section")
                    .and_then(|v| v.as_str())
                    .unwrap_or("Verified Insights");
                let note = args
                    .get("note")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| "missing required string argument 'note'".to_string())?;
                let store = self
                    .memory
                    .as_ref()
                    .ok_or_else(|| "default memory store not configured".to_string())?;
                let path = store.append_memory(section, note)?;
                Ok(format!("appended note to {}", path.display()))
            }
            "providers_status" => {
                let items: Vec<JsonValue> = detect_available_providers()
                    .into_iter()
                    .map(|p| {
                        JsonValue::obj(vec![
                            ("id", JsonValue::Str(p.id.to_string())),
                            ("name", JsonValue::Str(p.display_name.to_string())),
                            ("dialect", JsonValue::Str(p.dialect.to_string())),
                            ("model", JsonValue::Str(p.default_model.to_string())),
                            ("available", JsonValue::Bool(p.available)),
                            ("detail", JsonValue::Str(p.detail)),
                        ])
                    })
                    .collect();
                Ok(JsonValue::Arr(items).to_json_string())
            }
            "ecosystem_probe" => {
                let items: Vec<JsonValue> = probe_ecosystem()
                    .into_iter()
                    .map(|e| {
                        JsonValue::obj(vec![
                            ("name", JsonValue::Str(e.name.to_string())),
                            ("repo", JsonValue::Str(e.repo.to_string())),
                            ("wire_mode", JsonValue::Str(e.wire_mode.to_string())),
                            ("in_process", JsonValue::Bool(e.in_process)),
                            (
                                "binary",
                                match e.detected_binary {
                                    Some(p) => JsonValue::Str(p.display().to_string()),
                                    None => JsonValue::Null,
                                },
                            ),
                            ("hint", JsonValue::Str(e.mcp_hint.to_string())),
                        ])
                    })
                    .collect();
                Ok(JsonValue::Arr(items).to_json_string())
            }
            "crabcc_query" => {
                let query = args
                    .get("query")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| "missing required string argument 'query'".to_string())?;
                if query.contains('\0') || query.trim_start().starts_with('-') {
                    return Err("crabcc_query rejected unsafe argument".to_string());
                }
                let crabcc = find_binary("crabcc").ok_or_else(|| {
                    "crabcc binary not found on PATH (install from https://github.com/8b-is/crabcc)"
                        .to_string()
                })?;
                let out = Command::new(crabcc)
                    .arg("--")
                    .arg(query)
                    .current_dir(&self.workspace_root)
                    .output()
                    .map_err(|e| format!("failed spawning crabcc: {e}"))?;
                let combined = format!(
                    "exit_code={}\n{}",
                    out.status.code().unwrap_or(-1),
                    String::from_utf8_lossy(&out.stdout)
                );
                Ok(combined)
            }
            "run_command" => {
                let prog = args
                    .get("program")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| "missing required string argument 'program'".to_string())?;
                self.policy.check_program(prog)?;
                let mut cmd_args = Vec::new();
                if let Some(arr) = args.get("args").and_then(|v| v.as_array()) {
                    for a in arr {
                        let s = a
                            .as_str()
                            .ok_or_else(|| "run_command args must be strings".to_string())?;
                        cmd_args.push(s.to_string());
                    }
                }
                let out = Command::new(prog)
                    .args(&cmd_args)
                    .current_dir(&self.workspace_root)
                    .output()
                    .map_err(|e| format!("failed spawning '{prog}': {e}"))?;
                let stdout = String::from_utf8_lossy(&out.stdout);
                let stderr = String::from_utf8_lossy(&out.stderr);
                let code = out.status.code().unwrap_or(-1);
                let combined = format!("exit_code={code}\n--- stdout ---\n{stdout}\n--- stderr ---\n{stderr}");
                Ok(combined)
            }
            "coop_llm_query" => {
                let prompt = args
                    .get("prompt")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| "missing required string argument 'prompt'".to_string())?;
                let provider_str = args
                    .get("provider")
                    .and_then(|v| v.as_str())
                    .or(self.coop_base_url.as_deref())
                    .ok_or_else(|| {
                        "no provider configured (pass 'provider' arg or --provider <name|url>)"
                            .to_string()
                    })?;
                let model = args
                    .get("model")
                    .and_then(|v| v.as_str())
                    .or(self.coop_model.as_deref());
                let spec = ProviderSpec::resolve(provider_str, model, self.coop_api_key.clone());
                let mem_ctx = self
                    .memory
                    .as_ref()
                    .map(|m| m.build_context_block(1500))
                    .unwrap_or_default();
                spec.query(&mem_ctx, prompt)
            }
            other => Err(format!("unknown tool '{other}'")),
        }
    }
}

fn should_skip_dir(name: &str) -> bool {
    matches!(name, ".git" | "target" | "node_modules" | ".venv")
}

fn collect_tree(
    root: &Path,
    dir: &Path,
    depth: usize,
    max_depth: usize,
    out: &mut Vec<String>,
    limit: usize,
) -> Result<(), String> {
    if out.len() >= limit {
        return Ok(());
    }
    let mut entries: Vec<fs::DirEntry> = fs::read_dir(dir)
        .map_err(|e| format!("read_dir {} failed: {e}", dir.display()))?
        .filter_map(|e| e.ok())
        .collect();
    entries.sort_by_key(|e| e.file_name());

    for entry in entries {
        if out.len() >= limit {
            break;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        let path = entry.path();
        let ft = match entry.file_type() {
            Ok(ft) => ft,
            Err(_) => continue,
        };
        if ft.is_symlink() {
            continue;
        }
        let is_dir = ft.is_dir();
        if is_dir && should_skip_dir(&name) {
            continue;
        }
        if !is_dir && is_sensitive_path(&path) {
            continue;
        }
        let rel = path.strip_prefix(root).unwrap_or(&path);
        let suffix = if is_dir { "/" } else { "" };
        out.push(format!("{}{}", rel.display(), suffix));
        if is_dir && depth + 1 < max_depth {
            collect_tree(root, &path, depth + 1, max_depth, out, limit)?;
        }
    }
    Ok(())
}

fn search_dir(
    root: &Path,
    dir: &Path,
    query: &str,
    out: &mut Vec<String>,
    limit: usize,
) -> Result<(), String> {
    if out.len() >= limit {
        return Ok(());
    }
    let mut entries: Vec<fs::DirEntry> = fs::read_dir(dir)
        .map_err(|e| format!("read_dir {} failed: {e}", dir.display()))?
        .filter_map(|e| e.ok())
        .collect();
    entries.sort_by_key(|e| e.file_name());

    for entry in entries {
        if out.len() >= limit {
            break;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        let path = entry.path();
        let ft = match entry.file_type() {
            Ok(ft) => ft,
            Err(_) => continue,
        };
        if ft.is_symlink() {
            continue;
        }
        if ft.is_dir() {
            if !should_skip_dir(&name) {
                search_dir(root, &path, query, out, limit)?;
            }
        } else if ft.is_file() {
            if is_sensitive_path(&path) {
                continue;
            }
            let meta = match entry.metadata() {
                Ok(m) => m,
                Err(_) => continue,
            };
            if meta.len() > 2 * 1024 * 1024 {
                continue;
            }
            if let Ok(txt) = fs::read_to_string(&path) {
                let rel = path.strip_prefix(root).unwrap_or(&path);
                for (idx, line) in txt.lines().enumerate() {
                    if line.contains(query) {
                        out.push(format!("{}:{}: {}", rel.display(), idx + 1, line.trim()));
                        if out.len() >= limit {
                            return Ok(());
                        }
                    }
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn workspace_jail_blocks_parent_traversal() {
        let root = std::env::current_dir().unwrap();
        assert!(resolve_jailed_path(&root, ".").is_ok());
        assert!(resolve_jailed_path(&root, "../../../../../../etc/passwd").is_err());
    }

    #[test]
    fn workspace_tools_skip_symlinks_and_block_crabcc_flags() {
        let tmp = std::env::temp_dir().join(format!("aristotele_tools_sec_{}", std::process::id()));
        let outside = std::env::temp_dir().join(format!("aristotele_outside_sec_{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        let _ = fs::remove_dir_all(&outside);
        fs::create_dir_all(&tmp).unwrap();
        fs::create_dir_all(&outside).unwrap();
        fs::write(tmp.join("ok.txt"), "needle_safe").unwrap();
        let secret_outside = outside.join("secret.txt");
        fs::write(&secret_outside, "needle_secret").unwrap();

        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(&secret_outside, tmp.join("link_secret.txt")).unwrap();
            assert!(resolve_jailed_path(&tmp, "link_secret.txt").is_err());
            let mut tree = Vec::new();
            collect_tree(&tmp, &tmp, 0, 3, &mut tree, 50).unwrap();
            assert!(!tree.iter().any(|l| l.contains("link_secret.txt")));
            let mut hits = Vec::new();
            search_dir(&tmp, &tmp, "needle_", &mut hits, 50).unwrap();
            assert_eq!(hits.len(), 1);
            assert!(hits[0].contains("ok.txt"));
        }

        let rt = ToolRuntime {
            workspace_root: tmp.clone(),
            coop_base_url: None,
            coop_model: None,
            coop_api_key: None,
            memory: None,
            policy: PolicyConfig::default(),
        };
        let bad = rt.execute_workspace_or_compute(
            "crabcc_query",
            &JsonValue::obj(vec![("query", JsonValue::Str("--help".to_string()))]),
        );
        assert!(bad.is_err());

        fs::write(tmp.join(".env"), "API_KEY=hf_secret12345678901234").unwrap();
        fs::write(tmp.join("firebase-adminsdk-dev.json"), "{\"private_key\":\"x\"}").unwrap();
        let env_denied = rt.execute_workspace_or_compute(
            "read_file",
            &JsonValue::obj(vec![("path", JsonValue::Str(".env".to_string()))]),
        );
        assert!(env_denied.is_err());
        let sdk_denied = rt.execute_workspace_or_compute(
            "read_file",
            &JsonValue::obj(vec![(
                "path",
                JsonValue::Str("firebase-adminsdk-dev.json".to_string()),
            )]),
        );
        assert!(sdk_denied.is_err());

        let dirty = format!(
            concat!(
                "-----BEGIN ",
                "PRIVATE KEY-----\nMIIEvQIBADAN\n-----END ",
                "PRIVATE KEY-----\n",
                "key1=sk-abcdefghijklmnopqrstuvwx key2=hf_abcdef1234567890\n",
                "task-normal-word=ok\n{}"
            ),
            "x".repeat(20_000)
        );
        let cleaned = sanitize_and_cap_tool_output(&dirty, MAX_TOOL_OUTPUT_BYTES);
        assert!(cleaned.len() <= MAX_TOOL_OUTPUT_BYTES);
        assert!(cleaned.contains("[REDACTED_PRIVATE_KEY]"));
        assert!(!cleaned.contains("MIIEvQIBADAN"));
        assert!(!cleaned.contains("sk-abcdefghijklmnopqrstuvwx"));
        assert!(!cleaned.contains("hf_abcdef1234567890"));
        assert!(cleaned.contains("task-normal-word=ok"));
        assert!(cleaned.contains("truncated by harness"));

        let _ = fs::remove_dir_all(&tmp);
        let _ = fs::remove_dir_all(&outside);
    }
}
