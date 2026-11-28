//! Thread-safe sovereign Aristotele runtime uniting BeeHive, SPHIST/1 WAL, Engram, Kolibry, and Tools.

use crate::json::JsonValue;
use crate::mcp::McpStdioClient;
use crate::memory::{ConnectorConfig, MemoryStore, PolicyConfig, default_connectors};
use crate::providers::{
    ProviderDialect, ProviderSpec, find_binary, query_with_fallback, tcp_probe_fast,
};
use crate::tools::{ToolRuntime, find_tool_spec};
use aristotele_beehive::{
    BAND_COOP_LLM, BeeHiveCoordinator, DeliberationRequest, DeliberationStatus, band_name,
    store::EngramStore,
};
use aristotele_engine::KolibryEngine;
use aristotele_hiverl::{TraceEpisode, compact_episode};
use aristotele_spherepop::{
    BeehiveLitanyFrame64, CapabilityRung, CapabilityToken, ReplaySummary, SphistRecord,
    WORKER_ENGRAM, WORKER_GEMMA, WORKER_LATENT, WORKER_LL, WORKER_SPARSE, blake3_hash,
    mint_capability,
    wal::SphistWal,
};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// Runtime configuration used to construct [`AristoteleRuntime`].
#[derive(Clone, Debug)]
pub struct RuntimeConfig {
    pub workspace_root: PathBuf,
    pub home_dir: Option<PathBuf>,
    pub wal_path: Option<PathBuf>,
    pub engram_path: Option<PathBuf>,
    pub max_rung: CapabilityRung,
    pub coop_base_url: Option<String>,
    pub coop_model: Option<String>,
    pub coop_api_key: Option<String>,
    pub fallback_providers: Vec<String>,
    pub secret_key: [u8; 32],
}

impl RuntimeConfig {
    pub fn for_workspace(workspace_root: PathBuf, max_rung: CapabilityRung) -> Self {
        let key_seed = std::env::var("ARISTOTELE_KEY").unwrap_or_else(|_| {
            format!("aristotele-sovereign-seed::{}", workspace_root.display())
        });
        let secret_key = blake3_hash(key_seed.as_bytes());
        Self {
            workspace_root,
            home_dir: None,
            wal_path: None,
            engram_path: None,
            max_rung,
            coop_base_url: None,
            coop_model: None,
            coop_api_key: None,
            fallback_providers: Vec::new(),
            secret_key,
        }
    }
}

#[derive(Clone, Debug)]
pub struct ChatTurnResult {
    pub reply: String,
    pub provider_used: String,
    pub engram_hit: bool,
    pub worker_mask: u8,
    pub winning_band: &'static str,
    pub frame: BeehiveLitanyFrame64,
    pub audit_head: [u8; 24],
    pub world_state_hash: [u8; 24],
    pub latency_us: u64,
}

#[derive(Clone, Debug)]
pub struct ToolCallResult {
    pub allowed: bool,
    pub refused_reason: Option<String>,
    pub output: String,
    pub witness_seal: [u8; 24],
    pub audit_head: [u8; 24],
    pub world_state_hash: [u8; 24],
}

struct RuntimeState {
    secret_key: [u8; 32],
    session_token: CapabilityToken,
    coordinator: BeeHiveCoordinator<65536>,
    wal: Option<SphistWal>,
    engram_path: Option<PathBuf>,
    engrams: EngramStore,
    tools: ToolRuntime,
    fallback_providers: Vec<String>,
    connectors: Vec<ConnectorConfig>,
    episode_seq: u64,
}

/// Live settings update payload applied via TUI, WebApp, or `/v1/settings`.
#[derive(Clone, Debug, Default)]
pub struct SettingsUpdate {
    pub primary_provider: Option<String>,
    pub default_model: Option<String>,
    pub default_rung: Option<u8>,
    pub fallback_providers: Option<Vec<String>>,
    pub denied_programs: Option<Vec<String>>,
    pub allowed_programs: Option<Vec<String>>,
}

/// Thread-safe sovereign assistant controller shared by CLI, HTTP server, and MCP server.
pub struct AristoteleRuntime {
    state: Mutex<RuntimeState>,
}

