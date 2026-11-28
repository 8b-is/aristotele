//! Clean, OS-agnostic 6-tab ANSI TUI (`aristotele tui`) with zero external crates.

use aristotele_ayefire::{
    AristoteleRuntime, ConnectorConfig, SettingsUpdate, detect_available_providers, hex_encode,
    probe_ecosystem,
};
use std::fmt::Write as _;
use std::io::{self, BufRead, IsTerminal, Write as _};

const RESET: &str = "\x1b[0m";
const BOLD: &str = "\x1b[1m";
const DIM: &str = "\x1b[2m";
const GOLD: &str = "\x1b[38;5;220m";
const TEAL: &str = "\x1b[38;5;43m";
const ROSE: &str = "\x1b[38;5;203m";
const CYAN: &str = "\x1b[38;5;117m";

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum TuiTab {
    Chat = 1,
    Providers = 2,
    Integrations = 3,
    Connectors = 4,
    Memory = 5,
    Settings = 6,
}

impl TuiTab {
    pub fn from_name(name: &str) -> Option<Self> {
        match name.trim().to_ascii_lowercase().as_str() {
            "1" | "chat" | "/chat" => Some(Self::Chat),
            "2" | "providers" | "provider" | "/providers" => Some(Self::Providers),
            "3" | "integrations" | "ecosystem" | "/integrations" => Some(Self::Integrations),
            "4" | "connectors" | "connector" | "/connectors" => Some(Self::Connectors),
            "5" | "memory" | "mem" | "/memory" => Some(Self::Memory),
            "6" | "settings" | "audit" | "/settings" => Some(Self::Settings),
            _ => None,
        }
    }

    pub const fn all() -> [Self; 6] {
        [
            Self::Chat,
            Self::Providers,
            Self::Integrations,
            Self::Connectors,
            Self::Memory,
            Self::Settings,
        ]
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Chat => "1 Chat",
            Self::Providers => "2 Providers",
            Self::Integrations => "3 Integrations",
            Self::Connectors => "4 Connectors",
            Self::Memory => "5 Memory",
            Self::Settings => "6 Settings",
        }
    }
}

struct ChatItem {
    role: &'static str,
    text: String,
    meta: String,
    prompt_src: Option<String>,
}

pub struct TuiApp<'a> {
    rt: &'a AristoteleRuntime,
    tab: TuiTab,
    doc_name: String,
    mem_search_out: String,
    status_line: String,
    history: Vec<ChatItem>,
}

impl<'a> TuiApp<'a> {
    pub fn new(rt: &'a AristoteleRuntime, initial_tab: TuiTab) -> Self {
        Self {
            rt,
            tab: initial_tab,
            doc_name: "MEMORY.md".to_string(),
            mem_search_out: String::new(),
            status_line: "Type 1..6 to switch tabs, a command below, or 'q' to exit.".to_string(),
            history: Vec::new(),
        }
    }

    /// Render the current TUI screen into an ANSI-formatted String (easy to test cleanly).
    pub fn render_screen(&self) -> String {
        let mut out = String::with_capacity(4096);
        let hw = AristoteleRuntime::hardware_profile();
        let snap = self.rt.settings_snapshot();
        let prov = snap
            .get("primary_provider")
            .and_then(|v| v.as_str())
            .unwrap_or("kolibry");
        let model = snap
            .get("default_model")
            .and_then(|v| v.as_str())
            .unwrap_or("kolibry-pack5");
        let rung = snap
            .get("default_rung_label")
            .and_then(|v| v.as_str())
            .unwrap_or("Rung1WorkspaceRead");
        let sp = self.rt.sphist_summary().ok();
        let events = sp.as_ref().map(|s| s.events).unwrap_or(0);

        let _ = writeln!(
            out,
            "{GOLD}{BOLD}┌──────────────────────────────────────────────────────────────────────────────┐{RESET}"
        );
        let _ = writeln!(
            out,
            "{GOLD}{BOLD}│{RESET} {GOLD}{BOLD}0x62 Aristotele v{}{RESET}  {DIM}|{RESET} {TEAL}{}/{}{RESET}  {DIM}|{RESET} prov={BOLD}{}{RESET} ({})  {DIM}|{RESET} {}  {DIM}|{RESET} SPHIST={}",
            env!("CARGO_PKG_VERSION"),
            hw.os,
            hw.arch,
            prov,
            model,
            rung,
            events
        );
        let _ = write!(out, "{GOLD}{BOLD}├──────────────────────────────────────────────────────────────────────────────┤{RESET}\n│ ");
        for t in TuiTab::all() {
            if t == self.tab {
                let _ = write!(out, "{GOLD}{BOLD}[{}]{RESET} ", t.label());
            } else {
                let _ = write!(out, "{DIM} {} {RESET} ", t.label());
            }
        }
        let _ = writeln!(
            out,
            "\n{GOLD}{BOLD}└──────────────────────────────────────────────────────────────────────────────┘{RESET}"
        );

        match self.tab {
            TuiTab::Chat => self.render_chat(&mut out),
            TuiTab::Providers => self.render_providers(&mut out),
            TuiTab::Integrations => self.render_integrations(&mut out),
            TuiTab::Connectors => self.render_connectors(&mut out),
            TuiTab::Memory => self.render_memory(&mut out),
            TuiTab::Settings => self.render_settings(&mut out),
        }

        let _ = writeln!(
            out,
            "{DIM}────────────────────────────────────────────────────────────────────────────────{RESET}"
        );
        let _ = writeln!(out, "{CYAN}Status:{RESET} {}", self.status_line);
        let _ = writeln!(
            out,
            "{DIM}Tabs: [1]Chat [2]Providers [3]Integrations [4]Connectors [5]Memory [6]Settings | [q]uit{RESET}"
        );
        out
    }

