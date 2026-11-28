//! Thread-safe sovereign Aristotele runtime uniting BeeHive, SPHIST/1 WAL, Engram, Kolibry, and Tools.

use crate::harness::{GraphNode, HarnessState, TaskContract};
use crate::json::JsonValue;
use crate::mcp::McpStdioClient;
use crate::memory::{
    ConnectorConfig, FirebaseHybridConfig, MemoryStore, PolicyConfig, default_connectors,
};
use crate::palace::{HonchoStore, MemPalace, build_unified_memory_context};
use crate::providers::{
    ProviderDialect, ProviderSpec, auto_detect_best_provider, detect_available_providers_with_keys,
    find_binary, find_provider_preset, query_with_fallback_history, tcp_probe_fast,
};
use crate::sessions::{ChatMessage, ChatSession, SessionStore};
use crate::tools::{ToolRuntime, find_tool_spec};
use aristotele_beehive::{
    BeeHiveCoordinator, DeliberationRequest, DeliberationStatus, band_name,
    store::EngramStore,
};
use aristotele_engine::KolibryEngine;
use aristotele_hiverl::{TraceEpisode, compact_episode};
use aristotele_spherepop::{
    AuditFrame64, CapabilityRung, CapabilityToken, ReplaySummary, SphistError, SphistRecord,
    WORKER_ENGRAM, WORKER_GEMMA, WORKER_LATENT, WORKER_LL, WORKER_SPARSE, blake3_hash,
    mint_capability,
    wal::SphistWal,
};
use std::fs;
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

fn workspace_default_seed_key(workspace_root: &Path) -> [u8; 32] {
    let key_seed = std::env::var("ARISTOTELE_KEY").unwrap_or_else(|_| {
        format!("aristotele-sovereign-seed::{}", workspace_root.display())
    });
    blake3_hash(key_seed.as_bytes())
}

/// Read OS entropy mixed via BLAKE3 (`0`-dep fallback combines time, PID, and stack entropy).
fn os_random_32(salt: &[u8]) -> [u8; 32] {
    let mut seed = Vec::with_capacity(64 + salt.len());
    #[cfg(unix)]
    {
        use std::io::Read;
        if let Ok(mut f) = fs::File::open("/dev/urandom") {
            let mut buf = [0u8; 32];
            if f.read_exact(&mut buf).is_ok() {
                seed.extend_from_slice(&buf);
            }
        }
    }
    seed.extend_from_slice(&epoch_ms().to_le_bytes());
    seed.extend_from_slice(&std::process::id().to_le_bytes());
    seed.extend_from_slice(salt);
    blake3_hash(&seed)
}

/// Resolve a stable 32-byte `SPHIST/1` signing key scoped to `<home>/sovereign.key`
/// so opening Aristotele from any working directory verifies the same `default.wal`.
pub fn resolve_sovereign_key(home_dir: Option<&Path>, workspace_root: &Path) -> [u8; 32] {
    if let Ok(env_key) = std::env::var("ARISTOTELE_KEY")
        && !env_key.trim().is_empty()
    {
        return blake3_hash(env_key.as_bytes());
    }
    if let Some(hd) = home_dir {
        let key_path = hd.join("sovereign.key");
        if let Ok(bytes) = fs::read(&key_path) {
            if bytes.len() == 32 {
                let mut out = [0u8; 32];
                out.copy_from_slice(&bytes);
                return out;
            }
            if let Ok(txt) = std::str::from_utf8(&bytes)
                && let Some(decoded) = decode_hex_32(txt.trim())
            {
                return decoded;
            }
        }
        let canon = fs::canonicalize(hd).unwrap_or_else(|_| hd.to_path_buf());
        let derived = os_random_32(canon.to_string_lossy().as_bytes());
        let _ = crate::memory::write_private_atomic(&key_path, &derived);
        return derived;
    }
    workspace_default_seed_key(workspace_root)
}

fn decode_hex_32(s: &str) -> Option<[u8; 32]> {
    if s.len() != 64 {
        return None;
    }
    let mut out = [0u8; 32];
    let raw = s.as_bytes();
    for i in 0..32 {
        let hi = (raw[i * 2] as char).to_digit(16)? as u8;
        let lo = (raw[i * 2 + 1] as char).to_digit(16)? as u8;
        out[i] = (hi << 4) | lo;
    }
    Some(out)
}