impl AristoteleRuntime {
    pub fn open(cfg: RuntimeConfig) -> Result<Self, String> {
        let memory = if let Some(ref hd) = cfg.home_dir {
            Some(MemoryStore::open_or_bootstrap(hd.clone())?)
        } else {
            None
        };
        let policy = memory
            .as_ref()
            .map(|m| m.policy.clone())
            .unwrap_or_else(PolicyConfig::default);

        let session_token = mint_capability(&cfg.secret_key, 1, cfg.max_rung, b"*", 0);

        let mut coordinator = BeeHiveCoordinator::<65536>::new();

        // Hydrate prior WAL records across sessions before opening append handle.
        let wal = if let Some(ref p) = cfg.wal_path {
            if p.exists()
                && p.metadata()
                    .map(|m| m.len() > aristotele_spherepop::SPHIST_MAGIC.len() as u64)
                    .unwrap_or(false)
            {
                let (entries, replay_res) = SphistWal::read_all_and_verify(p, &cfg.secret_key)
                    .map_err(|e| format!("failed reading existing WAL {}: {e}", p.display()))?;
                replay_res.map_err(|e| {
                    format!("existing WAL {} failed verification: {e:?}", p.display())
                })?;
                let borrowed: Vec<(SphistRecord, &[u8])> = entries
                    .iter()
                    .map(|e| (e.record, e.payload.as_slice()))
                    .collect();
                coordinator
                    .ledger_mut()
                    .hydrate_from_verified(&borrowed, &cfg.secret_key)
                    .map_err(|e| format!("WAL hydration error: {e:?}"))?;
            }
            Some(
                SphistWal::open_or_create(p)
                    .map_err(|e| format!("failed opening SPHIST/1 WAL {}: {e}", p.display()))?,
            )
        } else {
            None
        };

        let mut engrams = EngramStore::new();
        if let Some(ref ep) = cfg.engram_path {
            let _ = engrams.load_tsv(ep);
        }

        let coop_base_url = cfg.coop_base_url.or_else(|| {
            memory
                .as_ref()
                .filter(|m| m.config.primary_provider != "kolibry")
                .map(|m| m.config.primary_provider.clone())
        });
        let coop_model = cfg.coop_model.or_else(|| {
            memory
                .as_ref()
                .filter(|m| m.config.default_model != "kolibry-pack5")
                .map(|m| m.config.default_model.clone())
        });
        let fallback_providers = if cfg.fallback_providers.is_empty() {
            memory
                .as_ref()
                .map(|m| m.config.fallback_providers.clone())
                .unwrap_or_default()
        } else {
            cfg.fallback_providers
        };

        let connectors = memory
            .as_ref()
            .map(|m| m.connectors.clone())
            .unwrap_or_else(default_connectors);

        let tools = ToolRuntime {
            workspace_root: cfg.workspace_root,
            coop_base_url,
            coop_model,
            coop_api_key: cfg.coop_api_key,
            memory,
            policy,
        };

        Ok(Self {
            state: Mutex::new(RuntimeState {
                secret_key: cfg.secret_key,
                session_token,
                coordinator,
                wal,
                engram_path: cfg.engram_path,
                engrams,
                tools,
                fallback_providers,
                connectors,
                episode_seq: 0,
            }),
        })
    }

    pub fn hardware_profile() -> aristotele_engine::HardwareProfile {
        KolibryEngine::hardware_profile()
    }

    pub fn workspace_root(&self) -> PathBuf {
        self.state.lock().unwrap().tools.workspace_root.clone()
    }

    pub fn secret_key(&self) -> [u8; 32] {
        self.state.lock().unwrap().secret_key
    }

    pub fn session_token(&self) -> CapabilityToken {
        self.state.lock().unwrap().session_token
    }

    pub fn sphist_summary(&self) -> Result<ReplaySummary, String> {
        let guard = self.state.lock().unwrap();
        guard
            .coordinator
            .replay_verify(&guard.secret_key)
            .map_err(|e| format!("SPHIST/1 replay error: {e:?}"))
    }