    fn render_chat(&self, out: &mut String) {
        let _ = writeln!(out, "{BOLD}BeeHive Studio Chat{RESET} {DIM}(O(1) Engrams -> F_TOSS 9-step -> Local/Co-op LLM){RESET}");
        if self.history.is_empty() {
            let _ = writeln!(
                out,
                "  {DIM}No messages yet. Type any question, or switch to [2]/[4]/[6] to configure.{RESET}\n"
            );
        } else {
            let start = self.history.len().saturating_sub(6);
            for item in &self.history[start..] {
                let prefix = if item.role == "you" {
                    format!("{GOLD}you>{RESET}")
                } else {
                    format!("{TEAL}bot>{RESET}")
                };
                for (i, line) in item.text.lines().take(6).enumerate() {
                    if i == 0 {
                        let _ = writeln!(out, "  {prefix} {line}");
                    } else {
                        let _ = writeln!(out, "       {line}");
                    }
                }
                if !item.meta.is_empty() {
                    let _ = writeln!(out, "       {DIM}{}{RESET}", item.meta);
                }
            }
        }
        let _ = writeln!(
            out,
            "{DIM}Actions: type prompt to ask | /promote (cache last reply in Engram) | 1..6 tab{RESET}"
        );
    }

    fn render_providers(&self, out: &mut String) {
        let snap = self.rt.settings_snapshot();
        let active = snap
            .get("primary_provider")
            .and_then(|v| v.as_str())
            .unwrap_or("kolibry");
        let _ = writeln!(out, "{BOLD}Model Providers (23 Built-In Presets){RESET}");
        for p in detect_available_providers() {
            let mark = if p.id == active { "*" } else { " " };
            let state = if p.available {
                format!("{TEAL}READY{RESET}")
            } else {
                format!("{DIM}idle {RESET}")
            };
            let _ = writeln!(
                out,
                " {GOLD}{mark}{RESET} [{state}] {:<11} {:<17} model={:<28} {DIM}{}{RESET}",
                p.id, p.dialect, p.default_model, p.detail
            );
        }
        let _ = writeln!(out, "{DIM}Actions: use <provider_id>  |  model <name>{RESET}");
    }

    fn render_integrations(&self, out: &mut String) {
        let _ = writeln!(out, "{BOLD}Protocol Seams & 8b-is Sovereign Ecosystem{RESET}");
        let _ = writeln!(
            out,
            "  {TEAL}OpenAI API:{RESET}    POST /v1/chat/completions  (JSON & SSE streaming)"
        );
        let _ = writeln!(
            out,
            "  {TEAL}Anthropic API:{RESET} POST /v1/messages          (Claude Code drop-in)"
        );
        let _ = writeln!(
            out,
            "  {TEAL}MCP 2.0:{RESET}       `aristotele mcp` (stdio) & POST /mcp"
        );
        let _ = writeln!(
            out,
            "  {TEAL}A2A & Webhook:{RESET} GET /.well-known/agent.json | POST /a2a | POST /v1/webhook\n"
        );
        for e in probe_ecosystem() {
            let st = if let Some(ref b) = e.detected_binary {
                format!("{TEAL}bin: {}{RESET}", b.display())
            } else if e.in_process {
                format!("{GOLD}in-process{RESET}")
            } else {
                format!("{DIM}catalog{RESET}")
            };
            let _ = writeln!(
                out,
                "  - {:<24} [{st}]  {DIM}{}{RESET}",
                e.name, e.mcp_hint
            );
        }
    }

