//! Hermes- & smart-vault-inspired default persistent memory, user config, and safety policy.

use crate::json::JsonValue;
use crate::providers::find_binary;
use aristotele_spherepop::CapabilityRung;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static ATOMIC_TMP_SEQ: AtomicU64 = AtomicU64::new(1);

pub(crate) fn strip_ctrl(s: &str) -> String {
    s.chars()
        .filter(|&c| c != '\r' && c != '\n' && c != '\0')
        .collect()
}

/// Ensure a directory exists with owner-only `0700` permissions on Unix.
pub(crate) fn ensure_private_dir(dir: &Path) -> Result<(), String> {
    fs::create_dir_all(dir)
        .map_err(|e| format!("failed creating {}: {e}", dir.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(dir, fs::Permissions::from_mode(0o700));
    }
    Ok(())
}

/// Atomically write a sensitive file via a `0600` temp file + rename.
pub(crate) fn write_private_atomic(path: &Path, bytes: &[u8]) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        ensure_private_dir(parent)?;
    }
    let seq = ATOMIC_TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let fname = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("state");
    let tmp = path.with_file_name(format!(".{fname}.tmp-{}-{seq}", std::process::id()));

    let mut opts = OpenOptions::new();
    opts.create(true).write(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    let mut f = opts
        .open(&tmp)
        .map_err(|e| format!("failed opening temp {}: {e}", tmp.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = f.set_permissions(fs::Permissions::from_mode(0o600));
    }
    if let Err(e) = f.write_all(bytes) {
        let _ = fs::remove_file(&tmp);
        return Err(format!("failed writing temp {}: {e}", tmp.display()));
    }
    if let Err(e) = f.flush() {
        let _ = fs::remove_file(&tmp);
        return Err(format!("failed flushing temp {}: {e}", tmp.display()));
    }
    drop(f);
    fs::rename(&tmp, path).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        format!("failed committing {}: {e}", path.display())
    })
}

const DEFAULT_MEMORY_MD: &str = "# Aristotele Persistent Memory\n\n\
Long-term architectural facts, workspace conventions, and verified findings are recorded here.\n\n\
## Verified Insights\n";

const DEFAULT_USER_MD: &str = "# User Profile\n\n\
- Preferred style: direct, concise, engineering-first\n\
- OS targets: macOS Apple Silicon, Linux x86_64/ARM64, Windows, `#![no_std]` core crates (`aarch64-unknown-none`)\n";

const DEFAULT_SOUL_MD: &str = "# Aristotele Identity\n\n\
You run on an append-only `SPHIST/1` audit WAL with `0x62` keyed-MAC headers, bounded 9-step `F_TOSS` routing,\n\
and `kolibry` ternary + `omnispherepop` `pack5` (`1.60 bpw`) CPU/Metal kernels.\n\
Reasons are never permissions: tool effects require configured capability rungs (`Rung0..=Rung3`).\n";

/// Persisted Firebase AI Logic hybrid routing configuration stored in `<home>/config.json`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FirebaseHybridConfig {
    pub enabled: bool,
    pub api_key: String,
    pub auth_domain: String,
    pub project_id: String,
    pub app_id: String,
    pub backend: String,
    pub inference_mode: String,
    pub cloud_model: String,
    pub app_check_site_key: String,
    pub app_check_debug: bool,
    pub google_search_grounding: bool,
    pub webmcp_tools: bool,
}

impl Default for FirebaseHybridConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            api_key: String::new(),
            auth_domain: String::new(),
            project_id: String::new(),
            app_id: String::new(),
            backend: "google_ai".to_string(),
            inference_mode: "prefer_on_device".to_string(),
            cloud_model: "gemini-3.8-flash".to_string(),
            app_check_site_key: String::new(),
            app_check_debug: false,
            google_search_grounding: false,
            webmcp_tools: true,
        }
    }
}

impl FirebaseHybridConfig {
    pub fn to_json(&self) -> JsonValue {
        JsonValue::obj(vec![
            ("enabled", JsonValue::Bool(self.enabled)),
            ("api_key", JsonValue::Str(self.api_key.clone())),
            ("auth_domain", JsonValue::Str(self.auth_domain.clone())),
            ("project_id", JsonValue::Str(self.project_id.clone())),
            ("app_id", JsonValue::Str(self.app_id.clone())),
            ("backend", JsonValue::Str(self.backend.clone())),
            ("inference_mode", JsonValue::Str(self.inference_mode.clone())),
            ("cloud_model", JsonValue::Str(self.cloud_model.clone())),
            (
                "app_check_site_key",
                JsonValue::Str(self.app_check_site_key.clone()),
            ),
            ("app_check_debug", JsonValue::Bool(self.app_check_debug)),
            (
                "google_search_grounding",
                JsonValue::Bool(self.google_search_grounding),
            ),
            ("webmcp_tools", JsonValue::Bool(self.webmcp_tools)),
        ])
    }