    pub fn promote_engram(
        &self,
        prompt: &str,
        response: &str,
        skill_name: &str,
    ) -> Result<[u8; 24], String> {
        let mut guard = self.state.lock().unwrap();
        let now_s = epoch_secs();
        let tok = guard.session_token;
        let key = guard.secret_key;
        let outcome = guard.coordinator.deliberate(
            &key,
            &DeliberationRequest {
                prompt,
                required_rung: CapabilityRung::Rung0ReadOnly,
                scope: b"engram_promote",
                token: &tok,
                now_epoch_s: now_s,
                timestamp_ms: epoch_ms(),
                has_coop_llm: false,
                external_engram_hit: false,
            },
        );
        persist_emitted(&mut guard, &outcome, prompt.as_bytes(), b"engram_promote")?;
        if !matches!(outcome.status, DeliberationStatus::Collapsed) {
            return Err("failed to seal witness for Engram promotion".to_string());
        }
        guard
            .engrams
            .promote(
                prompt,
                response,
                skill_name,
                0,
                outcome.final_frame.witness_seal,
            )
            .ok_or_else(|| "Engram table full".to_string())?;
        if let Some(ref ep) = guard.engram_path {
            guard
                .engrams
                .save_tsv(ep)
                .map_err(|e| format!("failed saving Engram TSV: {e}"))?;
        }
        Ok(outcome.final_frame.witness_seal)
    }

    pub fn lookup_engram(&self, prompt: &str) -> Option<(String, String, u32)> {
        let mut guard = self.state.lock().unwrap();
        guard
            .engrams
            .lookup(prompt)
            .map(|r| (r.response, r.skill_name, r.hits))
    }

    pub fn engram_count(&self) -> usize {
        self.state.lock().unwrap().engrams.len()
    }

    pub fn list_engrams_json(&self) -> JsonValue {
        let guard = self.state.lock().unwrap();
        let items = guard
            .engrams
            .entries()
            .into_iter()
            .map(|r| {
                JsonValue::obj(vec![
                    ("slot", JsonValue::Int(r.slot as i64)),
                    ("origin_gen", JsonValue::Int(r.origin_gen as i64)),
                    ("hits", JsonValue::Int(r.hits as i64)),
                    ("skill", JsonValue::Str(r.skill_name.clone())),
                    ("prompt", JsonValue::Str(r.prompt_key.clone())),
                    ("response", JsonValue::Str(r.response.clone())),
                    ("witness_seal", JsonValue::Str(hex_encode(&r.witness_seal))),
                ])
            })
            .collect();
        JsonValue::Arr(items)
    }

