//! Clean, OS-agnostic 6-tab ANSI TUI (`aristotele tui`) with zero external crates.
//! Supports Hermes-style multi-session chat, MemPalace + Honcho memory, 6 theme palettes,
//! and friendly settings/connectors management.

use aristotele_ayefire::{
    AristoteleRuntime, ConnectorConfig, SettingsUpdate, detect_available_providers, hex_encode,
    probe_ecosystem,
};
use std::fmt::Write as _;
use std::io::{self, BufRead, IsTerminal, Write as _};

const RESET: &str = "\x1b[0m";
const BOLD: &str = "\x1b[1m";
const DIM: &str = "\x1b[2m";

struct Palette {
    accent: &'static str,
    good: &'static str,
    warn: &'static str,
    info: &'static str,
}

fn palette_for_theme(theme: &str) -> Palette {
    match theme {
        "daylight-paper" => Palette {
            accent: "\x1b[38;5;172m",
            good: "\x1b[38;5;30m",
            warn: "\x1b[38;5;160m",
            info: "\x1b[38;5;25m",
        },
        "nordic-frost" => Palette {
            accent: "\x1b[38;5;75m",
            good: "\x1b[38;5;48m",
            warn: "\x1b[38;5;203m",
            info: "\x1b[38;5;153m",
        },
        "matcha-sage" => Palette {
            accent: "\x1b[38;5;71m",
            good: "\x1b[38;5;35m",
            warn: "\x1b[38;5;167m",
            info: "\x1b[38;5;108m",
        },
        "sunset-ember" => Palette {
            accent: "\x1b[38;5;209m",
            good: "\x1b[38;5;44m",
            warn: "\x1b[38;5;204m",
            info: "\x1b[38;5;182m",
        },
        "high-contrast" => Palette {
            accent: "\x1b[93m",
            good: "\x1b[92m",
            warn: "\x1b[91m",
            info: "\x1b[97m",
        },
        _ => Palette {
            accent: "\x1b[38;5;220m",
            good: "\x1b[38;5;43m",
            warn: "\x1b[38;5;203m",
            info: "\x1b[38;5;117m",
        },
    }
}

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
            "2" | "providers" | "provider" | "models" | "/providers" => Some(Self::Providers),
            "3" | "integrations" | "ecosystem" | "apps" | "/integrations" => Some(Self::Integrations),
            "4" | "connectors" | "connector" | "/connectors" => Some(Self::Connectors),
            "5" | "memory" | "mem" | "palace" | "honcho" | "/memory" => Some(Self::Memory),
            "6" | "settings" | "audit" | "themes" | "/settings" => Some(Self::Settings),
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
            Self::Providers => "2 AI Models",
            Self::Integrations => "3 Apps",
            Self::Connectors => "4 Connectors",
            Self::Memory => "5 Memory",
            Self::Settings => "6 Settings",
        }
    }
}

struct ChatItem {
    role: &'static str,
    text: String,
    memory_saved: Option<String>,
    meta: String,
    prompt_src: Option<String>,
}

pub struct TuiApp<'a> {
    rt: &'a AristoteleRuntime,
    tab: TuiTab,
    session_id: Option<String>,
    session_title: String,
    dev_mode: bool,
    doc_name: String,
    mem_search_out: String,
    status_line: String,
    history: Vec<ChatItem>,
}

impl<'a> TuiApp<'a> {
    pub fn new(rt: &'a AristoteleRuntime, initial_tab: TuiTab) -> Self {
        let mut app = Self {
            rt,
            tab: initial_tab,
            session_id: None,
            session_title: "New chat".to_string(),
            dev_mode: false,
            doc_name: "MEMORY.md".to_string(),
            mem_search_out: String::new(),
            status_line: "Type 1..6 to switch tabs, a message to chat, or 'q' to quit.".to_string(),
            history: Vec::new(),
        };
        let list = rt.list_sessions_json();
        if let Some(first) = list.as_array().and_then(|a| a.first())
            && let Some(id) = first.get("id").and_then(|v| v.as_str())
        {
            app.load_session_by_id(id);
        }
        app
    }

