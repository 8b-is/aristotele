//! Thread-safe sovereign Aristotele runtime uniting BeeHive, SPHIST/1 WAL, Engram, Kolibry, and Tools.

use crate::json::JsonValue;
use crate::memory::{MemoryStore, PolicyConfig};
use crate::providers::{ProviderDialect, ProviderSpec, query_with_fallback};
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
use std::time::{Instant, SystemTime, UNIX_EPOCH};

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
    episode_seq: u64,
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

fn epoch_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}
