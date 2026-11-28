//! Hermes-style persistent multi-session chat history (`<home>/sessions/chats/<id>.json`).

use crate::json::JsonValue;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ChatMessage {
    pub id: String,
    pub role: String,
    pub content: String,
    pub created_at: u64,
    pub provider: String,
    pub model: String,
    pub engram_hit: bool,
    pub latency_us: u64,
    pub band: String,
    pub witness_hex: String,
    pub memory_saved: Option<String>,
}

impl ChatMessage {
    pub fn to_json(&self) -> JsonValue {
        JsonValue::obj(vec![
            ("id", JsonValue::Str(self.id.clone())),
            ("role", JsonValue::Str(self.role.clone())),
            ("content", JsonValue::Str(self.content.clone())),
            ("created_at", JsonValue::Int(self.created_at as i64)),
            ("provider", JsonValue::Str(self.provider.clone())),
            ("model", JsonValue::Str(self.model.clone())),
            ("engram_hit", JsonValue::Bool(self.engram_hit)),
            ("latency_us", JsonValue::Int(self.latency_us as i64)),
            ("band", JsonValue::Str(self.band.clone())),
            ("witness_hex", JsonValue::Str(self.witness_hex.clone())),
            (
                "memory_saved",
                match &self.memory_saved {
                    Some(m) => JsonValue::Str(m.clone()),
                    None => JsonValue::Null,
                },
            ),
        ])
    }