    pub fn from_json(val: &JsonValue) -> Self {
        let mut c = Self::default();
        if let Some(b) = val.get("enabled").and_then(|v| v.as_bool()) {
            c.enabled = b;
        }
        if let Some(s) = val.get("api_key").and_then(|v| v.as_str()) {
            c.api_key = strip_ctrl(s.trim());
        }
        if let Some(s) = val.get("auth_domain").and_then(|v| v.as_str()) {
            c.auth_domain = strip_ctrl(s.trim());
        }
        if let Some(s) = val.get("project_id").and_then(|v| v.as_str()) {
            c.project_id = strip_ctrl(s.trim());
        }
        if let Some(s) = val.get("app_id").and_then(|v| v.as_str()) {
            c.app_id = strip_ctrl(s.trim());
        }
        if let Some(s) = val.get("backend").and_then(|v| v.as_str()) {
            let norm = strip_ctrl(s.trim());
            c.backend = if norm == "agent_platform" || norm == "vertex_ai" {
                "agent_platform".to_string()
            } else {
                "google_ai".to_string()
            };
        }
        if let Some(s) = val.get("inference_mode").and_then(|v| v.as_str()) {
            let norm = strip_ctrl(s.trim());
            if matches!(
                norm.as_str(),
                "prefer_on_device" | "only_on_device" | "prefer_in_cloud" | "only_in_cloud"
            ) {
                c.inference_mode = norm;
            }
        }
        if let Some(s) = val.get("cloud_model").and_then(|v| v.as_str()) {
            let clean = strip_ctrl(s.trim());
            if !clean.is_empty() {
                c.cloud_model = clean;
            }
        }
        if let Some(s) = val.get("app_check_site_key").and_then(|v| v.as_str()) {
            c.app_check_site_key = strip_ctrl(s.trim());
        }
        if let Some(b) = val.get("app_check_debug").and_then(|v| v.as_bool()) {
            c.app_check_debug = b;
        }
        if let Some(b) = val.get("google_search_grounding").and_then(|v| v.as_bool()) {
            c.google_search_grounding = b;
        }
        if let Some(b) = val.get("webmcp_tools").and_then(|v| v.as_bool()) {
            c.webmcp_tools = b;
        }
        c
    }
}

/// Persisted user configuration stored at `<home>/config.json`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UserConfig {
    pub primary_provider: String,
    pub fallback_providers: Vec<String>,
    pub default_model: String,
    pub default_rung: u8,
    pub theme: String,
    pub developer_mode: bool,
    pub provider_keys: Vec<(String, String)>,
    pub firebase: FirebaseHybridConfig,
}

impl Default for UserConfig {
    fn default() -> Self {
        Self {
            primary_provider: "kolibry".to_string(),
            fallback_providers: vec![
                "ollama".to_string(),
                "openrouter".to_string(),
                "anthropic".to_string(),
                "gemini".to_string(),
                "openai".to_string(),
            ],
            default_model: "kolibry-pack5".to_string(),
            default_rung: CapabilityRung::Rung1WorkspaceRead as u8,
            theme: "midnight-honey".to_string(),
            developer_mode: false,
            provider_keys: Vec::new(),
            firebase: FirebaseHybridConfig::default(),
        }
    }
}

impl UserConfig {
    pub fn to_json(&self) -> JsonValue {
        let key_entries: Vec<(String, JsonValue)> = self
            .provider_keys
            .iter()
            .filter(|(k, v)| !k.trim().is_empty() && !v.trim().is_empty())
            .map(|(k, v)| (k.clone(), JsonValue::Str(v.clone())))
            .collect();
        JsonValue::obj(vec![
            (
                "primary_provider",
                JsonValue::Str(self.primary_provider.clone()),
            ),
            (
                "fallback_providers",
                JsonValue::Arr(
                    self.fallback_providers
                        .iter()
                        .map(|s| JsonValue::Str(s.clone()))
                        .collect(),
                ),
            ),
            ("default_model", JsonValue::Str(self.default_model.clone())),
            ("default_rung", JsonValue::Int(self.default_rung as i64)),
            ("theme", JsonValue::Str(self.theme.clone())),
            ("developer_mode", JsonValue::Bool(self.developer_mode)),
            ("provider_keys", JsonValue::Obj(key_entries)),
            ("firebase", self.firebase.to_json()),
        ])
    }