    fn load_session_by_id(&mut self, id: &str) {
        if let Ok(sess) = self.rt.get_session_json(id) {
            self.session_id = Some(id.to_string());
            self.session_title = sess
                .get("title")
                .and_then(|v| v.as_str())
                .unwrap_or("New chat")
                .to_string();
            self.history.clear();
            if let Some(msgs) = sess.get("messages").and_then(|v| v.as_array()) {
                for (i, m) in msgs.iter().enumerate() {
                    let role = if m.get("role").and_then(|v| v.as_str()) == Some("assistant") {
                        "bot"
                    } else {
                        "you"
                    };
                    let text = m
                        .get("content")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();
                    let mem_saved = m
                        .get("memory_saved")
                        .and_then(|v| v.as_str())
                        .map(ToString::to_string);
                    let prov = m.get("provider").and_then(|v| v.as_str()).unwrap_or("");
                    let lat = m.get("latency_us").and_then(|v| v.as_i64()).unwrap_or(0);
                    let meta = if role == "bot" && !prov.is_empty() {
                        format!("provider={prov} latency={lat}us")
                    } else {
                        String::new()
                    };
                    let prompt_src = if role == "bot" && i > 0 {
                        msgs[i - 1]
                            .get("content")
                            .and_then(|v| v.as_str())
                            .map(ToString::to_string)
                    } else {
                        None
                    };
                    self.history.push(ChatItem {
                        role,
                        text,
                        memory_saved: mem_saved,
                        meta,
                        prompt_src,
                    });
                }
            }
        }
    }

    fn theme_palette(&self) -> Palette {
        let s = self.rt.settings_snapshot();
        let theme = s
            .get("theme")
            .and_then(|v| v.as_str())
            .unwrap_or("midnight-honey");
        palette_for_theme(theme)
    }

    /// Render the current TUI screen into an ANSI-formatted String.
    pub fn render_screen(&self) -> String {
        let mut out = String::with_capacity(4096);
        let p = self.theme_palette();
        let accent = p.accent;
        let good = p.good;
        let info = p.info;

        let snap = self.rt.settings_snapshot();
        let prov = snap
            .get("primary_provider")
            .and_then(|v| v.as_str())
            .unwrap_or("kolibry");
        let model = snap
            .get("default_model")
            .and_then(|v| v.as_str())
            .unwrap_or("kolibry-pack5");
        let theme = snap
            .get("theme")
            .and_then(|v| v.as_str())
            .unwrap_or("midnight-honey");
        let user_name = snap
            .get("honcho_user_name")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        let prov_label = if prov == "kolibry" {
            "Offline Mode".to_string()
        } else {
            format!("{prov}/{model}")
        };

        let _ = writeln!(
            out,
            "{accent}{BOLD}┌──────────────────────────────────────────────────────────────────────────────┐{RESET}"
        );
        let _ = writeln!(
            out,
            "{accent}{BOLD}│{RESET} {accent}{BOLD}Aristotele v{}{RESET}  {DIM}|{RESET} {good}{}{RESET}  {DIM}|{RESET} theme={}{}",
            env!("CARGO_PKG_VERSION"),
            prov_label,
            theme,
            if user_name.is_empty() {
                String::new()
            } else {
                format!("  {DIM}|{RESET} user={BOLD}{user_name}{RESET}")
            }
        );
        let _ = write!(
            out,
            "{accent}{BOLD}├──────────────────────────────────────────────────────────────────────────────┤{RESET}\n│ "
        );
        for t in TuiTab::all() {
            if t == self.tab {
                let _ = write!(out, "{accent}{BOLD}[{}]{RESET} ", t.label());
            } else {
                let _ = write!(out, "{DIM} {} {RESET} ", t.label());
            }
        }
        let _ = writeln!(
            out,
            "\n{accent}{BOLD}└──────────────────────────────────────────────────────────────────────────────┘{RESET}"
        );

        match self.tab {
            TuiTab::Chat => self.render_chat(&mut out, &p),
            TuiTab::Providers => self.render_providers(&mut out, &p),
            TuiTab::Integrations => self.render_integrations(&mut out, &p),
            TuiTab::Connectors => self.render_connectors(&mut out, &p),
            TuiTab::Memory => self.render_memory(&mut out, &p),
            TuiTab::Settings => self.render_settings(&mut out, &p),
        }

        let _ = writeln!(
            out,
            "{DIM}────────────────────────────────────────────────────────────────────────────────{RESET}"
        );
        let _ = writeln!(out, "{info}Status:{RESET} {}", self.status_line);
        let _ = writeln!(
            out,
            "{DIM}Tabs: [1]Chat [2]AI Models [3]Apps [4]Connectors [5]Memory [6]Settings | [q]uit{RESET}"
        );
        out
    }