    /// Execute one sovereign chat turn through Engram fast-path -> 9-step F_TOSS -> Local/Co-op execution.
    pub fn handle_chat(
        &self,
        prompt: &str,
        requested_rung: Option<CapabilityRung>,
    ) -> Result<ChatTurnResult, String> {
        let start = Instant::now();
        let mut guard = self.state.lock().unwrap();

        let engram_hit_entry = guard.engrams.lookup(prompt);
        let has_coop = guard.tools.coop_base_url.is_some();
        let effective_rung = requested_rung.unwrap_or(CapabilityRung::Rung0ReadOnly);
        let tok = guard.session_token;
        let key = guard.secret_key;

        let outcome = guard.coordinator.deliberate(
            &key,
            &DeliberationRequest {
                prompt,
                required_rung: effective_rung,
                scope: b"chat",
                token: &tok,
                now_epoch_s: epoch_secs(),
                timestamp_ms: epoch_ms(),
                has_coop_llm: has_coop,
                external_engram_hit: engram_hit_entry.is_some(),
            },
        );
        persist_emitted(&mut guard, &outcome, prompt.as_bytes(), b"chat")?;

        let (reply, provider_used) = match outcome.status {
            DeliberationStatus::Refused(reason) => (
                format!("REFUSE (SPHIST/1 invariant enforced): {}", reason.reason_str()),
                "refused".to_string(),
            ),
            DeliberationStatus::LedgerError(err) => {
                return Err(format!("SPHIST/1 ledger error: {err:?}"));
            }
            DeliberationStatus::Collapsed => {
                if let Some(rec) = engram_hit_entry {
                    (rec.response, "engram-o1".to_string())
                } else if has_coop
                    && tok.max_rung >= CapabilityRung::Rung3ExternalNet
                    && (outcome.winning_band == BAND_COOP_LLM
                        || guard.tools.coop_base_url.is_some())
                {
                    let mut chain = Vec::new();
                    if let Some(ref primary) = guard.tools.coop_base_url {
                        let spec = ProviderSpec::resolve(
                            primary,
                            guard.tools.coop_model.as_deref(),
                            guard.tools.coop_api_key.clone(),
                        );
                        if spec.dialect != ProviderDialect::LocalKolibry {
                            chain.push(spec);
                        }
                    }
                    for fb in &guard.fallback_providers {
                        let spec = ProviderSpec::resolve(fb, None, None);
                        if spec.dialect != ProviderDialect::LocalKolibry
                            && !chain.iter().any(|x| x.id == spec.id && x.base_url == spec.base_url)
                        {
                            chain.push(spec);
                        }
                    }
                    let mem_ctx = guard
                        .tools
                        .memory
                        .as_ref()
                        .map(|m| m.build_context_block(1800))
                        .unwrap_or_default();
                    match query_with_fallback(&chain, &mem_ctx, prompt) {
                        Ok((pid, txt)) => (txt, pid),
                        Err(_) => {
                            let hw = KolibryEngine::hardware_profile();
                            (
                                KolibryEngine::synthesize_local_reply(
                                    prompt,
                                    band_name(outcome.winning_band),
                                    &format_worker_mask(outcome.worker_mask),
                                    &hw,
                                ),
                                "kolibry-local-fallback".to_string(),
                            )
                        }
                    }
                } else {
                    let hw = KolibryEngine::hardware_profile();
                    (
                        KolibryEngine::synthesize_local_reply(
                            prompt,
                            band_name(outcome.winning_band),
                            &format_worker_mask(outcome.worker_mask),
                            &hw,
                        ),
                        "kolibry-local".to_string(),
                    )
                }
            }
        };

        guard.episode_seq += 1;
        let _ep_id = guard.episode_seq;
        // Keep compaction path exercised without bloating state on every turn.
        let ep = TraceEpisode {
            episode_id: guard.episode_seq,
            origin_gen: outcome.final_frame.origin_gen,
            witness_valid: matches!(outcome.status, DeliberationStatus::Collapsed),
            exit_code: if matches!(outcome.status, DeliberationStatus::Collapsed) {
                0
            } else {
                1
            },
            prompt,
            logs: &format!(
                "band={} provider={} mask=0x{:02x} witness={}",
                band_name(outcome.winning_band),
                provider_used,
                outcome.worker_mask,
                hex_encode(&outcome.final_frame.witness_seal)
            ),
            tool_calls: "",
            reasoning: &reply,
        };
        let _ = compact_episode(&ep);

        let latency_us = start.elapsed().as_micros().max(1) as u64;
        Ok(ChatTurnResult {
            reply,
            provider_used,
            engram_hit: outcome.engram_hit,
            worker_mask: outcome.worker_mask,
            winning_band: band_name(outcome.winning_band),
            frame: outcome.final_frame,
            audit_head: outcome.audit_head,
            world_state_hash: outcome.world_state_hash,
            latency_us,
        })
    }

    pub fn read_memory_doc(&self, doc: &str) -> Result<String, String> {
        let guard = self.state.lock().unwrap();
        let mem = guard
            .tools
            .memory
            .as_ref()
            .ok_or_else(|| "default memory store not configured".to_string())?;
        mem.read_doc(doc)
    }

    pub fn append_memory_note(&self, section: &str, note: &str) -> Result<PathBuf, String> {
        let guard = self.state.lock().unwrap();
        let mem = guard
            .tools
            .memory
            .as_ref()
            .ok_or_else(|| "default memory store not configured".to_string())?;
        mem.append_memory(section, note)
    }

    pub fn has_memory_store(&self) -> bool {
        self.state.lock().unwrap().tools.memory.is_some()
    }

    pub fn write_memory_doc(&self, doc: &str, content: &str) -> Result<PathBuf, String> {
        let guard = self.state.lock().unwrap();
        let mem = guard
            .tools
            .memory
            .as_ref()
            .ok_or_else(|| "default memory store not configured".to_string())?;
        mem.write_doc(doc, content)
    }

    pub fn search_memory(&self, query: &str) -> Vec<String> {
        let guard = self.state.lock().unwrap();
        guard
            .tools
            .memory
            .as_ref()
            .map(|m| m.search_memory(query))
            .unwrap_or_default()
    }

    pub fn list_skills(&self) -> Vec<String> {
        let guard = self.state.lock().unwrap();
        guard
            .tools
            .memory
            .as_ref()
            .map(|m| m.list_skills())
            .unwrap_or_default()
    }

    pub fn settings_snapshot(&self) -> JsonValue {
        let guard = self.state.lock().unwrap();
        build_settings_json(&guard)
    }