    pub fn from_json(val: &JsonValue) -> Self {
        let mut cfg = Self::default();
        if let Some(p) = val.get("primary_provider").and_then(|v| v.as_str()) {
            cfg.primary_provider = p.to_string();
        }
        if let Some(arr) = val.get("fallback_providers").and_then(|v| v.as_array()) {
            cfg.fallback_providers = arr
                .iter()
                .filter_map(|x| x.as_str().map(ToString::to_string))
                .collect();
        }
        if let Some(m) = val.get("default_model").and_then(|v| v.as_str()) {
            cfg.default_model = m.to_string();
        }
        if let Some(r) = val.get("default_rung").and_then(|v| v.as_u64()) {
            cfg.default_rung = (r.min(3)) as u8;
        }
        if let Some(t) = val.get("theme").and_then(|v| v.as_str())
            && !t.trim().is_empty()
        {
            cfg.theme = t.to_string();
        }
        if let Some(dm) = val.get("developer_mode").and_then(|v| v.as_bool()) {
            cfg.developer_mode = dm;
        }
        if let Some(entries) = val.get("provider_keys").and_then(|v| v.as_object()) {
            cfg.provider_keys = entries
                .iter()
                .filter_map(|(k, v)| {
                    v.as_str()
                        .filter(|s| !s.trim().is_empty())
                        .map(|s| (k.clone(), s.to_string()))
                })
                .collect();
        }
        if let Some(fb) = val.get("firebase") {
            cfg.firebase = FirebaseHybridConfig::from_json(fb);
        }
        cfg
    }

    pub fn key_for(&self, provider_id: &str) -> Option<&str> {
        let norm = provider_id.trim().to_ascii_lowercase();
        self.provider_keys
            .iter()
            .find(|(k, _)| k.to_ascii_lowercase() == norm)
            .map(|(_, v)| v.as_str())
    }

    pub fn set_key(&mut self, provider_id: &str, api_key: &str) {
        let norm = provider_id.trim().to_ascii_lowercase();
        if norm.is_empty() {
            return;
        }
        self.provider_keys.retain(|(k, _)| k.to_ascii_lowercase() != norm);
        let trimmed = api_key.trim();
        if !trimmed.is_empty() {
            self.provider_keys.push((norm, trimmed.to_string()));
        }
    }
}

/// Governance policy stored at `<home>/policy.json` (inspired by `agent-assembly`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PolicyConfig {
    pub denied_programs: Vec<String>,
    pub allowed_programs: Vec<String>,
}

impl Default for PolicyConfig {
    fn default() -> Self {
        Self {
            denied_programs: vec![
                "rm".to_string(),
                "mkfs".to_string(),
                "dd".to_string(),
                "shutdown".to_string(),
                "reboot".to_string(),
                "format".to_string(),
                "sh".to_string(),
                "bash".to_string(),
                "zsh".to_string(),
                "dash".to_string(),
                "fish".to_string(),
                "cmd".to_string(),
                "powershell".to_string(),
                "pwsh".to_string(),
                "sudo".to_string(),
                "su".to_string(),
                "doas".to_string(),
                "chmod".to_string(),
                "chown".to_string(),
                "kill".to_string(),
                "pkill".to_string(),
            ],
            allowed_programs: Vec::new(),
        }
    }
}

impl PolicyConfig {
    pub fn to_json(&self) -> JsonValue {
        JsonValue::obj(vec![
            (
                "denied_programs",
                JsonValue::Arr(
                    self.denied_programs
                        .iter()
                        .map(|s| JsonValue::Str(s.clone()))
                        .collect(),
                ),
            ),
            (
                "allowed_programs",
                JsonValue::Arr(
                    self.allowed_programs
                        .iter()
                        .map(|s| JsonValue::Str(s.clone()))
                        .collect(),
                ),
            ),
        ])
    }

