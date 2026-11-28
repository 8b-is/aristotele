//! Hermes- & smart-vault-inspired default persistent memory, user config, and safety policy.

use crate::json::JsonValue;
use aristotele_spherepop::CapabilityRung;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

const DEFAULT_MEMORY_MD: &str = "# Aristotele Persistent Memory\n\n\
Long-term architectural facts, workspace conventions, and verified findings are recorded here.\n\n\
## Verified Insights\n";

const DEFAULT_USER_MD: &str = "# User Profile\n\n\
- Preferred style: direct, concise, engineering-first\n\
- OS targets: macOS Apple Silicon, Linux x86_64/ARM64, Windows, `#![no_std]` bare-metal\n";

const DEFAULT_SOUL_MD: &str = "# Aristotele Identity (Sovereign BeeHive)\n\n\
You run on deterministic `SPHIST/1` + `0x62` causal witnesses, `F_TOSS` 9-step attenuation,\n\
and `kolibry` bare-metal ternary + `omnispherepop` `pack5` acceleration.\n\
Reasons are never permissions: tool effects execute only with valid `honest-auth` witnesses.\n";

/// Persisted user configuration stored at `<home>/config.json`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UserConfig {
    pub primary_provider: String,
    pub fallback_providers: Vec<String>,
    pub default_model: String,
    pub default_rung: u8,
}

impl Default for UserConfig {
    fn default() -> Self {
        Self {
            primary_provider: "kolibry".to_string(),
            fallback_providers: vec![
                "ollama".to_string(),
                "osaurus".to_string(),
                "openrouter".to_string(),
                "anthropic".to_string(),
                "gemini".to_string(),
                "openai".to_string(),
            ],
            default_model: "kolibry-pack5".to_string(),
            default_rung: CapabilityRung::Rung1WorkspaceRead as u8,
        }
    }
}

impl UserConfig {
    pub fn to_json(&self) -> JsonValue {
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
        cfg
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

/// Persistent default memory store (`MEMORY.md`, `USER.md`, `SOUL.md`, `config.json`, `policy.json`).
#[derive(Clone, Debug)]
pub struct MemoryStore {
    pub home_dir: PathBuf,
    pub config: UserConfig,
    pub policy: PolicyConfig,
}

impl MemoryStore {
    /// Load or initialize `~/.aristotele` without overwriting existing user memory files.
    pub fn open_or_bootstrap(home_dir: PathBuf) -> Result<Self, String> {
        fs::create_dir_all(&home_dir)
            .map_err(|e| format!("failed creating home dir {}: {e}", home_dir.display()))?;
        fs::create_dir_all(home_dir.join("sessions"))
            .map_err(|e| format!("failed creating sessions dir: {e}"))?;
        fs::create_dir_all(home_dir.join("skills"))
            .map_err(|e| format!("failed creating skills dir: {e}"))?;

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
            fs::write(&cfg_path, cfg.to_json().to_json_string())
                .map_err(|e| format!("failed writing {}: {e}", cfg_path.display()))?;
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
            fs::write(&pol_path, pol.to_json().to_json_string())
                .map_err(|e| format!("failed writing {}: {e}", pol_path.display()))?;
            pol
        };

        Ok(Self {
            home_dir,
            config,
            policy,
        })
    }

    pub fn save_config(&self) -> Result<(), String> {
        fs::write(
            self.home_dir.join("config.json"),
            self.config.to_json().to_json_string(),
        )
        .map_err(|e| format!("failed saving config.json: {e}"))
    }

    pub fn default_wal_path(&self) -> PathBuf {
        self.home_dir.join("sessions").join("default.wal")
    }

    pub fn default_engram_path(&self) -> PathBuf {
        self.home_dir.join("sessions").join("engram.tsv")
    }

    pub fn read_doc(&self, doc_name: &str) -> Result<String, String> {
        let safe = match doc_name {
            "MEMORY.md" | "memory" => "MEMORY.md",
            "USER.md" | "user" => "USER.md",
            "SOUL.md" | "soul" => "SOUL.md",
            other => {
                return Err(format!(
                    "unknown memory document '{other}' (expected MEMORY.md, USER.md, or SOUL.md)"
                ));
            }
        };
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
            ("agent", JsonValue::Str("aristotele-v0.2.0".to_string())),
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

fn write_if_missing(path: &Path, contents: &str) -> Result<(), String> {
    if !path.exists() {
        fs::write(path, contents)
            .map_err(|e| format!("failed initializing {}: {e}", path.display()))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memory_bootstrap_append_search_and_policy() {
        let tmp = std::env::temp_dir().join(format!("aristotele_mem_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        let store = MemoryStore::open_or_bootstrap(tmp.clone()).unwrap();
        assert!(tmp.join("MEMORY.md").exists());
        assert!(tmp.join("USER.md").exists());
        assert!(tmp.join("SOUL.md").exists());
        assert!(tmp.join("config.json").exists());
        assert!(tmp.join("policy.json").exists());

        store
            .append_memory("Architecture", "kolibry pack5 runs in-process at 0x62 parity")
            .unwrap();
        let hits = store.search_memory("kolibry pack5");
        assert!(!hits.is_empty());

        assert!(store.policy.check_program("rm").is_err());
        assert!(store.policy.check_program("cargo").is_ok());

        let m8 = store
            .export_aye_consciousness_m8(&tmp, "deadbeef", 3, "macos/aarch64")
            .unwrap();
        let m8_txt = fs::read_to_string(m8).unwrap();
        assert!(m8_txt.contains("aye-consciousness-m8/v1"));

        let _ = fs::remove_dir_all(&tmp);
    }
}