    /// Update provider/model/capability-rung/policy live and persist to `config.json` & `policy.json`.
    pub fn update_settings(&self, upd: SettingsUpdate) -> Result<JsonValue, String> {
        let mut guard = self.state.lock().unwrap();
        if let Some(ref p) = upd.primary_provider {
            let trimmed = p.trim();
            if trimmed == "kolibry" || trimmed.is_empty() {
                guard.tools.coop_base_url = None;
            } else {
                guard.tools.coop_base_url = Some(trimmed.to_string());
            }
            if let Some(ref mut mem) = guard.tools.memory {
                mem.config.primary_provider = if trimmed.is_empty() {
                    "kolibry".to_string()
                } else {
                    trimmed.to_string()
                };
            }
        }
        if let Some(ref m) = upd.default_model {
            let trimmed = m.trim();
            guard.tools.coop_model = if trimmed.is_empty() || trimmed == "kolibry-pack5" {
                None
            } else {
                Some(trimmed.to_string())
            };
            if let Some(ref mut mem) = guard.tools.memory {
                mem.config.default_model = if trimmed.is_empty() {
                    "kolibry-pack5".to_string()
                } else {
                    trimmed.to_string()
                };
            }
        }
        if let Some(r_raw) = upd.default_rung {
            let rung = CapabilityRung::from_u8(r_raw)
                .ok_or_else(|| format!("invalid capability rung {r_raw}; expected 0..=3"))?;
            let key = guard.secret_key;
            guard.session_token = mint_capability(&key, epoch_secs().max(1), rung, b"*", 0);
            if let Some(ref mut mem) = guard.tools.memory {
                mem.config.default_rung = rung as u8;
            }
        }
        if let Some(fbs) = upd.fallback_providers {
            guard.fallback_providers = fbs.clone();
            if let Some(ref mut mem) = guard.tools.memory {
                mem.config.fallback_providers = fbs;
            }
        }
        if let Some(denied) = upd.denied_programs {
            guard.tools.policy.denied_programs = denied.clone();
            if let Some(ref mut mem) = guard.tools.memory {
                mem.policy.denied_programs = denied;
            }
        }
        if let Some(allowed) = upd.allowed_programs {
            guard.tools.policy.allowed_programs = allowed.clone();
            if let Some(ref mut mem) = guard.tools.memory {
                mem.policy.allowed_programs = allowed;
            }
        }

        if let Some(ref mem) = guard.tools.memory {
            mem.save_config()?;
            mem.save_policy()?;
        }

        let key = guard.secret_key;
        let tok = guard.session_token;
        let has_coop_llm = guard.tools.coop_base_url.is_some();
        let outcome = guard.coordinator.deliberate(
            &key,
            &DeliberationRequest {
                prompt: "settings_update",
                required_rung: CapabilityRung::Rung0ReadOnly,
                scope: b"settings_update",
                token: &tok,
                now_epoch_s: epoch_secs(),
                timestamp_ms: epoch_ms(),
                has_coop_llm,
                external_engram_hit: false,
            },
        );
        persist_emitted(&mut guard, &outcome, b"settings_update", b"settings_update")?;
        Ok(build_settings_json(&guard))
    }

    pub fn list_connectors_json(&self) -> JsonValue {
        let guard = self.state.lock().unwrap();
        let items: Vec<JsonValue> = guard
            .connectors
            .iter()
            .map(|c| {
                let (detected, detail) = probe_connector_quick(c);
                JsonValue::obj(vec![
                    ("id", JsonValue::Str(c.id.clone())),
                    ("name", JsonValue::Str(c.name.clone())),
                    ("kind", JsonValue::Str(c.kind.clone())),
                    ("enabled", JsonValue::Bool(c.enabled)),
                    ("target", JsonValue::Str(c.target.clone())),
                    (
                        "args",
                        JsonValue::Arr(c.args.iter().map(|s| JsonValue::Str(s.clone())).collect()),
                    ),
                    ("required_rung", JsonValue::Int(c.required_rung as i64)),
                    ("notes", JsonValue::Str(c.notes.clone())),
                    ("detected", JsonValue::Bool(detected)),
                    ("status_detail", JsonValue::Str(detail)),
                ])
            })
            .collect();
        JsonValue::Arr(items)
    }

    pub fn upsert_connector(&self, conn: ConnectorConfig) -> Result<JsonValue, String> {
        let mut guard = self.state.lock().unwrap();
        if let Some(existing) = guard.connectors.iter_mut().find(|c| c.id == conn.id) {
            *existing = conn;
        } else {
            guard.connectors.push(conn);
        }
        let updated = guard.connectors.clone();
        if let Some(ref mut mem) = guard.tools.memory {
            mem.connectors = updated;
            mem.save_connectors()?;
        }
        drop(guard);
        Ok(self.list_connectors_json())
    }