    pub fn from_json(val: &JsonValue) -> Self {
        let mut pol = Self::default();
        if let Some(arr) = val.get("denied_programs").and_then(|v| v.as_array()) {
            pol.denied_programs = arr
                .iter()
                .filter_map(|x| x.as_str().map(ToString::to_string))
                .collect();
        }
        if let Some(arr) = val.get("allowed_programs").and_then(|v| v.as_array()) {
            pol.allowed_programs = arr
                .iter()
                .filter_map(|x| x.as_str().map(ToString::to_string))
                .collect();
        }
        pol
    }

    /// Check whether invoking `program` is permitted by `policy.json`.
    pub fn check_program(&self, program: &str) -> Result<(), String> {
        let basename = Path::new(program)
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or(program)
            .trim_end_matches(".exe")
            .to_ascii_lowercase();

        if self
            .denied_programs
            .iter()
            .any(|d| d.to_ascii_lowercase() == basename)
        {
            return Err(format!(
                "policy.json denied_programs blocks execution of '{basename}'"
            ));
        }
        if !self.allowed_programs.is_empty()
            && !self
                .allowed_programs
                .iter()
                .any(|a| a.to_ascii_lowercase() == basename)
        {
            return Err(format!(
                "policy.json allowed_programs excludes '{basename}'"
            ));
        }
        Ok(())
    }
}

/// Persistent external integration / connector definition stored in `<home>/connectors.json`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConnectorConfig {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub enabled: bool,
    pub target: String,
    pub args: Vec<String>,
    pub required_rung: u8,
    pub notes: String,
}

impl ConnectorConfig {
    pub fn to_json(&self) -> JsonValue {
        JsonValue::obj(vec![
            ("id", JsonValue::Str(self.id.clone())),
            ("name", JsonValue::Str(self.name.clone())),
            ("kind", JsonValue::Str(self.kind.clone())),
            ("enabled", JsonValue::Bool(self.enabled)),
            ("target", JsonValue::Str(self.target.clone())),
            (
                "args",
                JsonValue::Arr(
                    self.args
                        .iter()
                        .map(|s| JsonValue::Str(s.clone()))
                        .collect(),
                ),
            ),
            ("required_rung", JsonValue::Int(self.required_rung as i64)),
            ("notes", JsonValue::Str(self.notes.clone())),
        ])
    }

    pub fn from_json(val: &JsonValue) -> Option<Self> {
        let id = val.get("id")?.as_str()?.trim().to_string();
        if id.is_empty() {
            return None;
        }
        let name = val
            .get("name")
            .and_then(|v| v.as_str())
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(&id)
            .to_string();
        let kind = val
            .get("kind")
            .and_then(|v| v.as_str())
            .unwrap_or("mcp-stdio")
            .to_string();
        let enabled = val.get("enabled").and_then(|v| v.as_bool()).unwrap_or(true);
        let target = val
            .get("target")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let args = val
            .get("args")
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|x| x.as_str().map(ToString::to_string))
                    .collect()
            })
            .unwrap_or_default();
        let required_rung = val
            .get("required_rung")
            .and_then(|v| v.as_u64())
            .unwrap_or(2)
            .min(3) as u8;
        let notes = val
            .get("notes")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        Some(Self {
            id,
            name,
            kind,
            enabled,
            target,
            args,
            required_rung,
            notes,
        })
    }
}