    fn render_connectors(&self, out: &mut String) {
        let _ = writeln!(out, "{BOLD}Connectors (MCP Servers, CLIs, OpenAI Endpoints, Webhooks){RESET}");
        let arr = self.rt.list_connectors_json();
        if let Some(items) = arr.as_array() {
            for c in items {
                let id = c.get("id").and_then(|v| v.as_str()).unwrap_or("");
                let kind = c.get("kind").and_then(|v| v.as_str()).unwrap_or("");
                let enabled = c.get("enabled").and_then(|v| v.as_bool()).unwrap_or(false);
                let target = c.get("target").and_then(|v| v.as_str()).unwrap_or("");
                let rung = c.get("required_rung").and_then(|v| v.as_i64()).unwrap_or(2);
                let detail = c.get("status_detail").and_then(|v| v.as_str()).unwrap_or("");
                let on = if enabled {
                    format!("{TEAL}ON {RESET}")
                } else {
                    format!("{ROSE}off{RESET}")
                };
                let _ = writeln!(
                    out,
                    "  [{on}] {BOLD}{:<16}{RESET} {:<15} R{rung}  {:<26} {DIM}({detail}){RESET}",
                    id, kind, target
                );
            }
        }
        let _ = writeln!(
            out,
            "{DIM}Actions: toggle <id> | test <id> | add <id> <kind> <target> | del <id>{RESET}"
        );
    }

    fn render_memory(&self, out: &mut String) {
        let _ = writeln!(
            out,
            "{BOLD}Default Persistent Memory ({}) | Engrams: {} | Skills: {}{RESET}",
            self.doc_name,
            self.rt.engram_count(),
            self.rt.list_skills().len()
        );
        match self.rt.read_memory_doc(&self.doc_name) {
            Ok(txt) => {
                for line in txt.lines().take(12) {
                    let _ = writeln!(out, "  {line}");
                }
            }
            Err(e) => {
                let _ = writeln!(out, "  {DIM}{e}{RESET}");
            }
        }
        if !self.mem_search_out.is_empty() {
            let _ = writeln!(out, "\n  {CYAN}Search Hits:{RESET}\n{}", self.mem_search_out);
        }
        let _ = writeln!(
            out,
            "{DIM}Actions: doc <memory|user|soul> | add <note> | search <query>{RESET}"
        );
    }

    fn render_settings(&self, out: &mut String) {
        let s = self.rt.settings_snapshot();
        let _ = writeln!(out, "{BOLD}Straightforward Settings & SPHIST/1 Audit{RESET}");
        let get_str = |k: &str| s.get(k).and_then(|v| v.as_str()).unwrap_or("");
        let _ = writeln!(out, "  Primary Provider:   {GOLD}{}{RESET}", get_str("primary_provider"));
        let _ = writeln!(out, "  Default Model:      {}", get_str("default_model"));
        let _ = writeln!(
            out,
            "  Capability Rung:    {TEAL}Rung {} ({}){RESET}",
            s.get("default_rung").and_then(|v| v.as_i64()).unwrap_or(1),
            get_str("default_rung_label")
        );
        let _ = writeln!(
            out,
            "  Fallback Chain:     {}",
            s.get("fallback_providers")
                .map(|v| v.to_json_string())
                .unwrap_or_default()
        );
        let _ = writeln!(
            out,
            "  Policy Denied:      {}",
            s.get("denied_programs")
                .map(|v| v.to_json_string())
                .unwrap_or_default()
        );
        let _ = writeln!(
            out,
            "  Policy Allowed:     {}",
            s.get("allowed_programs")
                .map(|v| v.to_json_string())
                .unwrap_or_default()
        );
        let _ = writeln!(out, "  Workspace Root:     {}", get_str("workspace_root"));
        let _ = writeln!(out, "  Home State Dir:     {}", get_str("home_dir"));
        if let Ok(sum) = self.rt.sphist_summary() {
            let _ = writeln!(
                out,
                "  SPHIST/1 Ledger:    events={} committed={} refused={} collapses={} head={}",
                sum.events,
                sum.committed_ops,
                sum.refused_ops,
                sum.collapse_count,
                hex_encode(&sum.audit_head)
            );
        }
        let _ = writeln!(
            out,
            "{DIM}Actions: provider <id> | model <name> | rung <0..3> | deny <p1,p2> | allow <p1,p2>{RESET}"
        );
    }