    fn render_chat(&self, out: &mut String, p: &Palette) {
        let accent = p.accent;
        let good = p.good;
        let sess_count = self
            .rt
            .list_sessions_json()
            .as_array()
            .map(|a| a.len())
            .unwrap_or(0);
        let _ = writeln!(
            out,
            "{BOLD}Conversation:{RESET} {accent}{}{RESET}  {DIM}({} saved chat(s) • Honcho + MemPalace active){RESET}",
            self.session_title, sess_count
        );
        if self.history.is_empty() {
            let _ = writeln!(
                out,
                "  {DIM}Say 'hello', or 'remember that ...' — switch to [2] to connect Ollama or a cloud model.{RESET}\n"
            );
        } else {
            let start = self.history.len().saturating_sub(6);
            for item in &self.history[start..] {
                let prefix = if item.role == "you" {
                    format!("{accent}You>{RESET}")
                } else {
                    format!("{good}Aristotele>{RESET}")
                };
                for (i, line) in item.text.lines().take(7).enumerate() {
                    if i == 0 {
                        let _ = writeln!(out, "  {prefix} {line}");
                    } else {
                        let _ = writeln!(out, "              {line}");
                    }
                }
                if let Some(ref mem) = item.memory_saved {
                    let _ = writeln!(out, "              {good}[Remembered: {mem}]{RESET}");
                }
                if self.dev_mode && !item.meta.is_empty() {
                    let _ = writeln!(out, "              {DIM}{}{RESET}", item.meta);
                }
            }
        }
        let _ = writeln!(
            out,
            "{DIM}Commands: /new | /sessions | /switch <n> | /promote | /dev | 1..6 tab{RESET}"
        );
    }

    fn render_providers(&self, out: &mut String, p: &Palette) {
        let accent = p.accent;
        let good = p.good;
        let snap = self.rt.settings_snapshot();
        let active = snap
            .get("primary_provider")
            .and_then(|v| v.as_str())
            .unwrap_or("kolibry");
        let _ = writeln!(out, "{BOLD}AI Models (Local, Cloud Keys & Installed CLIs){RESET}");
        let providers_json = self.rt.list_providers_json();
        if let Some(items) = providers_json.get("providers").and_then(|v| v.as_array()) {
            for item in items {
                let id = item.get("id").and_then(|v| v.as_str()).unwrap_or("");
                let dialect = item.get("dialect").and_then(|v| v.as_str()).unwrap_or("");
                let model = item.get("default_model").and_then(|v| v.as_str()).unwrap_or("");
                let avail = item.get("available").and_then(|v| v.as_bool()).unwrap_or(false);
                let detail = item.get("detail").and_then(|v| v.as_str()).unwrap_or("");
                let mark = if id == active { "*" } else { " " };
                let state = if avail {
                    format!("{good}READY{RESET}")
                } else {
                    format!("{DIM}setup{RESET}")
                };
                let _ = writeln!(
                    out,
                    " {accent}{mark}{RESET} [{state}] {:<11} {:<17} model={:<26} {DIM}{}{RESET}",
                    id, dialect, model, detail
                );
            }
        }
        let _ = writeln!(
            out,
            "{DIM}Commands: detect | use <provider_id> | key <provider_id> <api_key> | model <name>{RESET}"
        );
    }

    fn render_integrations(&self, out: &mut String, p: &Palette) {
        let good = p.good;
        let accent = p.accent;
        let _ = writeln!(out, "{BOLD}Connect Other Apps & 8b-is Ecosystem{RESET}");
        let _ = writeln!(out, "  {good}Web Studio:{RESET}    `aristotele app` -> http://127.0.0.1:1337/");
        let _ = writeln!(out, "  {good}OpenAI / Cursor:{RESET} http://127.0.0.1:1337/v1");
        let _ = writeln!(out, "  {good}Claude Code:{RESET}   ANTHROPIC_BASE_URL=http://127.0.0.1:1337");
        let _ = writeln!(out, "  {good}MCP 2.0:{RESET}       `aristotele mcp` (stdio) & POST /mcp\n");
        for e in probe_ecosystem() {
            let st = if let Some(ref b) = e.detected_binary {
                format!("{good}bin: {}{RESET}", b.display())
            } else if e.in_process {
                format!("{accent}built-in{RESET}")
            } else {
                format!("{DIM}catalog{RESET}")
            };
            let _ = writeln!(out, "  - {:<24} [{st}]  {DIM}{}{RESET}", e.name, e.mcp_hint);
        }
    }