/// Curated default connectors across 8b-is MCP servers, local inference daemons, and webhooks.
pub fn default_connectors() -> Vec<ConnectorConfig> {
    let has_bin = |b: &str| find_binary(b).is_some();
    vec![
        ConnectorConfig {
            id: "smart-tree".to_string(),
            name: "8b-is Smart Tree MCP".to_string(),
            kind: "mcp-stdio".to_string(),
            enabled: has_bin("st") || has_bin("smart-tree"),
            target: if has_bin("smart-tree") {
                "smart-tree".to_string()
            } else {
                "st".to_string()
            },
            args: vec!["--mcp".to_string()],
            required_rung: 2,
            notes: "MEM8 AST workspace tools & .aye_consciousness.m8 sync".to_string(),
        },
        ConnectorConfig {
            id: "crabcc".to_string(),
            name: "8b-is CrabCC Symbol Index".to_string(),
            kind: "cli-tool".to_string(),
            enabled: has_bin("crabcc"),
            target: "crabcc".to_string(),
            args: Vec::new(),
            required_rung: 2,
            notes: "47-4400x faster AST symbol query engine".to_string(),
        },
        ConnectorConfig {
            id: "smart-vault".to_string(),
            name: "8b-is Smart Vault Second Brain".to_string(),
            kind: "mcp-stdio".to_string(),
            enabled: has_bin("smart-vault"),
            target: "smart-vault".to_string(),
            args: vec!["--mcp".to_string()],
            required_rung: 2,
            notes: "#![no_std]+ASM Obsidian knowledge & memory graph".to_string(),
        },
        ConnectorConfig {
            id: "ospop".to_string(),
            name: "Omnispherepop Weight CLI".to_string(),
            kind: "cli-tool".to_string(),
            enabled: has_bin("ospop"),
            target: "ospop".to_string(),
            args: Vec::new(),
            required_rung: 2,
            notes: "1.6-bpw base-243 pack5 weight audit & capsule tooling".to_string(),
        },
        ConnectorConfig {
            id: "rusty-nanokvm".to_string(),
            name: "RustyNanoKVM Hardware MCP".to_string(),
            kind: "mcp-http".to_string(),
            enabled: false,
            target: "http://127.0.0.1:8088/mcp".to_string(),
            args: Vec::new(),
            required_rung: 3,
            notes: "Remote bare-metal HDMI/HID KVM control via MCP".to_string(),
        },
        ConnectorConfig {
            id: "substack-mcp".to_string(),
            name: "Substack MCP 2.0".to_string(),
            kind: "mcp-stdio".to_string(),
            enabled: has_bin("substack-mcp"),
            target: "substack-mcp".to_string(),
            args: Vec::new(),
            required_rung: 3,
            notes: "Zero-unsafe Rust Substack MCP server & reader bridge".to_string(),
        },
        ConnectorConfig {
            id: "ollama-local".to_string(),
            name: "Ollama Local OpenAI Endpoint".to_string(),
            kind: "openai-provider".to_string(),
            enabled: true,
            target: "http://127.0.0.1:11434/v1".to_string(),
            args: Vec::new(),
            required_rung: 3,
            notes: "Local LLM runtime at loopback port 11434".to_string(),
        },
        ConnectorConfig {
            id: "a6000-node".to_string(),
            name: "8b-is A6000 Sovereign GPU".to_string(),
            kind: "openai-provider".to_string(),
            enabled: false,
            target: "http://a6000.8b.is:8000/v1".to_string(),
            args: Vec::new(),
            required_rung: 3,
            notes: "LAN RTX 6000 Ada 48GB / high-VRAM cluster node".to_string(),
        },
        ConnectorConfig {
            id: "mempalace".to_string(),
            name: "External MemPalace MCP (Optional)".to_string(),
            kind: "mcp-stdio".to_string(),
            enabled: false,
            target: "mempalace".to_string(),
            args: Vec::new(),
            required_rung: 2,
            notes: "Optional external MemPalace MCP bridge (built-in native MemPalace is already active)".to_string(),
        },
    ]
}

/// Persistent default memory store (`MEMORY.md`, `USER.md`, `SOUL.md`, `config.json`, `policy.json`, `connectors.json`).
#[derive(Clone, Debug)]
pub struct MemoryStore {
    pub home_dir: PathBuf,
    pub config: UserConfig,
    pub policy: PolicyConfig,
    pub connectors: Vec<ConnectorConfig>,
}