    pub fn from_json(v: &JsonValue) -> Option<Self> {
        let id = v.get("id")?.as_str()?.trim().to_string();
        if id.is_empty() {
            return None;
        }
        Some(Self {
            id,
            role: v
                .get("role")
                .and_then(|x| x.as_str())
                .unwrap_or("user")
                .to_string(),
            content: v
                .get("content")
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .to_string(),
            created_at: v.get("created_at").and_then(|x| x.as_u64()).unwrap_or(0),
            provider: v
                .get("provider")
                .and_then(|x| x.as_str())
                .unwrap_or("user")
                .to_string(),
            model: v
                .get("model")
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .to_string(),
            engram_hit: v
                .get("engram_hit")
                .and_then(|x| x.as_bool())
                .unwrap_or(false),
            latency_us: v.get("latency_us").and_then(|x| x.as_u64()).unwrap_or(0),
            band: v
                .get("band")
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .to_string(),
            witness_hex: v
                .get("witness_hex")
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .to_string(),
            memory_saved: v
                .get("memory_saved")
                .and_then(|x| x.as_str())
                .filter(|s| !s.is_empty())
                .map(ToString::to_string),
        })
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ChatSession {
    pub id: String,
    pub title: String,
    pub created_at: u64,
    pub updated_at: u64,
    pub pinned: bool,
    pub messages: Vec<ChatMessage>,
}

impl ChatSession {
    pub fn to_json(&self) -> JsonValue {
        JsonValue::obj(vec![
            ("id", JsonValue::Str(self.id.clone())),
            ("title", JsonValue::Str(self.title.clone())),
            ("created_at", JsonValue::Int(self.created_at as i64)),
            ("updated_at", JsonValue::Int(self.updated_at as i64)),
            ("pinned", JsonValue::Bool(self.pinned)),
            (
                "messages",
                JsonValue::Arr(self.messages.iter().map(ChatMessage::to_json).collect()),
            ),
        ])
    }

    pub fn summary_json(&self) -> JsonValue {
        let preview = self
            .messages
            .last()
            .map(|m| m.content.chars().take(72).collect::<String>())
            .unwrap_or_default();
        JsonValue::obj(vec![
            ("id", JsonValue::Str(self.id.clone())),
            ("title", JsonValue::Str(self.title.clone())),
            ("created_at", JsonValue::Int(self.created_at as i64)),
            ("updated_at", JsonValue::Int(self.updated_at as i64)),
            ("pinned", JsonValue::Bool(self.pinned)),
            ("message_count", JsonValue::Int(self.messages.len() as i64)),
            ("preview", JsonValue::Str(preview)),
        ])
    }

    pub fn from_json(v: &JsonValue) -> Option<Self> {
        let id = v.get("id")?.as_str()?.trim().to_string();
        if !is_safe_session_id(&id) {
            return None;
        }
        Some(Self {
            id,
            title: v
                .get("title")
                .and_then(|x| x.as_str())
                .filter(|s| !s.trim().is_empty())
                .unwrap_or("New chat")
                .to_string(),
            created_at: v.get("created_at").and_then(|x| x.as_u64()).unwrap_or(0),
            updated_at: v.get("updated_at").and_then(|x| x.as_u64()).unwrap_or(0),
            pinned: v.get("pinned").and_then(|x| x.as_bool()).unwrap_or(false),
            messages: v
                .get("messages")
                .and_then(|x| x.as_array())
                .map(|arr| arr.iter().filter_map(ChatMessage::from_json).collect())
                .unwrap_or_default(),
        })
    }
}

/// Persistent multi-session conversation manager.
#[derive(Clone, Debug)]
pub struct SessionStore {
    chats_dir: Option<PathBuf>,
    sessions: Vec<ChatSession>,
    next_seq: u64,
}

impl SessionStore {
    pub fn open(home_dir: Option<&Path>) -> Result<Self, String> {
        let mut sessions = Vec::new();
        let chats_dir = if let Some(hd) = home_dir {
            let dir = hd.join("sessions").join("chats");
            fs::create_dir_all(&dir)
                .map_err(|e| format!("failed creating chats dir {}: {e}", dir.display()))?;
            if let Ok(entries) = fs::read_dir(&dir) {
                for ent in entries.flatten() {
                    let path = ent.path();
                    if path.extension().and_then(|s| s.to_str()) == Some("json")
                        && let Ok(txt) = fs::read_to_string(&path)
                        && let Ok(val) = JsonValue::parse(&txt)
                        && let Some(sess) = ChatSession::from_json(&val)
                    {
                        sessions.push(sess);
                    }
                }
            }
            Some(dir)
        } else {
            None
        };
        let mut store = Self {
            chats_dir,
            sessions,
            next_seq: 1,
        };
        store.sort_sessions();
        Ok(store)
    }

    pub fn list_summaries_json(&self) -> JsonValue {
        JsonValue::Arr(self.sessions.iter().map(ChatSession::summary_json).collect())
    }

    pub fn len(&self) -> usize {
        self.sessions.len()
    }

    pub fn is_empty(&self) -> bool {
        self.sessions.is_empty()
    }

    pub fn first_id(&self) -> Option<String> {
        self.sessions.first().map(|s| s.id.clone())
    }

    pub fn get(&self, id: &str) -> Option<ChatSession> {
        self.sessions.iter().find(|s| s.id == id).cloned()
    }

    pub fn create(&mut self, title_opt: Option<&str>) -> Result<ChatSession, String> {
        self.next_seq += 1;
        let now = now_secs();
        let id = format!("chat-{now}-{}", self.next_seq);
        let title = title_opt
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or("New chat")
            .to_string();
        let sess = ChatSession {
            id,
            title,
            created_at: now,
            updated_at: now,
            pinned: false,
            messages: Vec::new(),
        };
        self.persist_session(&sess)?;
        self.sessions.push(sess.clone());
        self.sort_sessions();
        Ok(sess)
    }

    pub fn get_or_create(&mut self, id_opt: Option<&str>) -> Result<ChatSession, String> {
        if let Some(id) = id_opt.map(str::trim).filter(|s| !s.is_empty())
            && let Some(existing) = self.get(id)
        {
            return Ok(existing);
        }
        if id_opt.is_none()
            && let Some(latest) = self.sessions.first()
        {
            return Ok(latest.clone());
        }
        self.create(None)
    }

    pub fn append_turn(
        &mut self,
        session_id: &str,
        user_text: &str,
        assistant_msg: ChatMessage,
    ) -> Result<ChatSession, String> {
        self.next_seq += 1;
        let now = now_secs();
        let uid = format!("m-{now}-{}", self.next_seq);
        let pos = self
            .sessions
            .iter()
            .position(|s| s.id == session_id)
            .ok_or_else(|| format!("session '{session_id}' not found"))?;
        {
            let sess = &mut self.sessions[pos];
            if sess.messages.is_empty() && sess.title == "New chat" {
                sess.title = make_auto_title(user_text);
            }
            sess.messages.push(ChatMessage {
                id: uid,
                role: "user".to_string(),
                content: user_text.to_string(),
                created_at: now,
                provider: "user".to_string(),
                model: String::new(),
                engram_hit: false,
                latency_us: 0,
                band: String::new(),
                witness_hex: String::new(),
                memory_saved: None,
            });
            sess.messages.push(assistant_msg);
            sess.updated_at = now.max(sess.updated_at);
        }
        let cloned = self.sessions[pos].clone();
        self.persist_session(&cloned)?;
        self.sort_sessions();
        Ok(cloned)
    }

    pub fn rename(&mut self, id: &str, title: &str) -> Result<ChatSession, String> {
        let trimmed = title.trim();
        if trimmed.is_empty() {
            return Err("chat title cannot be empty".to_string());
        }
        let pos = self
            .sessions
            .iter()
            .position(|s| s.id == id)
            .ok_or_else(|| format!("session '{id}' not found"))?;
        self.sessions[pos].title = trimmed.chars().take(80).collect();
        self.sessions[pos].updated_at = now_secs();
        let cloned = self.sessions[pos].clone();
        self.persist_session(&cloned)?;
        self.sort_sessions();
        Ok(cloned)
    }

    pub fn pin(&mut self, id: &str, pinned: bool) -> Result<ChatSession, String> {
        let pos = self
            .sessions
            .iter()
            .position(|s| s.id == id)
            .ok_or_else(|| format!("session '{id}' not found"))?;
        self.sessions[pos].pinned = pinned;
        let cloned = self.sessions[pos].clone();
        self.persist_session(&cloned)?;
        self.sort_sessions();
        Ok(cloned)
    }

    pub fn delete(&mut self, id: &str) -> Result<bool, String> {
        let before = self.sessions.len();
        self.sessions.retain(|s| s.id != id);
        if self.sessions.len() == before {
            return Ok(false);
        }
        if let Some(ref dir) = self.chats_dir
            && is_safe_session_id(id)
        {
            let p = dir.join(format!("{id}.json"));
            let _ = fs::remove_file(p);
        }
        Ok(true)
    }

    pub fn recent_history(&self, id: &str, max_msgs: usize) -> Vec<(String, String)> {
        let Some(sess) = self.sessions.iter().find(|s| s.id == id) else {
            return Vec::new();
        };
        let len = sess.messages.len();
        let start = len.saturating_sub(max_msgs);
        sess.messages[start..]
            .iter()
            .map(|m| (m.role.clone(), m.content.clone()))
            .collect()
    }

    fn sort_sessions(&mut self) {
        self.sessions.sort_by(|a, b| {
            b.pinned
                .cmp(&a.pinned)
                .then_with(|| b.updated_at.cmp(&a.updated_at))
                .then_with(|| b.created_at.cmp(&a.created_at))
                .then_with(|| b.id.cmp(&a.id))
        });
    }

    fn persist_session(&self, sess: &ChatSession) -> Result<(), String> {
        let Some(ref dir) = self.chats_dir else {
            return Ok(());
        };
        if !is_safe_session_id(&sess.id) {
            return Err("invalid session id".to_string());
        }
        let path = dir.join(format!("{}.json", sess.id));
        fs::write(&path, sess.to_json().to_json_string())
            .map_err(|e| format!("failed writing session {}: {e}", path.display()))
    }
}

fn is_safe_session_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

fn make_auto_title(text: &str) -> String {
    let single = text
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    if single.is_empty() {
        return "New chat".to_string();
    }
    let mut title: String = single.chars().take(46).collect();
    if single.chars().count() > 46 {
        title.push_str("...");
    }
    title
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sessions_create_append_autotitle_pin_rename_and_reload() {
        let tmp = std::env::temp_dir().join(format!("aristotele_sess_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();

        let mut store = SessionStore::open(Some(&tmp)).unwrap();
        let s1 = store.create(None).unwrap();
        assert_eq!(s1.title, "New chat");

        let reply = ChatMessage {
            id: "a1".to_string(),
            role: "assistant".to_string(),
            content: "Hello!\nWith \"quotes\" and unicode ✨".to_string(),
            created_at: 10,
            provider: "kolibry-local".to_string(),
            model: "kolibry-pack5".to_string(),
            engram_hit: false,
            latency_us: 420,
            band: "workspace-tools".to_string(),
            witness_hex: "abcd".to_string(),
            memory_saved: Some("Name: Peter".to_string()),
        };
        let updated = store
            .append_turn(&s1.id, "Help me plan my weekend sourdough bake", reply)
            .unwrap();
        assert_eq!(updated.title, "Help me plan my weekend sourdough bake");
        assert_eq!(updated.messages.len(), 2);

        let s2 = store.create(Some("Quick note")).unwrap();
        store.pin(&s1.id, true).unwrap();
        store.rename(&s2.id, "Garden ideas").unwrap();

        let reloaded = SessionStore::open(Some(&tmp)).unwrap();
        assert_eq!(reloaded.len(), 2);
        // Pinned s1 comes first even if s2 was updated later.
        assert_eq!(reloaded.first_id().as_deref(), Some(s1.id.as_str()));
        let got1 = reloaded.get(&s1.id).unwrap();
        assert!(got1.messages[1].content.contains("✨"));
        assert_eq!(
            got1.messages[1].memory_saved.as_deref(),
            Some("Name: Peter")
        );

        let mut del_store = reloaded;
        assert!(del_store.delete(&s2.id).unwrap());
        assert_eq!(del_store.len(), 1);

        let _ = fs::remove_dir_all(&tmp);
    }
}