    fn render_connectors(&self, out: &mut String, p: &Palette) {
        let good = p.good;
        let warn = p.warn;
        let _ = writeln!(out, "{BOLD}App Connectors (MCP Servers, CLIs & Endpoints){RESET}");
        let arr = self.rt.list_connectors_json();
        if let Some(items) = arr.as_array() {
            for c in items {
                let id = c.get("id").and_then(|v| v.as_str()).unwrap_or("");
                let kind = c.get("kind").and_then(|v| v.as_str()).unwrap_or("");
                let enabled = c.get("enabled").and_then(|v| v.as_bool()).unwrap_or(false);
                let target = c.get("target").and_then(|v| v.as_str()).unwrap_or("");
                let detail = c.get("status_detail").and_then(|v| v.as_str()).unwrap_or("");
                let on = if enabled {
                    format!("{good}ON {RESET}")
                } else {
                    format!("{warn}off{RESET}")
                };
                let _ = writeln!(
                    out,
                    "  [{on}] {BOLD}{:<16}{RESET} {:<15} {:<26} {DIM}({detail}){RESET}",
                    id, kind, target
                );
            }
        }
        let _ = writeln!(
            out,
            "{DIM}Commands: toggle <id> | test <id> | add <id> <kind> <target> | del <id>{RESET}"
        );
    }

    fn render_memory(&self, out: &mut String, p: &Palette) {
        let accent = p.accent;
        let good = p.good;
        let info = p.info;
        let honcho = self.rt.honcho_snapshot_json();
        let palace = self.rt.palace_snapshot_json();

        let uname = honcho.get("user_name").and_then(|v| v.as_str()).unwrap_or("");
        let style = honcho
            .get("communication_style")
            .and_then(|v| v.as_str())
            .unwrap_or("warm");
        let card_cnt = honcho
            .get("peer_cards")
            .and_then(|v| v.as_array())
            .map(|a| a.len())
            .unwrap_or(0);
        let pstats = palace.get("stats");
        let wings_cnt = pstats.and_then(|s| s.get("wings")).and_then(|v| v.as_i64()).unwrap_or(0);
        let draw_cnt = pstats.and_then(|s| s.get("drawers")).and_then(|v| v.as_i64()).unwrap_or(0);
        let kg_cnt = pstats.and_then(|s| s.get("active_facts")).and_then(|v| v.as_i64()).unwrap_or(0);

        let _ = writeln!(
            out,
            "{BOLD}Honcho User Model{RESET}  user={accent}{}{RESET}  style={good}{}{RESET}  cards={card_cnt}",
            if uname.is_empty() { "(not set)" } else { uname },
            style
        );
        let _ = writeln!(
            out,
            "{BOLD}MemPalace{RESET}          wings={wings_cnt}  drawers={draw_cnt}  active_facts={kg_cnt}  engrams={}",
            self.rt.engram_count()
        );
        if let Some(drawers) = palace.get("drawers").and_then(|v| v.as_array()) {
            let skip = drawers.len().saturating_sub(4);
            for d in &drawers[skip..] {
                let w = d.get("wing").and_then(|v| v.as_str()).unwrap_or("");
                let r = d.get("room").and_then(|v| v.as_str()).unwrap_or("");
                let t = d.get("title").and_then(|v| v.as_str()).unwrap_or("");
                let _ = writeln!(out, "  • [{accent}{w}/{r}{RESET}] {t}");
            }
        }
        let _ = writeln!(out, "\n{BOLD}Markdown Doc ({}){RESET}:", self.doc_name);
        if let Ok(txt) = self.rt.read_memory_doc(&self.doc_name) {
            for line in txt.lines().take(5) {
                let _ = writeln!(out, "  {DIM}{line}{RESET}");
            }
        }
        if !self.mem_search_out.is_empty() {
            let _ = writeln!(out, "\n  {info}Search Results:{RESET}\n{}", self.mem_search_out);
        }
        let _ = writeln!(
            out,
            "{DIM}Commands: palace add <wing>/<room> <note> | palace search <q> | kg add <s>|<p>|<o> | honcho name <n> | honcho remember <fact> | doc <name>{RESET}"
        );
    }