impl MemoryStore {
    /// Load or initialize `~/.aristotele` without overwriting existing user memory files.
    pub fn open_or_bootstrap(home_dir: PathBuf) -> Result<Self, String> {
        ensure_private_dir(&home_dir)?;
        ensure_private_dir(&home_dir.join("sessions"))?;
        ensure_private_dir(&home_dir.join("skills"))?;

        write_if_missing(&home_dir.join("MEMORY.md"), DEFAULT_MEMORY_MD)?;
        write_if_missing(&home_dir.join("USER.md"), DEFAULT_USER_MD)?;
        write_if_missing(&home_dir.join("SOUL.md"), DEFAULT_SOUL_MD)?;

        let cfg_path = home_dir.join("config.json");
        let config = if cfg_path.exists() {
            let txt = fs::read_to_string(&cfg_path)
                .map_err(|e| format!("failed reading {}: {e}", cfg_path.display()))?;
            JsonValue::parse(&txt)
                .map(|v| UserConfig::from_json(&v))
                .unwrap_or_default()
        } else {
            let cfg = UserConfig::default();
            write_private_atomic(&cfg_path, cfg.to_json().to_json_string().as_bytes())?;
            cfg
        };

        let pol_path = home_dir.join("policy.json");
        let policy = if pol_path.exists() {
            let txt = fs::read_to_string(&pol_path)
                .map_err(|e| format!("failed reading {}: {e}", pol_path.display()))?;
            JsonValue::parse(&txt)
                .map(|v| PolicyConfig::from_json(&v))
                .unwrap_or_default()
        } else {
            let pol = PolicyConfig::default();
            write_private_atomic(&pol_path, pol.to_json().to_json_string().as_bytes())?;
            pol
        };

        let conn_path = home_dir.join("connectors.json");
        let connectors = if conn_path.exists() {
            let txt = fs::read_to_string(&conn_path)
                .map_err(|e| format!("failed reading {}: {e}", conn_path.display()))?;
            JsonValue::parse(&txt)
                .ok()
                .and_then(|v| v.as_array().map(|a| a.iter().filter_map(ConnectorConfig::from_json).collect()))
                .unwrap_or_else(default_connectors)
        } else {
            let conns = default_connectors();
            let raw = JsonValue::Arr(conns.iter().map(ConnectorConfig::to_json).collect())
                .to_json_string();
            write_private_atomic(&conn_path, raw.as_bytes())?;
            conns
        };

        Ok(Self {
            home_dir,
            config,
            policy,
            connectors,
        })
    }

    pub fn save_config(&self) -> Result<(), String> {
        let cfg_path = self.home_dir.join("config.json");
        write_private_atomic(&cfg_path, self.config.to_json().to_json_string().as_bytes())
    }

    pub fn save_policy(&self) -> Result<(), String> {
        write_private_atomic(
            &self.home_dir.join("policy.json"),
            self.policy.to_json().to_json_string().as_bytes(),
        )
    }

    pub fn save_connectors(&self) -> Result<(), String> {
        let arr = JsonValue::Arr(self.connectors.iter().map(ConnectorConfig::to_json).collect());
        write_private_atomic(
            &self.home_dir.join("connectors.json"),
            arr.to_json_string().as_bytes(),
        )
    }

    pub fn upsert_connector(&mut self, conn: ConnectorConfig) -> Result<(), String> {
        if let Some(existing) = self.connectors.iter_mut().find(|c| c.id == conn.id) {
            *existing = conn;
        } else {
            self.connectors.push(conn);
        }
        self.save_connectors()
    }

    pub fn toggle_connector(&mut self, id: &str, enabled: bool) -> Result<bool, String> {
        let Some(existing) = self.connectors.iter_mut().find(|c| c.id == id) else {
            return Ok(false);
        };
        existing.enabled = enabled;
        self.save_connectors()?;
        Ok(true)
    }

    pub fn delete_connector(&mut self, id: &str) -> Result<bool, String> {
        let before = self.connectors.len();
        self.connectors.retain(|c| c.id != id);
        if self.connectors.len() == before {
            return Ok(false);
        }
        self.save_connectors()?;
        Ok(true)
    }

    pub fn list_skills(&self) -> Vec<String> {
        let mut names = Vec::new();
        if let Ok(entries) = fs::read_dir(self.home_dir.join("skills")) {
            for ent in entries.flatten() {
                if ent.path().is_dir() {
                    names.push(ent.file_name().to_string_lossy().into_owned());
                }
            }
        }
        names.sort();
        names
    }

    pub fn write_doc(&self, doc_name: &str, content: &str) -> Result<PathBuf, String> {
        let safe = resolve_doc_name(doc_name)?;
        let path = self.home_dir.join(safe);
        fs::write(&path, content)
            .map_err(|e| format!("failed writing {}: {e}", path.display()))?;
        Ok(path)
    }

    pub fn default_wal_path(&self) -> PathBuf {
        self.home_dir.join("sessions").join("default.wal")
    }

    pub fn default_engram_path(&self) -> PathBuf {
        self.home_dir.join("sessions").join("engram.tsv")
    }

    pub fn read_doc(&self, doc_name: &str) -> Result<String, String> {
        let safe = resolve_doc_name(doc_name)?;
        let path = self.home_dir.join(safe);
        fs::read_to_string(&path).map_err(|e| format!("failed reading {}: {e}", path.display()))
    }