    pub fn toggle_connector(&self, id: &str, enabled: bool) -> Result<JsonValue, String> {
        let mut guard = self.state.lock().unwrap();
        let Some(existing) = guard.connectors.iter_mut().find(|c| c.id == id) else {
            return Err(format!("unknown connector '{id}'"));
        };
        existing.enabled = enabled;
        let updated = guard.connectors.clone();
        if let Some(ref mut mem) = guard.tools.memory {
            mem.connectors = updated;
            mem.save_connectors()?;
        }
        drop(guard);
        Ok(self.list_connectors_json())
    }

    pub fn delete_connector(&self, id: &str) -> Result<JsonValue, String> {
        let mut guard = self.state.lock().unwrap();
        let before = guard.connectors.len();
        guard.connectors.retain(|c| c.id != id);
        if guard.connectors.len() == before {
            return Err(format!("unknown connector '{id}'"));
        }
        let updated = guard.connectors.clone();
        if let Some(ref mut mem) = guard.tools.memory {
            mem.connectors = updated;
            mem.save_connectors()?;
        }
        drop(guard);
        Ok(self.list_connectors_json())
    }

    /// Perform live connectivity/capability probe for a named connector.
    pub fn test_connector(&self, id: &str) -> Result<JsonValue, String> {
        let (conn, max_rung) = {
            let guard = self.state.lock().unwrap();
            let c = guard
                .connectors
                .iter()
                .find(|c| c.id == id)
                .cloned()
                .ok_or_else(|| format!("unknown connector '{id}'"))?;
            (c, guard.session_token.max_rung)
        };

        let start = Instant::now();
        let (ok, message) = match conn.kind.as_str() {
            "mcp-stdio" => {
                if let Some(bin) = find_binary(&conn.target) {
                    if max_rung >= CapabilityRung::Rung2ToolExec {
                        match McpStdioClient::connect(
                            bin.to_str().unwrap_or(&conn.target),
                            &conn.args,
                        ) {
                            Ok(mut client) => match client.list_tools() {
                                Ok(tools_val) => {
                                    let count = tools_val
                                        .get("tools")
                                        .and_then(|v| v.as_array())
                                        .map(|a| a.len())
                                        .unwrap_or(0);
                                    (
                                        true,
                                        format!("connected MCP stdio ({count} tools via {})", bin.display()),
                                    )
                                }
                                Err(e) => (false, format!("MCP tools/list failed: {e}")),
                            },
                            Err(e) => (false, format!("MCP handshake failed: {e}")),
                        }
                    } else {
                        (
                            true,
                            format!(
                                "binary ready at {} (raise rung to Rung2+ to run live stdio handshake)",
                                bin.display()
                            ),
                        )
                    }
                } else {
                    (false, format!("binary '{}' not found on PATH", conn.target))
                }
            }
            "cli-tool" => {
                if let Some(bin) = find_binary(&conn.target) {
                    (true, format!("binary ready at {}", bin.display()))
                } else {
                    (false, format!("binary '{}' not found on PATH", conn.target))
                }
            }
            "openai-provider" | "mcp-http" | "webhook-out" => {
                if let Some(host_port) = extract_host_port(&conn.target) {
                    if tcp_probe_fast(&host_port, Duration::from_millis(180)) {
                        (true, format!("TCP reachable at {host_port}"))
                    } else {
                        (false, format!("endpoint not reachable at {host_port}"))
                    }
                } else {
                    (false, format!("unparseable URL '{}'", conn.target))
                }
            }
            other => (false, format!("unsupported connector kind '{other}'")),
        };

        let latency_ms = start.elapsed().as_millis() as i64;
        Ok(JsonValue::obj(vec![
            ("id", JsonValue::Str(conn.id)),
            ("ok", JsonValue::Bool(ok)),
            ("latency_ms", JsonValue::Int(latency_ms)),
            ("message", JsonValue::Str(message)),
        ]))
    }