    fn render_settings(&self, out: &mut String, p: &Palette) {
        let accent = p.accent;
        let good = p.good;
        let s = self.rt.settings_snapshot();
        let get_str = |k: &str| s.get(k).and_then(|v| v.as_str()).unwrap_or("");
        let _ = writeln!(out, "{BOLD}Appearance & Settings{RESET}");
        let _ = writeln!(
            out,
            "  Theme:              {accent}{}{RESET}  {DIM}(midnight-honey, daylight-paper, nordic-frost, matcha-sage, sunset-ember, high-contrast){RESET}",
            get_str("theme")
        );
        let _ = writeln!(out, "  AI Provider:        {good}{}{RESET} ({})", get_str("primary_provider"), get_str("default_model"));
        let rung_n = s.get("default_rung").and_then(|v| v.as_i64()).unwrap_or(1);
        let friendly_safety = match rung_n {
            0 => "Chat Only (Rung 0)",
            1 => "Read Files (Rung 1)",
            2 => "Run Tools (Rung 2)",
            _ => "Full AI + Web (Rung 3)",
        };
        let _ = writeln!(out, "  Safety Level:       {good}{friendly_safety}{RESET}");
        let _ = writeln!(out, "  State Home:         {}", get_str("home_dir"));
        if self.dev_mode
            && let Ok(sum) = self.rt.sphist_summary()
        {
            let _ = writeln!(
                out,
                "  SPHIST/1 Ledger:    events={} committed={} refused={} head={}",
                sum.events,
                sum.committed_ops,
                sum.refused_ops,
                hex_encode(&sum.audit_head)
            );
        }
        let _ = writeln!(
            out,
            "{DIM}Commands: theme <id> | rung <0..3> | provider <id> | model <name> | dev | deny <p1,p2>{RESET}"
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
            self.status_line = format!("Switched to {}", tab.label());
            return true;
        }
        if line == "/dev" || line == "dev" {
            self.dev_mode = !self.dev_mode;
            self.status_line = format!("Developer mode: {}", if self.dev_mode { "ON" } else { "OFF" });
            return true;
        }
        if matches!(line, "r" | "/refresh") {
            self.status_line = "State refreshed.".to_string();
            return true;
        }
        if matches!(line, "?" | "help" | "/help") {
            self.status_line = "Tabs 1..6 | Chat naturally | `detect` in AI Models | `theme nordic-frost` in Settings.".to_string();
            return true;
        }

        match self.tab {
            TuiTab::Chat => self.handle_chat_input(line),
            TuiTab::Providers => self.handle_providers_input(line),
            TuiTab::Integrations => {
                self.status_line = "Use 1..6 to navigate or `aristotele app` to open the Web Studio.".to_string();
            }
            TuiTab::Connectors => self.handle_connectors_input(line),
            TuiTab::Memory => self.handle_memory_input(line),
            TuiTab::Settings => self.handle_settings_input(line),
        }
        true
    }