    /// Append a timestamped entry to `MEMORY.md` under `## <section>`.
    pub fn append_memory(&self, section: &str, note: &str) -> Result<PathBuf, String> {
        let trimmed = note.trim();
        if trimmed.is_empty() {
            return Err("memory note must not be empty".to_string());
        }
        let path = self.home_dir.join("MEMORY.md");
        let existing = fs::read_to_string(&path).unwrap_or_default();
        let ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let heading = format!("## {section}");

        if existing.contains(&heading) {
            let mut file = OpenOptions::new()
                .create(true)
                .append(true)
                .open(&path)
                .map_err(|e| format!("failed opening MEMORY.md: {e}"))?;
            writeln!(file, "- [{ts}] {trimmed}")
                .map_err(|e| format!("failed appending MEMORY.md: {e}"))?;
        } else {
            let mut updated = existing;
            if !updated.ends_with('\n') && !updated.is_empty() {
                updated.push('\n');
            }
            updated.push_str(&format!("\n{heading}\n- [{ts}] {trimmed}\n"));
            fs::write(&path, updated).map_err(|e| format!("failed writing MEMORY.md: {e}"))?;
        }
        Ok(path)
    }

    /// Case-insensitive line search across `MEMORY.md`, `USER.md`, `SOUL.md`, and `skills/*/SKILL.md`.
    pub fn search_memory(&self, query: &str) -> Vec<String> {
        let q = query.trim().to_ascii_lowercase();
        if q.is_empty() {
            return Vec::new();
        }
        let mut hits = Vec::new();
        for name in ["MEMORY.md", "USER.md", "SOUL.md"] {
            let p = self.home_dir.join(name);
            if let Ok(txt) = fs::read_to_string(&p) {
                for (i, line) in txt.lines().enumerate() {
                    if line.to_ascii_lowercase().contains(&q) {
                        hits.push(format!("{}:{}: {}", name, i + 1, line.trim()));
                    }
                }
            }
        }
        let skills_dir = self.home_dir.join("skills");
        if let Ok(entries) = fs::read_dir(skills_dir) {
            for ent in entries.flatten() {
                let sp = ent.path().join("SKILL.md");
                if let Ok(txt) = fs::read_to_string(&sp) {
                    for (i, line) in txt.lines().enumerate() {
                        if line.to_ascii_lowercase().contains(&q) {
                            let label = ent.file_name().to_string_lossy().into_owned();
                            hits.push(format!("skills/{label}/SKILL.md:{}: {}", i + 1, line.trim()));
                        }
                    }
                }
            }
        }
        hits
    }

    /// Build a bounded system prompt context preamble from `SOUL.md`, `USER.md`, and `MEMORY.md`.
    pub fn build_context_block(&self, max_chars: usize) -> String {
        let mut block = String::new();
        for name in ["SOUL.md", "USER.md", "MEMORY.md"] {
            if let Ok(txt) = self.read_doc(name) {
                let snippet: String = txt.chars().take(max_chars / 3).collect();
                block.push_str(&format!("[{name}]\n{}\n\n", snippet.trim()));
            }
        }
        block.chars().take(max_chars).collect()
    }

    /// Export a `.aye_consciousness.m8`-compatible summary for `8b-is/smart-tree` and `smart-vault`.
    pub fn export_aye_consciousness_m8(
        &self,
        target_dir: &Path,
        sphist_head_hex: &str,
        engram_count: usize,
        hw_label: &str,
    ) -> Result<PathBuf, String> {
        let mem = self.read_doc("MEMORY.md").unwrap_or_default();
        let mem_lines: Vec<&str> = mem
            .lines()
            .filter(|l| l.trim_start().starts_with("- "))
            .rev()
            .take(12)
            .collect();
        let m8_path = target_dir.join(".aye_consciousness.m8");
        let payload = JsonValue::obj(vec![
            ("format", JsonValue::Str("aye-consciousness-m8/v1".to_string())),
            ("agent", JsonValue::Str(concat!("aristotele-v", env!("CARGO_PKG_VERSION")).to_string())),
            ("sphist_audit_head", JsonValue::Str(sphist_head_hex.to_string())),
            ("engram_count", JsonValue::Int(engram_count as i64)),
            ("hardware", JsonValue::Str(hw_label.to_string())),
            (
                "primary_provider",
                JsonValue::Str(self.config.primary_provider.clone()),
            ),
            (
                "recent_memories",
                JsonValue::Arr(
                    mem_lines
                        .into_iter()
                        .map(|s| JsonValue::Str(s.to_string()))
                        .collect(),
                ),
            ),
        ])
        .to_json_string();
        fs::write(&m8_path, payload)
            .map_err(|e| format!("failed writing {}: {e}", m8_path.display()))?;
        Ok(m8_path)
    }
}