    /// Process one line of input in TUI mode; returns `false` when the user asks to quit.
    pub fn handle_input(&mut self, raw_line: &str) -> bool {
        let line = raw_line.trim();
        if line.is_empty() {
            return true;
        }
        if matches!(line, "q" | "/q" | "/quit" | "/exit" | "quit" | "exit") {
            return false;
        }
        if let Some(tab) = TuiTab::from_name(line) {
            self.tab = tab;
            self.status_line = format!("Switched to tab {}", tab.label());
            return true;
        }
        if matches!(line, "r" | "/refresh") {
            self.status_line = "State refreshed.".to_string();
            return true;
        }
        if matches!(line, "?" | "help" | "/help") {
            self.status_line = "Switch tabs with 1..6; tab actions accept simple words like `use ollama`, `toggle smart-tree`, `rung 2`.".to_string();
            return true;
        }

        match self.tab {
            TuiTab::Chat => self.handle_chat_input(line),
            TuiTab::Providers => self.handle_providers_input(line),
            TuiTab::Integrations => {
                self.status_line = "Use 1..6 to navigate or run `aristotele serve` for HTTP endpoints.".to_string();
            }
            TuiTab::Connectors => self.handle_connectors_input(line),
            TuiTab::Memory => self.handle_memory_input(line),
            TuiTab::Settings => self.handle_settings_input(line),
        }
        true
    }

    fn handle_chat_input(&mut self, line: &str) {
        if line == "/promote" {
            if let Some(last_bot) = self.history.iter().rev().find(|m| m.role == "bot")
                && let Some(ref p) = last_bot.prompt_src
            {
                match self.rt.promote_engram(p, &last_bot.text, "tui-promoted") {
                    Ok(seal) => {
                        self.status_line = format!("Promoted to O(1) Engram (witness={})", hex_encode(&seal));
                    }
                    Err(e) => self.status_line = format!("Promote error: {e}"),
                }
            } else {
                self.status_line = "No previous reply to promote.".to_string();
            }
            return;
        }
        self.history.push(ChatItem {
            role: "you",
            text: line.to_string(),
            meta: String::new(),
            prompt_src: None,
        });
        match self.rt.handle_chat(line, None) {
            Ok(turn) => {
                let meta = format!(
                    "provider={} band={} engram_hit={} {}us witness={}",
                    turn.provider_used,
                    turn.winning_band,
                    turn.engram_hit,
                    turn.latency_us,
                    hex_encode(&turn.frame.witness_seal[..8])
                );
                self.history.push(ChatItem {
                    role: "bot",
                    text: turn.reply,
                    meta,
                    prompt_src: Some(line.to_string()),
                });
                self.status_line = "Sealed reply in SPHIST/1.".to_string();
            }
            Err(e) => {
                self.status_line = format!("Chat error: {e}");
            }
        }
    }

    fn handle_providers_input(&mut self, line: &str) {
        if let Some(id) = line.strip_prefix("use ").map(str::trim) {
            let preset_model = detect_available_providers()
                .into_iter()
                .find(|p| p.id == id)
                .map(|p| p.default_model.to_string());
            let next_rung = if id == "kolibry" { None } else { Some(3) };
            match self.rt.update_settings(SettingsUpdate {
                primary_provider: Some(id.to_string()),
                default_model: preset_model,
                default_rung: next_rung,
                ..Default::default()
            }) {
                Ok(_) => self.status_line = format!("Active provider set to '{id}'"),
                Err(e) => self.status_line = format!("Failed: {e}"),
            }
        } else if let Some(m) = line.strip_prefix("model ").map(str::trim) {
            match self.rt.update_settings(SettingsUpdate {
                default_model: Some(m.to_string()),
                ..Default::default()
            }) {
                Ok(_) => self.status_line = format!("Default model set to '{m}'"),
                Err(e) => self.status_line = format!("Failed: {e}"),
            }
        } else {
            self.status_line = "Providers command: `use <id>` or `model <name>`".to_string();
        }
    }