    /// Invoke a tool under strict `honest-auth` rung verification & `SPHIST/1` sealing.
    pub fn invoke_tool(
        &self,
        name: &str,
        args: &JsonValue,
        token_override: Option<&CapabilityToken>,
    ) -> Result<ToolCallResult, String> {
        let mut guard = self.state.lock().unwrap();
        let spec = find_tool_spec(name).ok_or_else(|| format!("unknown MCP tool '{name}'"))?;
        let token = token_override.copied().unwrap_or(guard.session_token);
        let key = guard.secret_key;
        let has_coop_llm = guard.tools.coop_base_url.is_some();

        let outcome = guard.coordinator.deliberate(
            &key,
            &DeliberationRequest {
                prompt: name,
                required_rung: spec.required_rung,
                scope: name.as_bytes(),
                token: &token,
                now_epoch_s: epoch_secs(),
                timestamp_ms: epoch_ms(),
                has_coop_llm,
                external_engram_hit: false,
            },
        );
        persist_emitted(&mut guard, &outcome, name.as_bytes(), name.as_bytes())?;

        match outcome.status {
            DeliberationStatus::Refused(refusal) => {
                let reason = format!(
                    "REFUSE tool '{name}': {} (required={}, granted={})",
                    refusal.reason_str(),
                    spec.required_rung.as_str(),
                    token.max_rung.as_str()
                );
                Ok(ToolCallResult {
                    allowed: false,
                    refused_reason: Some(reason.clone()),
                    output: reason,
                    witness_seal: outcome.final_frame.witness_seal,
                    audit_head: outcome.audit_head,
                    world_state_hash: outcome.world_state_hash,
                })
            }
            DeliberationStatus::LedgerError(err) => Err(format!("SPHIST/1 ledger error: {err:?}")),
            DeliberationStatus::Collapsed => {
                let output = match name {
                    "engram_lookup" => {
                        let q = args
                            .get("query")
                            .and_then(|v| v.as_str())
                            .ok_or_else(|| "missing required string 'query'".to_string())?;
                        match guard.engrams.lookup(q) {
                            Some(rec) => format!(
                                "HIT slot={} skill={} hits={}\n{}",
                                rec.slot, rec.skill_name, rec.hits, rec.response
                            ),
                            None => "MISS (not in Engram cache)".to_string(),
                        }
                    }
                    "sphist_status" => {
                        let sum = guard
                            .coordinator
                            .replay_verify(&key)
                            .map_err(|e| format!("replay error: {e:?}"))?;
                        format!(
                            "events={} committed={} refused={} collapses={} origin_g0_collapses={} audit_head={} world_state={}",
                            sum.events,
                            sum.committed_ops,
                            sum.refused_ops,
                            sum.collapse_count,
                            sum.origin_zero_collapses,
                            hex_encode(&sum.audit_head),
                            hex_encode(&sum.world_state_hash),
                        )
                    }
                    _ => guard.tools.execute_workspace_or_compute(name, args)?,
                };
                Ok(ToolCallResult {
                    allowed: true,
                    refused_reason: None,
                    output,
                    witness_seal: outcome.final_frame.witness_seal,
                    audit_head: outcome.audit_head,
                    world_state_hash: outcome.world_state_hash,
                })
            }
        }
    }
}

/// Replay a `SPHIST/1` WAL file and verify every `0x62` frame, linking, and world state hash.
pub fn audit_wal_file(
    wal_path: &Path,
    secret_key: &[u8; 32],
) -> Result<(Vec<aristotele_spherepop::wal::WalEntry>, ReplaySummary), String> {
    let (entries, res) = SphistWal::read_all_and_verify(wal_path, secret_key)
        .map_err(|e| format!("failed reading WAL {}: {e}", wal_path.display()))?;
    let summary = res.map_err(|e| format!("SPHIST/1 verification FAILED: {e:?}"))?;
    Ok((entries, summary))
}

fn persist_emitted(
    guard: &mut RuntimeState,
    outcome: &aristotele_beehive::DeliberationOutcome,
    prompt_bytes: &[u8],
    bind_bytes: &[u8],
) -> Result<(), String> {
    if let Some(ref mut wal) = guard.wal {
        for rec in outcome.emitted_records[..outcome.emitted_count]
            .iter()
            .flatten()
        {
            let payload = match rec.frame.op {
                aristotele_spherepop::SpherepopOp::Bind => bind_bytes,
                aristotele_spherepop::SpherepopOp::Refuse => match outcome.status {
                    DeliberationStatus::Refused(r) => r.reason_str().as_bytes(),
                    _ => b"refused",
                },
                _ => prompt_bytes,
            };
            wal.append_entry(rec, payload)
                .map_err(|e| format!("SPHIST/1 WAL write error: {e}"))?;
        }
    }
    Ok(())
}