    fn handle_chat_input(&mut self, line: &str) {
        if line == "/new" || line.starts_with("/new ") {
            let title = line.strip_prefix("/new").map(str::trim).filter(|s| !s.is_empty());
            match self.rt.create_session_json(title) {
                Ok(s) => {
                    if let Some(id) = s.get("id").and_then(|v| v.as_str()) {
                        self.load_session_by_id(id);
                        self.status_line = format!("Started new conversation '{}'", self.session_title);
                    }
                }
                Err(e) => self.status_line = format!("Session error: {e}"),
            }
            return;
        }
        if line == "/sessions" {
            let list = self.rt.list_sessions_json();
            let mut msg = String::from("Saved conversations:\n");
            if let Some(arr) = list.as_array() {
                for (i, s) in arr.iter().enumerate() {
                    let t = s.get("title").and_then(|v| v.as_str()).unwrap_or("Chat");
                    let n = s.get("message_count").and_then(|v| v.as_i64()).unwrap_or(0);
                    msg.push_str(&format!("  {}. {} ({n} msgs)\n", i + 1, t));
                }
            }
            self.history.push(ChatItem {
                role: "bot",
                text: msg,
                memory_saved: None,
                meta: String::new(),
                prompt_src: None,
            });
            self.status_line = "Use `/switch <number>` to open a conversation.".to_string();
            return;
        }
        if let Some(sel) = line.strip_prefix("/switch ").map(str::trim) {
            let list = self.rt.list_sessions_json();
            if let Some(arr) = list.as_array() {
                let picked_id = if let Ok(idx) = sel.parse::<usize>()
                    && idx >= 1
                {
                    arr.get(idx - 1)
                        .and_then(|s| s.get("id").and_then(|v| v.as_str()))
                        .map(ToString::to_string)
                } else {
                    arr.iter()
                        .find(|s| s.get("id").and_then(|v| v.as_str()) == Some(sel))
                        .and_then(|s| s.get("id").and_then(|v| v.as_str()))
                        .map(ToString::to_string)
                };
                if let Some(id) = picked_id {
                    self.load_session_by_id(&id);
                    self.status_line = format!("Opened conversation '{}'", self.session_title);
                } else {
                    self.status_line = format!("Conversation '{sel}' not found");
                }
            }
            return;
        }
        if line == "/promote" {
            if let Some(last_bot) = self.history.iter().rev().find(|m| m.role == "bot")
                && let Some(ref p) = last_bot.prompt_src
            {
                match self.rt.promote_engram(p, &last_bot.text, "tui-promoted") {
                    Ok(_) => self.status_line = "Pinned reply as O(1) Instant Answer.".to_string(),
                    Err(e) => self.status_line = format!("Promote error: {e}"),
                }
            } else {
                self.status_line = "No previous reply to pin.".to_string();
            }
            return;
        }

        match self.rt.handle_session_chat(self.session_id.as_deref(), line, None) {
            Ok(res) => {
                self.session_id = Some(res.session.id.clone());
                self.session_title = res.session.title.clone();
                self.history.push(ChatItem {
                    role: "you",
                    text: line.to_string(),
                    memory_saved: None,
                    meta: String::new(),
                    prompt_src: None,
                });
                let mem_saved = res.reply_message.memory_saved.clone();
                let meta = format!(
                    "provider={} band={} {}us witness={}",
                    res.turn.provider_used,
                    res.turn.winning_band,
                    res.turn.latency_us,
                    hex_encode(&res.turn.frame.witness_seal[..8])
                );
                self.history.push(ChatItem {
                    role: "bot",
                    text: res.turn.reply,
                    memory_saved: mem_saved.clone(),
                    meta,
                    prompt_src: Some(line.to_string()),
                });
                self.status_line = if let Some(m) = mem_saved {
                    format!("Remembered: {m}")
                } else {
                    "Replied & saved to conversation.".to_string()
                };
            }
            Err(e) => {
                self.status_line = format!("Chat error: {e}");
            }
        }
    }