    fn handle_connectors_input(&mut self, line: &str) {
        let parts: Vec<&str> = line.split_whitespace().collect();
        match parts.as_slice() {
            ["toggle", id] => {
                let current = self
                    .rt
                    .list_connectors_json()
                    .as_array()
                    .and_then(|arr| {
                        arr.iter()
                            .find(|c| c.get("id").and_then(|v| v.as_str()) == Some(*id))
                            .and_then(|c| c.get("enabled").and_then(|v| v.as_bool()))
                    })
                    .unwrap_or(false);
                match self.rt.toggle_connector(id, !current) {
                    Ok(_) => self.status_line = format!("Connector '{id}' -> {}", !current),
                    Err(e) => self.status_line = format!("Toggle error: {e}"),
                }
            }
            ["test", id] => match self.rt.test_connector(id) {
                Ok(res) => {
                    let ok = res.get("ok").and_then(|v| v.as_bool()).unwrap_or(false);
                    let msg = res.get("message").and_then(|v| v.as_str()).unwrap_or("");
                    let ms = res.get("latency_ms").and_then(|v| v.as_i64()).unwrap_or(0);
                    self.status_line = format!("[{} | {ms}ms] {id}: {msg}", if ok { "OK" } else { "FAIL" });
                }
                Err(e) => self.status_line = format!("Test error: {e}"),
            },
            ["del", id] => match self.rt.delete_connector(id) {
                Ok(_) => self.status_line = format!("Removed connector '{id}'"),
                Err(e) => self.status_line = format!("Delete error: {e}"),
            },
            ["add", id, kind, target, rest @ ..] => {
                let conn = ConnectorConfig {
                    id: (*id).to_string(),
                    name: (*id).to_string(),
                    kind: (*kind).to_string(),
                    enabled: true,
                    target: (*target).to_string(),
                    args: rest.iter().map(|s| (*s).to_string()).collect(),
                    required_rung: 2,
                    notes: "Added via TUI".to_string(),
                };
                match self.rt.upsert_connector(conn) {
                    Ok(_) => self.status_line = format!("Added connector '{id}'"),
                    Err(e) => self.status_line = format!("Add error: {e}"),
                }
            }
            _ => {
                self.status_line = "Connectors: `toggle <id>` | `test <id>` | `add <id> <kind> <target> [args...]` | `del <id>`".to_string();
            }
        }
    }

    fn handle_memory_input(&mut self, line: &str) {
        if let Some(d) = line.strip_prefix("doc ").map(str::trim) {
            self.doc_name = match d {
                "user" | "USER.md" => "USER.md".to_string(),
                "soul" | "SOUL.md" => "SOUL.md".to_string(),
                _ => "MEMORY.md".to_string(),
            };
            self.status_line = format!("Viewing {}", self.doc_name);
        } else if let Some(note) = line.strip_prefix("add ").map(str::trim) {
            match self.rt.append_memory_note("Verified Insights", note) {
                Ok(p) => self.status_line = format!("Saved note to {}", p.display()),
                Err(e) => self.status_line = format!("Memory error: {e}"),
            }
        } else if let Some(q) = line.strip_prefix("search ").map(str::trim) {
            let hits = self.rt.search_memory(q);
            self.mem_search_out = if hits.is_empty() {
                "  (no matches)".to_string()
            } else {
                hits.iter()
                    .take(6)
                    .map(|h| format!("  {h}"))
                    .collect::<Vec<_>>()
                    .join("\n")
            };
            self.status_line = format!("{} hit(s) for '{q}'", hits.len());
        } else {
            self.status_line = "Memory: `doc <memory|user|soul>` | `add <note>` | `search <query>`".to_string();
        }
    }