pub fn hex_encode(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut s = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        s.push(HEX[(b >> 4) as usize] as char);
        s.push(HEX[(b & 0x0F) as usize] as char);
    }
    s
}

pub fn format_worker_mask(mask: u8) -> String {
    let mut parts = Vec::new();
    if mask & WORKER_LATENT != 0 {
        parts.push("LATENT");
    }
    if mask & WORKER_ENGRAM != 0 {
        parts.push("ENGRAM");
    }
    if mask & WORKER_SPARSE != 0 {
        parts.push("SPARSE");
    }
    if mask & WORKER_GEMMA != 0 {
        parts.push("GEMMA");
    }
    if mask & WORKER_LL != 0 {
        parts.push("LL");
    }
    if parts.is_empty() {
        "NONE".to_string()
    } else {
        parts.join("|")
    }
}

pub fn epoch_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn build_settings_json(guard: &RuntimeState) -> JsonValue {
    let primary = guard
        .tools
        .memory
        .as_ref()
        .map(|m| m.config.primary_provider.clone())
        .or_else(|| guard.tools.coop_base_url.clone())
        .unwrap_or_else(|| "kolibry".to_string());
    let model = guard
        .tools
        .memory
        .as_ref()
        .map(|m| m.config.default_model.clone())
        .or_else(|| guard.tools.coop_model.clone())
        .unwrap_or_else(|| "kolibry-pack5".to_string());
    let home_dir = guard
        .tools
        .memory
        .as_ref()
        .map(|m| m.home_dir.display().to_string())
        .unwrap_or_default();
    JsonValue::obj(vec![
        ("primary_provider", JsonValue::Str(primary)),
        ("default_model", JsonValue::Str(model)),
        ("default_rung", JsonValue::Int(guard.session_token.max_rung as i64)),
        (
            "default_rung_label",
            JsonValue::Str(guard.session_token.max_rung.as_str().to_string()),
        ),
        (
            "fallback_providers",
            JsonValue::Arr(
                guard
                    .fallback_providers
                    .iter()
                    .map(|s| JsonValue::Str(s.clone()))
                    .collect(),
            ),
        ),
        (
            "denied_programs",
            JsonValue::Arr(
                guard
                    .tools
                    .policy
                    .denied_programs
                    .iter()
                    .map(|s| JsonValue::Str(s.clone()))
                    .collect(),
            ),
        ),
        (
            "allowed_programs",
            JsonValue::Arr(
                guard
                    .tools
                    .policy
                    .allowed_programs
                    .iter()
                    .map(|s| JsonValue::Str(s.clone()))
                    .collect(),
            ),
        ),
        (
            "workspace_root",
            JsonValue::Str(guard.tools.workspace_root.display().to_string()),
        ),
        ("home_dir", JsonValue::Str(home_dir)),
        ("memory_ready", JsonValue::Bool(guard.tools.memory.is_some())),
    ])
}

fn probe_connector_quick(c: &ConnectorConfig) -> (bool, String) {
    match c.kind.as_str() {
        "mcp-stdio" | "cli-tool" => {
            if let Some(p) = find_binary(&c.target) {
                (true, format!("bin: {}", p.display()))
            } else {
                (false, format!("binary '{}' not on PATH", c.target))
            }
        }
        "openai-provider" | "mcp-http" | "webhook-out" => {
            if (c.target.starts_with("http://127.0.0.1:")
                || c.target.starts_with("http://localhost:"))
                && let Some(hp) = extract_host_port(&c.target)
            {
                if tcp_probe_fast(&hp, Duration::from_millis(40)) {
                    return (true, format!("listening at {hp}"));
                }
                return (false, format!("not listening on {hp}"));
            }
            (false, format!("remote endpoint {}", c.target))
        }
        other => (false, format!("kind '{other}'")),
    }
}

fn extract_host_port(url: &str) -> Option<String> {
    let trimmed = url.trim();
    let (default_port, rest) = if let Some(r) = trimmed.strip_prefix("http://") {
        (80u16, r)
    } else {
        (443u16, trimmed.strip_prefix("https://")?)
    };
    let authority = rest.split('/').next()?;
    if authority.is_empty() {
        return None;
    }
    if authority.contains(':') {
        Some(authority.to_string())
    } else {
        Some(format!("{authority}:{default_port}"))
    }
}

fn epoch_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}