    fn handle_providers_input(&mut self, line: &str) {
        if line == "detect" {
            match self.rt.auto_detect_providers(true) {
                Ok(res) => {
                    let act = res.get("activated").and_then(|v| v.as_str());
                    self.status_line = match act {
                        Some(id) => format!("Auto-connected to ready provider '{id}'"),
                        None => "No running local AI found. Start Ollama or save a cloud API key (`key openai sk-...`).".to_string(),
                    };
                }
                Err(e) => self.status_line = format!("Detect failed: {e}"),
            }
        } else if let Some(rest) = line.strip_prefix("key ").map(str::trim)
            && let Some((id, secret)) = rest.split_once(char::is_whitespace)
        {
            match self.rt.save_provider_key(id.trim(), secret.trim(), None, true) {
                Ok(_) => self.status_line = format!("Saved key (0600) and connected '{}'", id.trim()),
                Err(e) => self.status_line = format!("Key error: {e}"),
            }
        } else if let Some(id) = line.strip_prefix("use ").map(str::trim) {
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
            self.status_line = "Commands: `detect` | `use <id>` | `key <id> <api_key>` | `model <name>`".to_string();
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
                self.status_line = "Connectors: `toggle <id>` | `test <id>` | `add <id> <kind> <target>` | `del <id>`".to_string();
            }
        }
    }

    fn handle_memory_input(&mut self, line: &str) {
        if let Some(rest) = line.strip_prefix("palace add ").map(str::trim) {
            if let Some((wing_room, content)) = rest.split_once(char::is_whitespace) {
                let (wing, room) = wing_room.split_once('/').unwrap_or((wing_room, "general"));
                match self
                    .rt
                    .palace_add_drawer(wing, room, "", content.trim(), Vec::new(), 4)
                {
                    Ok(_) => self.status_line = format!("Saved to MemPalace {wing}/{room}"),
                    Err(e) => self.status_line = format!("Palace error: {e}"),
                }
            } else {
                self.status_line = "Usage: `palace add <wing>/<room> <note>`".to_string();
            }
        } else if let Some(q) = line.strip_prefix("palace search ").map(str::trim) {
            let res = self.rt.palace_search_json(q, None);
            let mut hits = Vec::new();
            if let Some(arr) = res.get("drawers").and_then(|v| v.as_array()) {
                for d in arr.iter().take(5) {
                    let w = d.get("wing").and_then(|v| v.as_str()).unwrap_or("");
                    let r = d.get("room").and_then(|v| v.as_str()).unwrap_or("");
                    let t = d.get("title").and_then(|v| v.as_str()).unwrap_or("");
                    hits.push(format!("  [{w}/{r}] {t}"));
                }
            }
            self.mem_search_out = if hits.is_empty() {
                "  (no palace matches)".to_string()
            } else {
                hits.join("\n")
            };
            self.status_line = format!("Found {} MemPalace result(s)", hits.len());
        } else if let Some(rest) = line.strip_prefix("kg add ").map(str::trim) {
            let parts: Vec<&str> = rest.split('|').map(str::trim).collect();
            if parts.len() >= 3 {
                match self.rt.palace_kg_add(parts[0], parts[1], parts[2], 90, "") {
                    Ok(_) => self.status_line = format!("Added KG fact: {} {} {}", parts[0], parts[1], parts[2]),
                    Err(e) => self.status_line = format!("KG error: {e}"),
                }
            } else {
                self.status_line = "Usage: `kg add <subject> | <relation> | <object>`".to_string();
            }
        } else if let Some(name) = line.strip_prefix("honcho name ").map(str::trim) {
            match self.rt.honcho_update_profile(Some(name), None, None, None, None) {
                Ok(_) => self.status_line = format!("Honcho updated user name -> {name}"),
                Err(e) => self.status_line = format!("Honcho error: {e}"),
            }
        } else if let Some(fact) = line.strip_prefix("honcho remember ").map(str::trim) {
            match self.rt.honcho_add_card("fact", fact, true) {
                Ok(_) => self.status_line = format!("Pinned Honcho note: {fact}"),
                Err(e) => self.status_line = format!("Honcho error: {e}"),
            }
        } else if let Some(d) = line.strip_prefix("doc ").map(str::trim) {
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
                hits.iter().take(6).map(|h| format!("  {h}")).collect::<Vec<_>>().join("\n")
            };
            self.status_line = format!("{} hit(s) for '{q}'", hits.len());
        } else {
            self.status_line = "Memory: `palace add <w>/<r> <text>` | `kg add s|p|o` | `honcho name <n>` | `add <note>`".to_string();
        }
    }

    fn handle_settings_input(&mut self, line: &str) {
        if let Some(theme) = line.strip_prefix("theme ").map(str::trim) {
            match self.rt.update_settings(SettingsUpdate {
                theme: Some(theme.to_string()),
                ..Default::default()
            }) {
                Ok(_) => self.status_line = format!("Theme switched -> '{theme}'"),
                Err(e) => self.status_line = format!("Theme error: {e}"),
            }
        } else if let Some(p) = line.strip_prefix("provider ").map(str::trim) {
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
                    Ok(_) => self.status_line = format!("Safety level -> Rung {r}"),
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
            self.status_line = "Settings: `theme <id>` | `rung <0..3>` | `provider <id>` | `model <name>`".to_string();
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
        let p = app.theme_palette();
        let screen = app.render_screen();
        stdout
            .write_all(screen.as_bytes())
            .map_err(|e| format!("TUI write error: {e}"))?;
        write!(stdout, "{}aristotele[{:?}]>{RESET} ", p.accent, app.tab)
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
        assert!(app.handle_input("hello"));
        assert!(app.handle_input("5"));
        assert_eq!(app.tab, TuiTab::Memory);
        assert!(app.handle_input("honcho name Peter"));
        assert!(app.handle_input("palace add personal/coffee Best espresso 1:2"));
        let mem_frame = app.render_screen();
        assert!(mem_frame.contains("Honcho User Model"));
        assert!(mem_frame.contains("MemPalace"));

        assert!(app.handle_input("6"));
        assert_eq!(app.tab, TuiTab::Settings);
        assert!(app.handle_input("theme nordic-frost"));
        assert!(app.handle_input("rung 2"));
        assert!(app.render_screen().contains("theme=nordic-frost"));
        assert!(!app.handle_input("q"));
    }
}