fn resolve_doc_name(doc_name: &str) -> Result<&'static str, String> {
    match doc_name {
        "MEMORY.md" | "memory" => Ok("MEMORY.md"),
        "USER.md" | "user" => Ok("USER.md"),
        "SOUL.md" | "soul" => Ok("SOUL.md"),
        other => Err(format!(
            "unknown memory document '{other}' (expected MEMORY.md, USER.md, or SOUL.md)"
        )),
    }
}

fn write_if_missing(path: &Path, contents: &str) -> Result<(), String> {
    if !path.exists() {
        fs::write(path, contents)
            .map_err(|e| format!("failed initializing {}: {e}", path.display()))?;
    }
    Ok(())
}

/// Resolve the OS-agnostic Aristotele state home directory (`$ARISTOTELE_HOME` or `~/.aristotele`).
pub fn resolve_default_home() -> PathBuf {
    if let Ok(custom) = std::env::var("ARISTOTELE_HOME")
        && !custom.trim().is_empty()
    {
        return PathBuf::from(custom);
    }
    if let Ok(home) = std::env::var("HOME")
        && !home.trim().is_empty()
    {
        return PathBuf::from(home).join(".aristotele");
    }
    if let Ok(profile) = std::env::var("USERPROFILE")
        && !profile.trim().is_empty()
    {
        return PathBuf::from(profile).join(".aristotele");
    }
    PathBuf::from(".aristotele")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memory_bootstrap_append_search_policy_and_connectors() {
        let tmp = std::env::temp_dir().join(format!("aristotele_mem_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        let mut store = MemoryStore::open_or_bootstrap(tmp.clone()).unwrap();
        assert!(tmp.join("MEMORY.md").exists());
        assert!(tmp.join("USER.md").exists());
        assert!(tmp.join("SOUL.md").exists());
        assert!(tmp.join("config.json").exists());
        assert!(tmp.join("policy.json").exists());
        assert!(tmp.join("connectors.json").exists());

        store
            .append_memory("Architecture", "kolibry pack5 runs in-process at 0x62 parity")
            .unwrap();
        let hits = store.search_memory("kolibry pack5");
        assert!(!hits.is_empty());

        store.write_doc("USER.md", "# Custom User\n").unwrap();
        assert_eq!(store.read_doc("USER.md").unwrap(), "# Custom User\n");

        assert!(store.policy.check_program("rm").is_err());
        assert!(store.policy.check_program("sh").is_err());
        assert!(store.policy.check_program("bash").is_err());
        assert!(store.policy.check_program("sudo").is_err());
        assert!(store.policy.check_program("/usr/bin/bash").is_err());
        assert!(store.policy.check_program("cargo").is_ok());

        let fb_sanitized = FirebaseHybridConfig::from_json(
            &JsonValue::parse(r#"{"enabled":true,"backend":"evil_backend","inference_mode":"bad_mode","api_key":"abc\ndef"}"#).unwrap(),
        );
        assert_eq!(fb_sanitized.backend, "google_ai");
        assert_eq!(fb_sanitized.inference_mode, "prefer_on_device");
        assert_eq!(fb_sanitized.api_key, "abcdef");

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = fs::metadata(tmp.join("config.json")).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode, 0o600);
        }

        store
            .upsert_connector(ConnectorConfig {
                id: "custom-mcp".to_string(),
                name: "Custom MCP".to_string(),
                kind: "mcp-stdio".to_string(),
                enabled: true,
                target: "echo".to_string(),
                args: vec!["--mcp".to_string()],
                required_rung: 2,
                notes: "test".to_string(),
            })
            .unwrap();
        assert!(store.toggle_connector("custom-mcp", false).unwrap());
        let reloaded = MemoryStore::open_or_bootstrap(tmp.clone()).unwrap();
        assert!(
            reloaded
                .connectors
                .iter()
                .any(|c| c.id == "custom-mcp" && !c.enabled)
        );
        assert!(store.delete_connector("custom-mcp").unwrap());

        let m8 = store
            .export_aye_consciousness_m8(&tmp, "deadbeef", 3, "macos/aarch64")
            .unwrap();
        let m8_txt = fs::read_to_string(m8).unwrap();
        assert!(m8_txt.contains("aye-consciousness-m8/v1"));

        let _ = fs::remove_dir_all(&tmp);
    }
}