impl RuntimeConfig {
    pub fn for_workspace(workspace_root: PathBuf, max_rung: CapabilityRung) -> Self {
        let secret_key = workspace_default_seed_key(&workspace_root);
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

    pub fn for_home_and_workspace(
        home_dir: Option<PathBuf>,
        workspace_root: PathBuf,
        max_rung: CapabilityRung,
    ) -> Self {
        let secret_key = resolve_sovereign_key(home_dir.as_deref(), &workspace_root);
        Self {
            workspace_root,
            home_dir,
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
    pub frame: AuditFrame64,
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

#[derive(Clone, Debug)]
pub struct SessionChatResult {
    pub session: ChatSession,
    pub reply_message: ChatMessage,
    pub turn: ChatTurnResult,
}

#[derive(Clone, Debug, Default)]
pub struct HybridTelemetry {
    pub on_device_turns: u64,
    pub cloud_turns: u64,
    pub engram_turns: u64,
    pub local_turns: u64,
}

impl HybridTelemetry {
    pub fn to_json(&self) -> JsonValue {
        let privacy_pct = {
            let total = self.on_device_turns + self.cloud_turns + self.engram_turns + self.local_turns;
            let sovereign = (self.on_device_turns + self.engram_turns + self.local_turns) * 100;
            sovereign.checked_div(total).unwrap_or(100) as i64
        };
        JsonValue::obj(vec![
            ("on_device_turns", JsonValue::Int(self.on_device_turns as i64)),
            ("cloud_turns", JsonValue::Int(self.cloud_turns as i64)),
            ("engram_turns", JsonValue::Int(self.engram_turns as i64)),
            ("local_turns", JsonValue::Int(self.local_turns as i64)),
            ("privacy_pct", JsonValue::Int(privacy_pct)),
        ])
    }
}

struct RuntimeState {
    secret_key: [u8; 32],
    csrf_token: String,
    session_token: CapabilityToken,
    coordinator: BeeHiveCoordinator<65536>,
    wal: Option<SphistWal>,
    engram_path: Option<PathBuf>,
    engrams: EngramStore,
    tools: ToolRuntime,
    fallback_providers: Vec<String>,
    connectors: Vec<ConnectorConfig>,
    palace: MemPalace,
    honcho: HonchoStore,
    sessions: SessionStore,
    firebase: FirebaseHybridConfig,
    hybrid_stats: HybridTelemetry,
    harness: HarnessState,
    harness_path: Option<PathBuf>,
    theme: String,
    developer_mode: bool,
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
    pub theme: Option<String>,
    pub developer_mode: Option<bool>,
}

/// Thread-safe sovereign assistant controller shared by CLI, HTTP server, and MCP server.
pub struct AristoteleRuntime {
    state: Mutex<RuntimeState>,
}

impl AristoteleRuntime {
    pub fn open(mut cfg: RuntimeConfig) -> Result<Self, String> {
        let memory = if let Some(ref hd) = cfg.home_dir {
            Some(MemoryStore::open_or_bootstrap(hd.clone())?)
        } else {
            None
        };
        if let Some(ref hd) = cfg.home_dir
            && cfg.secret_key == workspace_default_seed_key(&cfg.workspace_root)
        {
            cfg.secret_key = resolve_sovereign_key(Some(hd), &cfg.workspace_root);
        }
        let policy = memory
            .as_ref()
            .map(|m| m.policy.clone())
            .unwrap_or_else(PolicyConfig::default);
        let palace = if let Some(ref hd) = cfg.home_dir {
            MemPalace::open_or_bootstrap(hd)?
        } else {
            MemPalace::in_memory()
        };
        let honcho = if let Some(ref hd) = cfg.home_dir {
            HonchoStore::open_or_bootstrap(hd)?
        } else {
            HonchoStore::in_memory()
        };
        let sessions = SessionStore::open(cfg.home_dir.as_deref())?;
        let theme = memory
            .as_ref()
            .map(|m| m.config.theme.clone())
            .unwrap_or_else(|| "midnight-honey".to_string());
        let developer_mode = memory
            .as_ref()
            .map(|m| m.config.developer_mode)
            .unwrap_or(false);

        let effective_max_rung = memory
            .as_ref()
            .and_then(|m| CapabilityRung::from_u8(m.config.default_rung))
            .map(|saved| saved.max(cfg.max_rung))
            .unwrap_or(cfg.max_rung);
        let session_token = mint_capability(&cfg.secret_key, 1, effective_max_rung, b"*", 0);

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
                match replay_res {
                    Ok(_) => {
                        let borrowed: Vec<(SphistRecord, &[u8])> = entries
                            .iter()
                            .map(|e| (e.record, e.payload.as_slice()))
                            .collect();
                        coordinator
                            .ledger_mut()
                            .hydrate_from_verified(&borrowed, &cfg.secret_key)
                            .map_err(|e| format!("WAL hydration error: {e:?}"))?;
                    }
                    Err(e @ SphistError::InvalidWitnessSeal { .. }) if cfg.home_dir.is_some() => {
                        let backup_path = PathBuf::from(format!(
                            "{}.legacy-{}.bak",
                            p.display(),
                            epoch_secs()
                        ));
                        fs::rename(p, &backup_path).map_err(|ren_err| {
                            format!(
                                "existing WAL {} failed verification ({e:?}) and backup failed: {ren_err}",
                                p.display()
                            )
                        })?;
                        eprintln!(
                            "[aristotele] Archived legacy/mismatched WAL ({e:?}) -> {}; initializing fresh home-keyed WAL.",
                            backup_path.display()
                        );
                    }
                    Err(e) => {
                        return Err(format!(
                            "existing WAL {} failed verification: {e:?}",
                            p.display()
                        ));
                    }
                }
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
        let coop_api_key = cfg.coop_api_key.or_else(|| {
            let p = coop_base_url.as_deref()?;
            let mem = memory.as_ref()?;
            mem.config.key_for(p).map(ToString::to_string)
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
        let firebase = memory
            .as_ref()
            .map(|m| m.config.firebase.clone())
            .unwrap_or_default();

        let tools = ToolRuntime {
            workspace_root: cfg.workspace_root,
            coop_base_url,
            coop_model,
            coop_api_key,
            memory,
            policy,
        };

        let harness_path = cfg.home_dir.as_ref().map(|hd| hd.join("harness.json"));
        let harness = harness_path
            .as_ref()
            .and_then(|p| HarnessState::load_from_file(p).ok())
            .unwrap_or_else(HarnessState::idle);

        let csrf_bytes = os_random_32(b"csrf_token");
        let csrf_token = hex_encode(&csrf_bytes);

        Ok(Self {
            state: Mutex::new(RuntimeState {
                secret_key: cfg.secret_key,
                csrf_token,
                session_token,
                coordinator,
                wal,
                engram_path: cfg.engram_path,
                engrams,
                tools,
                fallback_providers,
                connectors,
                palace,
                honcho,
                sessions,
                firebase,
                hybrid_stats: HybridTelemetry::default(),
                harness,
                harness_path,
                theme,
                developer_mode,
                episode_seq: 0,
            }),
        })
    }

    pub fn csrf_token(&self) -> String {
        self.state.lock().unwrap().csrf_token.clone()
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

    pub fn delete_engram(&self, slot: usize) -> Result<bool, String> {
        let mut guard = self.state.lock().unwrap();
        let removed = guard.engrams.remove(slot);
        if removed && let Some(ref ep) = guard.engram_path {
            guard
                .engrams
                .save_tsv(ep)
                .map_err(|e| format!("failed saving Engram TSV: {e}"))?;
        }
        Ok(removed)
    }

    pub fn firebase_config_json(&self) -> JsonValue {
        let guard = self.state.lock().unwrap();
        guard.firebase.to_json()
    }

    pub fn update_firebase_config(&self, fb: FirebaseHybridConfig) -> Result<JsonValue, String> {
        let mut guard = self.state.lock().unwrap();
        guard.firebase = fb.clone();
        if let Some(ref mut mem) = guard.tools.memory {
            mem.config.firebase = fb;
            mem.save_config()?;
        }
        Ok(guard.firebase.to_json())
    }

    /// Build browser hybrid execution context (O(1) Engram probe + Honcho + MemPalace + history + Firebase config).
    pub fn hybrid_context_json(&self, session_id: Option<&str>, query: &str) -> JsonValue {
        let mut guard = self.state.lock().unwrap();
        let engram_hit = guard.engrams.lookup(query).map(|r| {
            JsonValue::obj(vec![
                ("slot", JsonValue::Int(r.slot as i64)),
                ("skill", JsonValue::Str(r.skill_name)),
                ("response", JsonValue::Str(r.response)),
            ])
        });
        let mut system_prompt = build_unified_memory_context(
            &guard.honcho,
            &guard.palace,
            guard.tools.memory.as_ref(),
            query,
            2400,
        );
        let contract_prefix = guard.harness.prompt_prefix();
        if !contract_prefix.is_empty() {
            system_prompt = if system_prompt.is_empty() {
                contract_prefix
            } else {
                format!("{contract_prefix}\n\n{system_prompt}")
            };
        }
        let history = session_id
            .map(|sid| guard.sessions.recent_history(sid, 12))
            .unwrap_or_default();
        let history_json = history
            .into_iter()
            .map(|(role, content)| {
                JsonValue::obj(vec![
                    ("role", JsonValue::Str(role)),
                    ("content", JsonValue::Str(content)),
                ])
            })
            .collect();
        JsonValue::obj(vec![
            ("engram_hit", engram_hit.unwrap_or(JsonValue::Null)),
            ("system_prompt", JsonValue::Str(system_prompt)),
            ("history", JsonValue::Arr(history_json)),
            ("firebase", guard.firebase.to_json()),
            ("hybrid_stats", guard.hybrid_stats.to_json()),
            ("harness", guard.harness.to_json_value()),
        ])
    }

    fn persist_harness_locked(guard: &RuntimeState) -> Result<(), String> {
        if let Some(ref p) = guard.harness_path {
            guard.harness.save_to_file(p)?;
        }
        Ok(())
    }

    pub fn harness_state_json(&self) -> JsonValue {
        let guard = self.state.lock().unwrap();
        guard.harness.to_json_value()
    }

    pub fn update_harness_contract(
        &self,
        goal: &str,
        done_when: Vec<String>,
        files_to_change: Vec<String>,
        rejected: Vec<String>,
        max_attempts: Option<u32>,
        stall_window: Option<usize>,
    ) -> Result<JsonValue, String> {
        let mut guard = self.state.lock().unwrap();
        let trimmed_goal = goal.trim().to_string();
        if trimmed_goal.is_empty() {
            let max_a = max_attempts.unwrap_or(guard.harness.max_attempts).clamp(1, 20);
            let stall_w = stall_window.unwrap_or(guard.harness.stall_window).clamp(2, 10);
            guard.harness = HarnessState::idle();
            guard.harness.max_attempts = max_a;
            guard.harness.stall_window = stall_w;
            Self::persist_harness_locked(&guard)?;
            return Ok(guard.harness.to_json_value());
        }

        let contract = TaskContract {
            goal: trimmed_goal.clone(),
            constraints: guard.harness.contract.constraints.clone(),
            files_to_change,
            test_first: guard.harness.contract.test_first.clone(),
            done_when,
        };
        contract.validate()?;

        let goal_changed = guard.harness.contract.goal != trimmed_goal;
        guard.harness.contract = contract;
        guard.harness.rejected.clear();
        for r in rejected {
            guard.harness.add_rejected(r);
        }
        if let Some(m) = max_attempts {
            guard.harness.max_attempts = m.clamp(1, 20);
        }
        if let Some(w) = stall_window {
            guard.harness.stall_window = w.clamp(2, 10);
        }
        if goal_changed || guard.harness.node == GraphNode::Plan {
            guard.harness.attempt = 0;
            guard.harness.fail_counts.clear();
            guard.harness.node = GraphNode::Implement;
        }
        Self::persist_harness_locked(&guard)?;
        Ok(guard.harness.to_json_value())
    }

    pub fn reset_harness_loop(&self) -> Result<JsonValue, String> {
        let mut guard = self.state.lock().unwrap();
        guard.harness.attempt = 0;
        guard.harness.fail_counts.clear();
        guard.harness.node = if guard.harness.contract.goal.trim().is_empty() {
            GraphNode::Plan
        } else {
            GraphNode::Implement
        };
        Self::persist_harness_locked(&guard)?;
        Ok(guard.harness.to_json_value())
    }

    pub fn verify_harness_round(
        &self,
        failed_checks: u32,
        changed_files: &[String],
        protected_tests: &[String],
    ) -> Result<JsonValue, String> {
        let mut guard = self.state.lock().unwrap();
        let (exit, violations) =
            guard
                .harness
                .record_verify_round(failed_checks, changed_files, protected_tests);
        Self::persist_harness_locked(&guard)?;
        Ok(JsonValue::obj(vec![
            ("ok", JsonValue::Bool(true)),
            ("exit", JsonValue::Str(exit.as_str().to_string())),
            (
                "node",
                JsonValue::Str(guard.harness.node.as_str().to_string()),
            ),
            ("attempt", JsonValue::Int(i64::from(guard.harness.attempt))),
            (
                "max_attempts",
                JsonValue::Int(i64::from(guard.harness.max_attempts)),
            ),
            (
                "fail_counts",
                JsonValue::Arr(
                    guard
                        .harness
                        .fail_counts
                        .iter()
                        .map(|n| JsonValue::Int(i64::from(*n)))
                        .collect(),
                ),
            ),
            (
                "violations",
                JsonValue::Arr(violations.into_iter().map(JsonValue::Str).collect()),
            ),
            ("state", guard.harness.to_json_value()),
        ]))
    }

    /// Record a completed browser hybrid turn (`firebase:on_device`, `firebase:in_cloud`, `chrome:gemini-nano`)
    /// into Honcho + MemPalace auto-learning, SessionStore, HybridTelemetry, and SPHIST/1 WAL.
    pub fn record_hybrid_turn(
        &self,
        session_id_opt: Option<&str>,
        prompt: &str,
        reply: &str,
        inference_source: &str,
        model: &str,
        latency_us: u64,
    ) -> Result<SessionChatResult, String> {
        let mut guard = self.state.lock().unwrap();
        let sess = guard.sessions.get_or_create(session_id_opt)?;
        let sid = sess.id.clone();

        let memory_saved = {
            let RuntimeState { honcho, palace, .. } = &mut *guard;
            honcho.auto_learn_from_message(prompt, &sid, palace)
        };

        let is_cloud = inference_source.eq_ignore_ascii_case("in_cloud")
            || inference_source.contains("cloud");
        let is_engram = inference_source.contains("engram");
        let required_rung = if is_cloud {
            CapabilityRung::Rung3ExternalNet
        } else {
            CapabilityRung::Rung0ReadOnly
        };
        let key = guard.secret_key;
        let tok = guard.session_token;
        let outcome = guard.coordinator.deliberate(
            &key,
            &DeliberationRequest {
                prompt,
                required_rung,
                scope: b"hybrid_chat",
                token: &tok,
                now_epoch_s: epoch_secs(),
                timestamp_ms: epoch_ms(),
                has_coop_llm: is_cloud,
                external_engram_hit: is_engram,
            },
        );
        persist_emitted(&mut guard, &outcome, prompt.as_bytes(), b"hybrid_chat")?;

        if is_engram {
            guard.hybrid_stats.engram_turns += 1;
        } else if is_cloud {
            guard.hybrid_stats.cloud_turns += 1;
        } else {
            guard.hybrid_stats.on_device_turns += 1;
        }

        let now = epoch_secs();
        let prov_label = if is_engram {
            "engram-o1".to_string()
        } else if is_cloud {
            "firebase:in_cloud".to_string()
        } else if inference_source.starts_with("chrome") {
            "chrome:gemini-nano".to_string()
        } else {
            "firebase:on_device".to_string()
        };
        let reply_msg = ChatMessage {
            id: format!("a-{now}-{}", guard.episode_seq + 1),
            role: "assistant".to_string(),
            content: reply.to_string(),
            created_at: now,
            provider: prov_label.clone(),
            model: model.to_string(),
            engram_hit: is_engram,
            latency_us,
            band: band_name(outcome.winning_band).to_string(),
            witness_hex: hex_encode(&outcome.final_frame.witness_seal),
            memory_saved,
        };
        guard.episode_seq += 1;
        let updated = guard.sessions.append_turn(&sid, prompt, reply_msg.clone())?;
        Ok(SessionChatResult {
            session: updated,
            reply_message: reply_msg,
            turn: ChatTurnResult {
                reply: reply.to_string(),
                provider_used: prov_label,
                engram_hit: is_engram,
                worker_mask: outcome.worker_mask,
                winning_band: band_name(outcome.winning_band),
                frame: outcome.final_frame,
                audit_head: outcome.audit_head,
                world_state_hash: outcome.world_state_hash,
                latency_us,
            },
        })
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
        let mut guard = self.state.lock().unwrap();
        let (turn, _) = run_chat_core(&mut guard, prompt, &[], "default", requested_rung)?;
        Ok(turn)
    }

    /// Execute one conversational chat turn persisted inside a Hermes-style session with Honcho + MemPalace learning.
    pub fn handle_session_chat(
        &self,
        session_id_opt: Option<&str>,
        prompt: &str,
        requested_rung: Option<CapabilityRung>,
    ) -> Result<SessionChatResult, String> {
        let mut guard = self.state.lock().unwrap();
        let sess = guard.sessions.get_or_create(session_id_opt)?;
        let sid = sess.id.clone();
        let history = guard.sessions.recent_history(&sid, 12);
        let (turn, memory_saved) = run_chat_core(&mut guard, prompt, &history, &sid, requested_rung)?;
        let active_model = guard
            .tools
            .coop_model
            .clone()
            .or_else(|| {
                guard
                    .tools
                    .memory
                    .as_ref()
                    .map(|m| m.config.default_model.clone())
            })
            .unwrap_or_else(|| "kolibry-pack5".to_string());
        let now = epoch_secs();
        let reply_msg = ChatMessage {
            id: format!("a-{now}-{}", guard.episode_seq),
            role: "assistant".to_string(),
            content: turn.reply.clone(),
            created_at: now,
            provider: turn.provider_used.clone(),
            model: active_model,
            engram_hit: turn.engram_hit,
            latency_us: turn.latency_us,
            band: turn.winning_band.to_string(),
            witness_hex: hex_encode(&turn.frame.witness_seal),
            memory_saved,
        };
        let updated = guard.sessions.append_turn(&sid, prompt, reply_msg.clone())?;
        Ok(SessionChatResult {
            session: updated,
            reply_message: reply_msg,
            turn,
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

    /// Update provider/model/capability-rung/theme/policy live and persist to `config.json` & `policy.json`.
    pub fn update_settings(&self, upd: SettingsUpdate) -> Result<JsonValue, String> {
        let mut guard = self.state.lock().unwrap();
        let mut selected_external_provider = false;
        if let Some(ref p) = upd.primary_provider {
            let trimmed = crate::memory::strip_ctrl(p.trim());
            if trimmed == "kolibry" || trimmed.is_empty() {
                guard.tools.coop_base_url = None;
                guard.tools.coop_api_key = None;
            } else {
                selected_external_provider = true;
                guard.tools.coop_base_url = Some(trimmed.clone());
                let saved_key = guard
                    .tools
                    .memory
                    .as_ref()
                    .and_then(|m| m.config.key_for(&trimmed))
                    .map(ToString::to_string);
                if saved_key.is_some() {
                    guard.tools.coop_api_key = saved_key;
                }
            }
            if let Some(ref mut mem) = guard.tools.memory {
                mem.config.primary_provider = if trimmed.is_empty() {
                    "kolibry".to_string()
                } else {
                    trimmed
                };
            }
        }
        if let Some(ref m) = upd.default_model {
            let trimmed = crate::memory::strip_ctrl(m.trim());
            guard.tools.coop_model = if trimmed.is_empty() || trimmed == "kolibry-pack5" {
                None
            } else {
                Some(trimmed.clone())
            };
            if let Some(ref mut mem) = guard.tools.memory {
                mem.config.default_model = if trimmed.is_empty() {
                    "kolibry-pack5".to_string()
                } else {
                    trimmed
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
        } else if selected_external_provider && guard.session_token.max_rung < CapabilityRung::Rung3ExternalNet {
            // Selecting an external provider automatically unlocks Rung3ExternalNet for seamless UX.
            let rung = CapabilityRung::Rung3ExternalNet;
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
        if let Some(ref theme) = upd.theme {
            let trimmed = theme.trim();
            if !trimmed.is_empty() {
                guard.theme = trimmed.to_string();
                if let Some(ref mut mem) = guard.tools.memory {
                    mem.config.theme = trimmed.to_string();
                }
            }
        }
        if let Some(dm) = upd.developer_mode {
            guard.developer_mode = dm;
            if let Some(ref mut mem) = guard.tools.memory {
                mem.config.developer_mode = dm;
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

    pub fn list_providers_json(&self) -> JsonValue {
        let guard = self.state.lock().unwrap();
        let saved_keys: Vec<(String, String)> = guard
            .tools
            .memory
            .as_ref()
            .map(|m| m.config.provider_keys.clone())
            .unwrap_or_default();
        let items: Vec<JsonValue> = detect_available_providers_with_keys(&saved_keys)
            .into_iter()
            .map(|p| {
                let preset = find_provider_preset(p.id);
                let api_key_env = preset.map(|x| x.api_key_env).unwrap_or("");
                let requires_network = preset.map(|x| x.requires_network).unwrap_or(false);
                let has_saved_key = saved_keys
                    .iter()
                    .any(|(k, v)| k.eq_ignore_ascii_case(p.id) && !v.trim().is_empty());
                JsonValue::obj(vec![
                    ("id", JsonValue::Str(p.id.to_string())),
                    ("name", JsonValue::Str(p.display_name.to_string())),
                    ("dialect", JsonValue::Str(p.dialect.to_string())),
                    ("base_url", JsonValue::Str(p.base_url.to_string())),
                    ("default_model", JsonValue::Str(p.default_model.to_string())),
                    ("api_key_env", JsonValue::Str(api_key_env.to_string())),
                    ("requires_network", JsonValue::Bool(requires_network)),
                    ("has_saved_key", JsonValue::Bool(has_saved_key)),
                    ("available", JsonValue::Bool(p.available)),
                    ("detail", JsonValue::Str(p.detail)),
                ])
            })
            .collect();
        JsonValue::obj(vec![("providers", JsonValue::Arr(items))])
    }

    /// Save an API key into `config.json` (mode `0600`) and optionally switch primary provider + model.
    pub fn save_provider_key(
        &self,
        provider_id: &str,
        api_key: &str,
        model_opt: Option<&str>,
        activate: bool,
    ) -> Result<JsonValue, String> {
        let pid = provider_id.trim().to_ascii_lowercase();
        if pid.is_empty() {
            return Err("provider_id cannot be empty".to_string());
        }
        {
            let mut guard = self.state.lock().unwrap();
            if let Some(ref mut mem) = guard.tools.memory {
                mem.config.set_key(&pid, api_key);
                mem.save_config()?;
            }
            if guard
                .tools
                .coop_base_url
                .as_deref()
                .is_some_and(|p| p.eq_ignore_ascii_case(&pid))
                || activate
            {
                guard.tools.coop_api_key = if api_key.trim().is_empty() {
                    None
                } else {
                    Some(api_key.trim().to_string())
                };
            }
        }
        if activate {
            let model = model_opt
                .filter(|s| !s.trim().is_empty())
                .map(ToString::to_string)
                .or_else(|| find_provider_preset(&pid).map(|p| p.default_model.to_string()));
            self.update_settings(SettingsUpdate {
                primary_provider: Some(pid),
                default_model: model,
                ..SettingsUpdate::default()
            })?;
        }
        Ok(self.settings_snapshot())
    }

    /// Probe ready external local/CLI/saved-key providers and optionally activate the top match.
    pub fn auto_detect_providers(&self, activate: bool) -> Result<JsonValue, String> {
        let saved_keys = {
            let guard = self.state.lock().unwrap();
            guard
                .tools
                .memory
                .as_ref()
                .map(|m| m.config.provider_keys.clone())
                .unwrap_or_default()
        };
        let ready = auto_detect_best_provider(&saved_keys);
        let top = ready.first().cloned();
        let ready_json: Vec<JsonValue> = ready
            .iter()
            .map(|p| {
                JsonValue::obj(vec![
                    ("id", JsonValue::Str(p.id.to_string())),
                    ("name", JsonValue::Str(p.display_name.to_string())),
                    ("default_model", JsonValue::Str(p.default_model.to_string())),
                    ("detail", JsonValue::Str(p.detail.clone())),
                ])
            })
            .collect();
        let mut activated_id = JsonValue::Null;
        if activate && let Some(best) = top {
            self.update_settings(SettingsUpdate {
                primary_provider: Some(best.id.to_string()),
                default_model: Some(best.default_model.to_string()),
                ..SettingsUpdate::default()
            })?;
            activated_id = JsonValue::Str(best.id.to_string());
        }
        Ok(JsonValue::obj(vec![
            ("detected", JsonValue::Arr(ready_json)),
            ("activated", activated_id),
            ("settings", self.settings_snapshot()),
        ]))
    }

    // --- Hermes-style Session API ---

    pub fn list_sessions_json(&self) -> JsonValue {
        self.state.lock().unwrap().sessions.list_summaries_json()
    }

    pub fn create_session_json(&self, title_opt: Option<&str>) -> Result<JsonValue, String> {
        let mut guard = self.state.lock().unwrap();
        let sess = guard.sessions.create(title_opt)?;
        Ok(sess.to_json())
    }

    pub fn get_session_json(&self, id: &str) -> Result<JsonValue, String> {
        let guard = self.state.lock().unwrap();
        guard
            .sessions
            .get(id)
            .map(|s| s.to_json())
            .ok_or_else(|| format!("session '{id}' not found"))
    }

    pub fn rename_session_json(&self, id: &str, title: &str) -> Result<JsonValue, String> {
        let mut guard = self.state.lock().unwrap();
        Ok(guard.sessions.rename(id, title)?.to_json())
    }

    pub fn pin_session_json(&self, id: &str, pinned: bool) -> Result<JsonValue, String> {
        let mut guard = self.state.lock().unwrap();
        Ok(guard.sessions.pin(id, pinned)?.to_json())
    }

    pub fn delete_session(&self, id: &str) -> Result<bool, String> {
        self.state.lock().unwrap().sessions.delete(id)
    }

    // --- MemPalace API ---

    pub fn palace_snapshot_json(&self) -> JsonValue {
        self.state.lock().unwrap().palace.to_json()
    }

    pub fn palace_add_wing(&self, wing: &str) -> Result<JsonValue, String> {
        let mut guard = self.state.lock().unwrap();
        guard.palace.add_wing(wing)?;
        Ok(guard.palace.to_json())
    }

    #[allow(clippy::too_many_arguments)]
    pub fn palace_add_drawer(
        &self,
        wing: &str,
        room: &str,
        title: &str,
        content: &str,
        tags: Vec<String>,
        importance: u8,
    ) -> Result<JsonValue, String> {
        let mut guard = self.state.lock().unwrap();
        let d = guard
            .palace
            .add_drawer(wing, room, title, content, tags, importance, "user")?;
        Ok(JsonValue::obj(vec![
            ("drawer", d.to_json()),
            ("palace", guard.palace.to_json()),
        ]))
    }

    pub fn palace_delete_drawer(&self, id: &str) -> Result<JsonValue, String> {
        let mut guard = self.state.lock().unwrap();
        if !guard.palace.delete_drawer(id)? {
            return Err(format!("drawer '{id}' not found"));
        }
        Ok(guard.palace.to_json())
    }

    pub fn palace_search_json(&self, query: &str, wing_opt: Option<&str>) -> JsonValue {
        let guard = self.state.lock().unwrap();
        let drawers: Vec<JsonValue> = guard
            .palace
            .search_drawers(query, wing_opt, 30)
            .into_iter()
            .map(|d| d.to_json())
            .collect();
        let triples: Vec<JsonValue> = guard
            .palace
            .kg_query(query, true)
            .into_iter()
            .map(|k| k.to_json())
            .collect();
        JsonValue::obj(vec![
            ("drawers", JsonValue::Arr(drawers)),
            ("kg_triples", JsonValue::Arr(triples)),
        ])
    }

    pub fn palace_kg_add(
        &self,
        subject: &str,
        predicate: &str,
        object: &str,
        confidence: u8,
        note: &str,
    ) -> Result<JsonValue, String> {
        let mut guard = self.state.lock().unwrap();
        let t = guard
            .palace
            .kg_add(subject, predicate, object, confidence, note)?;
        Ok(JsonValue::obj(vec![
            ("triple", t.to_json()),
            ("palace", guard.palace.to_json()),
        ]))
    }

    pub fn palace_kg_invalidate(&self, id: &str) -> Result<JsonValue, String> {
        let mut guard = self.state.lock().unwrap();
        if !guard.palace.kg_invalidate(id)? {
            return Err(format!("knowledge triple '{id}' not found"));
        }
        Ok(guard.palace.to_json())
    }

    pub fn palace_add_tunnel(
        &self,
        from_wing: &str,
        from_room: &str,
        to_wing: &str,
        to_room: &str,
        label: &str,
    ) -> Result<JsonValue, String> {
        let mut guard = self.state.lock().unwrap();
        let t = guard
            .palace
            .add_tunnel(from_wing, from_room, to_wing, to_room, label)?;
        Ok(JsonValue::obj(vec![
            ("tunnel", t.to_json()),
            ("palace", guard.palace.to_json()),
        ]))
    }

    pub fn palace_add_diary(&self, topic: &str, entry: &str) -> Result<JsonValue, String> {
        let mut guard = self.state.lock().unwrap();
        let d = guard.palace.add_diary(topic, entry)?;
        Ok(JsonValue::obj(vec![
            ("entry", d.to_json()),
            ("palace", guard.palace.to_json()),
        ]))
    }

    // --- Honcho API ---

    pub fn honcho_snapshot_json(&self) -> JsonValue {
        self.state.lock().unwrap().honcho.to_json()
    }

    pub fn honcho_update_profile(
        &self,
        user_name: Option<&str>,
        assistant_name: Option<&str>,
        communication_style: Option<&str>,
        auto_learn: Option<bool>,
        dialectic_summary: Option<&str>,
    ) -> Result<JsonValue, String> {
        let mut guard = self.state.lock().unwrap();
        guard.honcho.update_profile(
            user_name,
            assistant_name,
            communication_style,
            auto_learn,
            dialectic_summary,
        )?;
        Ok(guard.honcho.to_json())
    }

    pub fn honcho_add_card(
        &self,
        category: &str,
        summary: &str,
        pinned: bool,
    ) -> Result<JsonValue, String> {
        let mut guard = self.state.lock().unwrap();
        let c = guard.honcho.add_card(category, summary, "manual", pinned)?;
        Ok(JsonValue::obj(vec![
            ("card", c.to_json()),
            ("honcho", guard.honcho.to_json()),
        ]))
    }

    pub fn honcho_delete_card(&self, id: &str) -> Result<JsonValue, String> {
        let mut guard = self.state.lock().unwrap();
        if !guard.honcho.delete_card(id)? {
            return Err(format!("Honcho card '{id}' not found"));
        }
        Ok(guard.honcho.to_json())
    }

    pub fn honcho_toggle_pin(&self, id: &str, pinned: bool) -> Result<JsonValue, String> {
        let mut guard = self.state.lock().unwrap();
        if !guard.honcho.toggle_pin(id, pinned)? {
            return Err(format!("Honcho card '{id}' not found"));
        }
        Ok(guard.honcho.to_json())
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
        let (conn, max_rung, policy) = {
            let guard = self.state.lock().unwrap();
            let c = guard
                .connectors
                .iter()
                .find(|c| c.id == id)
                .cloned()
                .ok_or_else(|| format!("unknown connector '{id}'"))?;
            (c, guard.session_token.max_rung, guard.tools.policy.clone())
        };

        let start = Instant::now();
        let (ok, message) = match conn.kind.as_str() {
            "mcp-stdio" => {
                if let Err(reason) = policy.check_program(&conn.target) {
                    (false, reason)
                } else if let Some(bin) = find_binary(&conn.target) {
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
            DeliberationStatus::NoAdmissibleCandidate { reason } => {
                let msg = format!("REFUSE tool '{name}': {reason}");
                Ok(ToolCallResult {
                    allowed: false,
                    refused_reason: Some(msg.clone()),
                    output: msg,
                    witness_seal: outcome.final_frame.witness_seal,
                    audit_head: outcome.audit_head,
                    world_state_hash: outcome.world_state_hash,
                })
            }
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
                    "palace_search" => {
                        let q = args.get("query").and_then(|v| v.as_str()).unwrap_or("");
                        let w = args.get("wing").and_then(|v| v.as_str());
                        let hits = guard.palace.search_drawers(q, w, 12);
                        JsonValue::Arr(hits.iter().map(|d| d.to_json()).collect()).to_json_string()
                    }
                    "palace_add_drawer" => {
                        let content = args
                            .get("content")
                            .and_then(|v| v.as_str())
                            .ok_or_else(|| "missing required string 'content'".to_string())?;
                        let wing = args.get("wing").and_then(|v| v.as_str()).unwrap_or("personal");
                        let room = args.get("room").and_then(|v| v.as_str()).unwrap_or("general");
                        let title = args.get("title").and_then(|v| v.as_str()).unwrap_or("");
                        let d = guard.palace.add_drawer(
                            wing,
                            room,
                            title,
                            content,
                            Vec::new(),
                            4,
                            "mcp",
                        )?;
                        d.to_json().to_json_string()
                    }
                    "palace_kg_query" => {
                        let q = args.get("query").and_then(|v| v.as_str()).unwrap_or("");
                        let hist = args
                            .get("include_historical")
                            .and_then(|v| v.as_bool())
                            .unwrap_or(false);
                        let res = guard.palace.kg_query(q, hist);
                        JsonValue::Arr(res.iter().map(|t| t.to_json()).collect()).to_json_string()
                    }
                    "palace_kg_add" => {
                        let s = args
                            .get("subject")
                            .and_then(|v| v.as_str())
                            .ok_or_else(|| "missing 'subject'".to_string())?;
                        let p = args
                            .get("predicate")
                            .and_then(|v| v.as_str())
                            .ok_or_else(|| "missing 'predicate'".to_string())?;
                        let o = args
                            .get("object")
                            .and_then(|v| v.as_str())
                            .ok_or_else(|| "missing 'object'".to_string())?;
                        let t = guard.palace.kg_add(s, p, o, 90, "mcp")?;
                        t.to_json().to_json_string()
                    }
                    "honcho_profile" => guard.honcho.to_json().to_json_string(),
                    "honcho_remember" => {
                        let summary = args
                            .get("summary")
                            .and_then(|v| v.as_str())
                            .ok_or_else(|| "missing required string 'summary'".to_string())?;
                        let cat = args
                            .get("category")
                            .and_then(|v| v.as_str())
                            .unwrap_or("fact");
                        let pinned = args
                            .get("pinned")
                            .and_then(|v| v.as_bool())
                            .unwrap_or(false);
                        let c = guard.honcho.add_card(cat, summary, "mcp", pinned)?;
                        c.to_json().to_json_string()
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
                    DeliberationStatus::NoAdmissibleCandidate { reason } => reason.as_bytes(),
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

fn run_chat_core(
    guard: &mut RuntimeState,
    prompt: &str,
    history: &[(String, String)],
    session_id_for_learn: &str,
    requested_rung: Option<CapabilityRung>,
) -> Result<(ChatTurnResult, Option<String>), String> {
    let start = Instant::now();

    let memory_saved = {
        let RuntimeState {
            honcho,
            palace,
            ..
        } = guard;
        honcho.auto_learn_from_message(prompt, session_id_for_learn, palace)
    };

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
    persist_emitted(guard, &outcome, prompt.as_bytes(), b"chat")?;

    let (reply, provider_used) = match outcome.status {
        DeliberationStatus::NoAdmissibleCandidate { reason } => (
            format!("No candidate action was selected ({reason})."),
            "refused".to_string(),
        ),
        DeliberationStatus::Refused(reason) => (
            format!(
                "I stopped that action for your safety ({}). You can adjust permissions anytime in **Settings -> Safety**.",
                reason.reason_str()
            ),
            "refused".to_string(),
        ),
        DeliberationStatus::LedgerError(err) => {
            return Err(format!("SPHIST/1 ledger error: {err:?}"));
        }
        DeliberationStatus::Collapsed => {
            if let Some(rec) = engram_hit_entry {
                guard.hybrid_stats.engram_turns += 1;
                (rec.response, "engram-o1".to_string())
            } else if has_coop && tok.max_rung >= CapabilityRung::Rung3ExternalNet {
                let mut chain = Vec::new();
                if let Some(ref primary) = guard.tools.coop_base_url {
                    let saved = guard
                        .tools
                        .memory
                        .as_ref()
                        .and_then(|m| m.config.key_for(primary))
                        .map(ToString::to_string);
                    let spec = ProviderSpec::resolve(
                        primary,
                        guard.tools.coop_model.as_deref(),
                        guard.tools.coop_api_key.clone().or(saved),
                    );
                    if spec.dialect != ProviderDialect::LocalKolibry {
                        chain.push(spec);
                    }
                }
                for fb in &guard.fallback_providers {
                    let saved = guard
                        .tools
                        .memory
                        .as_ref()
                        .and_then(|m| m.config.key_for(fb))
                        .map(ToString::to_string);
                    let spec = ProviderSpec::resolve(fb, None, saved);
                    if spec.dialect != ProviderDialect::LocalKolibry
                        && !chain
                            .iter()
                            .any(|x| x.id == spec.id && x.base_url == spec.base_url)
                    {
                        chain.push(spec);
                    }
                }
                let unified_ctx = build_unified_memory_context(
                    &guard.honcho,
                    &guard.palace,
                    guard.tools.memory.as_ref(),
                    prompt,
                    2400,
                );
                match query_with_fallback_history(&chain, &unified_ctx, history, prompt) {
                    Ok((pid, txt)) => {
                        guard.hybrid_stats.cloud_turns += 1;
                        (txt, pid)
                    }
                    Err(err) => {
                        guard.hybrid_stats.local_turns += 1;
                        (
                            synthesize_conversational_reply(
                                prompt,
                                &guard.honcho,
                                &guard.palace,
                                guard.tools.memory.as_ref(),
                                &guard.tools.workspace_root,
                                tok.max_rung,
                                Some(&err),
                                memory_saved.as_deref(),
                            ),
                            "kolibry-local-fallback".to_string(),
                        )
                    }
                }
            } else if has_coop {
                guard.hybrid_stats.local_turns += 1;
                let msg = "External AI is selected, but permissions are set below **Full Access**. Go to **Settings -> Safety** and choose **Full Access** (or switch provider once) to enable network models.";
                (
                    synthesize_conversational_reply(
                        prompt,
                        &guard.honcho,
                        &guard.palace,
                        guard.tools.memory.as_ref(),
                        &guard.tools.workspace_root,
                        tok.max_rung,
                        Some(msg),
                        memory_saved.as_deref(),
                    ),
                    "kolibry-local".to_string(),
                )
            } else {
                guard.hybrid_stats.local_turns += 1;
                (
                    synthesize_conversational_reply(
                        prompt,
                        &guard.honcho,
                        &guard.palace,
                        guard.tools.memory.as_ref(),
                        &guard.tools.workspace_root,
                        tok.max_rung,
                        None,
                        memory_saved.as_deref(),
                    ),
                    "kolibry-local".to_string(),
                )
            }
        }
    };

    guard.episode_seq += 1;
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
    Ok((
        ChatTurnResult {
            reply,
            provider_used,
            engram_hit: outcome.engram_hit,
            worker_mask: outcome.worker_mask,
            winning_band: band_name(outcome.winning_band),
            frame: outcome.final_frame,
            audit_head: outcome.audit_head,
            world_state_hash: outcome.world_state_hash,
            latency_us,
        },
        memory_saved,
    ))
}

#[allow(clippy::too_many_arguments)]
fn synthesize_conversational_reply(
    prompt: &str,
    honcho: &HonchoStore,
    palace: &MemPalace,
    memory_store: Option<&MemoryStore>,
    workspace_root: &Path,
    max_rung: CapabilityRung,
    provider_err: Option<&str>,
    memory_saved: Option<&str>,
) -> String {
    let trimmed = prompt.trim();
    let lower = trimmed.to_ascii_lowercase();
    let clean_words = lower
        .trim_matches(|c: char| !c.is_alphanumeric() && !c.is_whitespace())
        .to_string();

    if let Some(saved_fact) = memory_saved
        && (clean_words.starts_with("remember")
            || clean_words.starts_with("don't forget")
            || clean_words.starts_with("dont forget")
            || clean_words.starts_with("my name is")
            || clean_words.starts_with("call me")
            || clean_words.starts_with("please note"))
    {
        return format!(
            "Got it! I saved that to your **Memory Palace** and **Honcho** profile:\n\n- **{}**\n\nI'll keep this in mind in future conversations.",
            saved_fact
        );
    }

    let is_greeting = matches!(
        clean_words.as_str(),
        "hi" | "hello"
            | "hey"
            | "yo"
            | "hola"
            | "howdy"
            | "sup"
            | "servus"
            | "szia"
            | "good morning"
            | "good afternoon"
            | "good evening"
            | "hi there"
            | "hello there"
            | "hey there"
    ) || clean_words.starts_with("hello aristotele")
        || clean_words.starts_with("hi aristotele")
        || clean_words.starts_with("hey aristotele");

    if is_greeting {
        let greeting = if honcho.user_name.is_empty() {
            format!("Hello! I'm **{}**, your private AI assistant.", honcho.assistant_name)
        } else {
            format!(
                "Hello, **{}**! Good to see you again.",
                honcho.user_name
            )
        };
        let drawer_cnt = palace.drawers.len();
        let card_cnt = honcho.peer_cards.len();
        let mut out = format!(
            "{greeting}\n\n\
I'm currently running in **Offline Mode** right on your device — private, instant, and ready to organize what matters.\n\n\
**What I can help you with right now:**\n\
- **Remember anything:** Say *\"Remember that I prefer concise replies\"* or open **Memory** ({drawer_cnt} palace notes, {card_cnt} profile cards).\n\
- **Organize ideas & projects:** Start multiple chats in the sidebar anytime — everything stays saved locally.\n\
- **Connect an AI brain anytime:** Open **AI Models** and click **Auto-Detect Local AI** (Ollama / LM Studio) or paste an OpenAI / Claude / Gemini API key."
        );
        if let Some(err) = provider_err {
            out.push_str(&format!("\n\n*(Note: couldn't reach your configured external model yet: {err})*"));
        }
        return out;
    }

    if lower.contains("what do you remember")
        || lower.contains("what do you know about me")
        || lower.contains("who am i")
        || lower.contains("what's my name")
        || lower.contains("what is my name")
        || lower.contains("show my memor")
    {
        let mut out = String::from("Here is what I currently know from **Honcho** and your **Memory Palace**:\n\n");
        if !honcho.user_name.is_empty() {
            out.push_str(&format!("- **Your name:** {}\n", honcho.user_name));
        }
        out.push_str(&format!("- **Preferred style:** {}\n", honcho.communication_style));
        if !honcho.peer_cards.is_empty() {
            out.push_str("\n**Honcho Profile Notes:**\n");
            for c in honcho.peer_cards.iter().take(6) {
                out.push_str(&format!("- [{}] {}\n", c.category, c.summary));
            }
        }
        let drawers: Vec<_> = palace
            .search_drawers("", None, 5)
            .into_iter()
            .filter(|d| d.id != "drw-welcome")
            .collect();
        if !drawers.is_empty() {
            out.push_str("\n**Recent Memory Palace Drawers:**\n");
            for d in drawers {
                out.push_str(&format!("- **{}** ({}/{}): {}\n", d.title, d.wing, d.room, d.content));
            }
        }
        let facts = palace.kg_query("", false);
        if !facts.is_empty() {
            out.push_str("\n**Active Knowledge Graph Facts:**\n");
            for f in facts.into_iter().take(5) {
                out.push_str(&format!("- {} {} {}\n", f.subject, f.predicate, f.object));
            }
        }
        if honcho.user_name.is_empty() && honcho.peer_cards.is_empty() && palace.drawers.len() <= 1 {
            out.push_str("\nWe're just getting started! Tell me your name, preferences, or what you're working on and I'll remember it cleanly.");
        }
        return out;
    }

    if lower.contains("what can you do")
        || lower == "help"
        || lower.contains("how do i connect")
        || lower.contains("how to connect")
    {
        return "Here is how to get the most out of **Aristotele**:\n\n\
1. **Chat & Sessions:** Keep different topics separated with **+ New Chat** in the left sidebar.\n\
2. **Memory (MemPalace + Honcho):** Save notes into Wings & Rooms, track facts over time, and customize how Aristotele adapts to you.\n\
3. **AI Models:** Click **AI Models -> Auto-Detect Local AI** to connect Ollama or LM Studio with one click, or save an API key for Claude, OpenAI, Gemini, or OpenRouter.\n\
4. **Themes:** Pick from 6 themes using the color dots in the top bar or **Settings -> Appearance**."
            .to_string();
    }

    if (lower.contains("list files") || lower.contains("what files") || lower.contains("show files"))
        && max_rung >= CapabilityRung::Rung1WorkspaceRead
        && let Ok(entries) = std::fs::read_dir(workspace_root)
    {
        let mut names: Vec<String> = entries
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|n| !n.starts_with('.'))
            .take(18)
            .collect();
        names.sort();
        if !names.is_empty() {
            return format!(
                "Here are the top-level items in your workspace (`{}`):\n\n- {}",
                workspace_root.file_name().and_then(|s| s.to_str()).unwrap_or("workspace"),
                names.join("\n- ")
            );
        }
    }

    // Search MemPalace and MEMORY.md for anything relevant before answering.
    let mut relevant = Vec::new();
    for d in palace
        .search_drawers(trimmed, None, 3)
        .into_iter()
        .filter(|d| d.id != "drw-welcome")
    {
        relevant.push(format!("- **{}** ({}/{}): {}", d.title, d.wing, d.room, d.content));
    }
    if let Some(mem) = memory_store {
        for hit in mem.search_memory(trimmed).into_iter().take(3) {
            relevant.push(format!("- {hit}"));
        }
    }

    let mut out = String::new();
    if let Some(saved_fact) = memory_saved {
        out.push_str(&format!("Remembered: **{}**\n\n", saved_fact));
    }
    if !relevant.is_empty() {
        out.push_str("Here is what I found in your saved memories:\n\n");
        out.push_str(&relevant.join("\n"));
        out.push_str("\n\n");
    }

    if let Some(err) = provider_err {
        out.push_str(&format!(
            "I tried calling your selected AI model, but couldn't get a response right now:\n> {}\n\n\
You can check your key or switch providers anytime in **AI Models**.",
            err
        ));
    } else if relevant.is_empty() {
        out.push_str(&format!(
            "I'm currently in **Offline Mode**, so I don't have a conversational language model connected for open-ended answers to \"{}\".\n\n\
To enable full AI replies:\n\
- Click **AI Models -> Auto-Detect Local AI** (works great with free local **Ollama** or **LM Studio**), or\n\
- Paste an API key for **Claude**, **OpenAI**, **Gemini**, or **OpenRouter**.",
            trimmed
        ));
    } else {
        out.push_str("*(Connect a model in **AI Models** anytime for full AI synthesis around these notes.)*");
    }
    out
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
    let saved_key_providers: Vec<JsonValue> = guard
        .tools
        .memory
        .as_ref()
        .map(|m| {
            m.config
                .provider_keys
                .iter()
                .filter(|(_, v)| !v.trim().is_empty())
                .map(|(k, _)| JsonValue::Str(k.clone()))
                .collect()
        })
        .unwrap_or_default();
    JsonValue::obj(vec![
        ("primary_provider", JsonValue::Str(primary)),
        ("default_model", JsonValue::Str(model)),
        ("default_rung", JsonValue::Int(guard.session_token.max_rung as i64)),
        (
            "default_rung_label",
            JsonValue::Str(guard.session_token.max_rung.as_str().to_string()),
        ),
        ("theme", JsonValue::Str(guard.theme.clone())),
        ("developer_mode", JsonValue::Bool(guard.developer_mode)),
        ("saved_key_providers", JsonValue::Arr(saved_key_providers)),
        ("honcho_user_name", JsonValue::Str(guard.honcho.user_name.clone())),
        ("palace_stats", guard.palace.stats_json()),
        ("firebase", guard.firebase.to_json()),
        ("hybrid_stats", guard.hybrid_stats.to_json()),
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
        ("workspace_root", JsonValue::Str(guard.tools.workspace_root.display().to_string())),
        ("home_dir", JsonValue::Str(home_dir)),
        ("memory_ready", JsonValue::Bool(guard.tools.memory.is_some())),
        (
            "security",
            JsonValue::obj(vec![
                ("host_rebinding_guard", JsonValue::Bool(true)),
                ("loopback_cors_csrf", JsonValue::Bool(true)),
                ("private_atomic_files", JsonValue::Bool(true)),
                ("curl_config_secrets", JsonValue::Bool(true)),
                ("cli_bridge_allowlist", JsonValue::Bool(true)),
                ("unsafe_blocks_workspace", JsonValue::Int(0)),
                ("max_concurrent_http", JsonValue::Int(64)),
            ]),
        ),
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
                if tcp_probe_fast(&hp, Duration::from_millis(15)) {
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