    fn handle_settings_input(&mut self, line: &str) {
        if let Some(p) = line.strip_prefix("provider ").map(str::trim) {
            match self.rt.update_settings(SettingsUpdate {
                primary_provider: Some(p.to_string()),
                ..Default::default()
            }) {
                Ok(_) => self.status_line = format!("Primary provider -> '{p}'"),
                Err(e) => self.status_line = format!("Settings error: {e}"),
            }
        } else if let Some(m) = line.strip_prefix("model ").map(str::trim) {
            match self.rt.update_settings(SettingsUpdate {
                default_model: Some(m.to_string()),
                ..Default::default()
            }) {
                Ok(_) => self.status_line = format!("Default model -> '{m}'"),
                Err(e) => self.status_line = format!("Settings error: {e}"),
            }
        } else if let Some(r_str) = line.strip_prefix("rung ").map(str::trim) {
            match r_str.parse::<u8>() {
                Ok(r) => match self.rt.update_settings(SettingsUpdate {
                    default_rung: Some(r),
                    ..Default::default()
                }) {
                    Ok(_) => self.status_line = format!("Capability rung -> Rung {r}"),
                    Err(e) => self.status_line = format!("Settings error: {e}"),
                },
                Err(_) => self.status_line = "Expected integer 0..=3".to_string(),
            }
        } else if let Some(list) = line.strip_prefix("deny ").map(str::trim) {
            let progs: Vec<String> = list
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
            match self.rt.update_settings(SettingsUpdate {
                denied_programs: Some(progs),
                ..Default::default()
            }) {
                Ok(_) => self.status_line = "Updated policy.json denied_programs".to_string(),
                Err(e) => self.status_line = format!("Policy error: {e}"),
            }
        } else if let Some(list) = line.strip_prefix("allow ").map(str::trim) {
            let progs: Vec<String> = list
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
            match self.rt.update_settings(SettingsUpdate {
                allowed_programs: Some(progs),
                ..Default::default()
            }) {
                Ok(_) => self.status_line = "Updated policy.json allowed_programs".to_string(),
                Err(e) => self.status_line = format!("Policy error: {e}"),
            }
        } else {
            self.status_line = "Settings: `provider <id>` | `model <name>` | `rung <0..3>` | `deny <p1,p2>` | `allow <p1,p2>`".to_string();
        }
    }
}

struct AltScreenGuard {
    active: bool,
}

impl Drop for AltScreenGuard {
    fn drop(&mut self) {
        if self.active {
            let _ = io::stdout().write_all(b"\x1b[?1049l\x1b[?25h");
            let _ = io::stdout().flush();
        }
    }
}

/// Run the interactive OS-agnostic TUI (or emit a single rendered snapshot if `once == true`).
pub fn run_tui(rt: &AristoteleRuntime, initial_tab: TuiTab, once: bool) -> Result<(), String> {
    let mut app = TuiApp::new(rt, initial_tab);
    if once {
        println!("{}", app.render_screen());
        return Ok(());
    }

    let is_tty = io::stdout().is_terminal();
    let _guard = AltScreenGuard { active: is_tty };
    let stdin = io::stdin();
    let mut stdout = io::stdout();
    let mut buf = String::new();

    if is_tty {
        let _ = stdout.write_all(b"\x1b[?1049h");
    }

    loop {
        if is_tty {
            let _ = stdout.write_all(b"\x1b[2J\x1b[H");
        }
        let screen = app.render_screen();
        stdout
            .write_all(screen.as_bytes())
            .map_err(|e| format!("TUI write error: {e}"))?;
        write!(stdout, "{GOLD}aristotele[{:?}]>{RESET} ", app.tab)
            .map_err(|e| format!("TUI prompt error: {e}"))?;
        stdout.flush().map_err(|e| format!("TUI flush error: {e}"))?;

        buf.clear();
        let n = stdin
            .lock()
            .read_line(&mut buf)
            .map_err(|e| format!("TUI read error: {e}"))?;
        if n == 0 {
            break;
        }
        if !app.handle_input(&buf) {
            break;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use aristotele_ayefire::RuntimeConfig;
    use aristotele_spherepop::CapabilityRung;

    #[test]
    fn tui_renders_all_six_tabs_cleanly() {
        let root = std::env::current_dir().unwrap();
        let rt = AristoteleRuntime::open(RuntimeConfig::for_workspace(
            root,
            CapabilityRung::Rung1WorkspaceRead,
        ))
        .unwrap();
        let mut app = TuiApp::new(&rt, TuiTab::Chat);
        for tab in TuiTab::all() {
            app.tab = tab;
            let frame = app.render_screen();
            assert!(frame.contains("Aristotele"));
            assert!(frame.contains(tab.label()));
        }
        assert!(app.handle_input("6"));
        assert_eq!(app.tab, TuiTab::Settings);
        assert!(app.handle_input("rung 2"));
        assert!(!app.handle_input("q"));
    }
}
