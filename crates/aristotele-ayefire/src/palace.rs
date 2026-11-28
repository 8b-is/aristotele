//! Native built-in **MemPalace** (Wings, Rooms, Drawers, Temporal Knowledge Graph, Tunnels, Diary)
//! and **Honcho** (Dialectic User Modeling & Peer Cards) — zero external dependencies, zero `unsafe`.

use crate::json::JsonValue;
use crate::memory::MemoryStore;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

const DEFAULT_WINGS: &[&str] = &["personal", "projects", "ideas", "people", "knowledge"];

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PalaceDrawer {
    pub id: String,
    pub wing: String,
    pub room: String,
    pub title: String,
    pub content: String,
    pub tags: Vec<String>,
    pub importance: u8,
    pub created_at: u64,
    pub source: String,
}

impl PalaceDrawer {
    pub fn to_json(&self) -> JsonValue {
        JsonValue::obj(vec![
            ("id", JsonValue::Str(self.id.clone())),
            ("wing", JsonValue::Str(self.wing.clone())),
            ("room", JsonValue::Str(self.room.clone())),
            ("title", JsonValue::Str(self.title.clone())),
            ("content", JsonValue::Str(self.content.clone())),
            (
                "tags",
                JsonValue::Arr(self.tags.iter().map(|t| JsonValue::Str(t.clone())).collect()),
            ),
            ("importance", JsonValue::Int(self.importance as i64)),
            ("created_at", JsonValue::Int(self.created_at as i64)),
            ("source", JsonValue::Str(self.source.clone())),
        ])
    }

    pub fn from_json(v: &JsonValue) -> Option<Self> {
        let id = v.get("id")?.as_str()?.trim().to_string();
        if id.is_empty() {
            return None;
        }
        Some(Self {
            id,
            wing: v
                .get("wing")
                .and_then(|x| x.as_str())
                .unwrap_or("personal")
                .to_string(),
            room: v
                .get("room")
                .and_then(|x| x.as_str())
                .unwrap_or("general")
                .to_string(),
            title: v
                .get("title")
                .and_then(|x| x.as_str())
                .unwrap_or("Memory")
                .to_string(),
            content: v
                .get("content")
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .to_string(),
            tags: v
                .get("tags")
                .and_then(|x| x.as_array())
                .map(|arr| {
                    arr.iter()
                        .filter_map(|t| t.as_str().map(ToString::to_string))
                        .collect()
                })
                .unwrap_or_default(),
            importance: v
                .get("importance")
                .and_then(|x| x.as_u64())
                .unwrap_or(3)
                .clamp(1, 5) as u8,
            created_at: v.get("created_at").and_then(|x| x.as_u64()).unwrap_or(0),
            source: v
                .get("source")
                .and_then(|x| x.as_str())
                .unwrap_or("user")
                .to_string(),
        })
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct KgTriple {
    pub id: String,
    pub subject: String,
    pub predicate: String,
    pub object: String,
    pub valid_from: u64,
    pub valid_until: Option<u64>,
    pub confidence: u8,
    pub note: String,
}

impl KgTriple {
    pub fn to_json(&self) -> JsonValue {
        JsonValue::obj(vec![
            ("id", JsonValue::Str(self.id.clone())),
            ("subject", JsonValue::Str(self.subject.clone())),
            ("predicate", JsonValue::Str(self.predicate.clone())),
            ("object", JsonValue::Str(self.object.clone())),
            ("valid_from", JsonValue::Int(self.valid_from as i64)),
            (
                "valid_until",
                match self.valid_until {
                    Some(ts) => JsonValue::Int(ts as i64),
                    None => JsonValue::Null,
                },
            ),
            ("confidence", JsonValue::Int(self.confidence as i64)),
            ("note", JsonValue::Str(self.note.clone())),
            ("active", JsonValue::Bool(self.valid_until.is_none())),
        ])
    }

    pub fn from_json(v: &JsonValue) -> Option<Self> {
        let id = v.get("id")?.as_str()?.trim().to_string();
        if id.is_empty() {
            return None;
        }
        Some(Self {
            id,
            subject: v.get("subject")?.as_str()?.to_string(),
            predicate: v.get("predicate")?.as_str()?.to_string(),
            object: v.get("object")?.as_str()?.to_string(),
            valid_from: v.get("valid_from").and_then(|x| x.as_u64()).unwrap_or(0),
            valid_until: v.get("valid_until").and_then(|x| x.as_u64()),
            confidence: v
                .get("confidence")
                .and_then(|x| x.as_u64())
                .unwrap_or(80)
                .clamp(1, 100) as u8,
            note: v
                .get("note")
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .to_string(),
        })
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PalaceTunnel {
    pub id: String,
    pub from_wing: String,
    pub from_room: String,
    pub to_wing: String,
    pub to_room: String,
    pub label: String,
}

impl PalaceTunnel {
    pub fn to_json(&self) -> JsonValue {
        JsonValue::obj(vec![
            ("id", JsonValue::Str(self.id.clone())),
            ("from_wing", JsonValue::Str(self.from_wing.clone())),
            ("from_room", JsonValue::Str(self.from_room.clone())),
            ("to_wing", JsonValue::Str(self.to_wing.clone())),
            ("to_room", JsonValue::Str(self.to_room.clone())),
            ("label", JsonValue::Str(self.label.clone())),
        ])
    }

    pub fn from_json(v: &JsonValue) -> Option<Self> {
        let id = v.get("id")?.as_str()?.trim().to_string();
        if id.is_empty() {
            return None;
        }
        Some(Self {
            id,
            from_wing: v
                .get("from_wing")
                .and_then(|x| x.as_str())
                .unwrap_or("personal")
                .to_string(),
            from_room: v
                .get("from_room")
                .and_then(|x| x.as_str())
                .unwrap_or("general")
                .to_string(),
            to_wing: v
                .get("to_wing")
                .and_then(|x| x.as_str())
                .unwrap_or("projects")
                .to_string(),
            to_room: v
                .get("to_room")
                .and_then(|x| x.as_str())
                .unwrap_or("general")
                .to_string(),
            label: v
                .get("label")
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .to_string(),
        })
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DiaryEntry {
    pub ts: u64,
    pub topic: String,
    pub entry: String,
}

impl DiaryEntry {
    pub fn to_json(&self) -> JsonValue {
        JsonValue::obj(vec![
            ("ts", JsonValue::Int(self.ts as i64)),
            ("topic", JsonValue::Str(self.topic.clone())),
            ("entry", JsonValue::Str(self.entry.clone())),
        ])
    }

    pub fn from_json(v: &JsonValue) -> Option<Self> {
        Some(Self {
            ts: v.get("ts").and_then(|x| x.as_u64()).unwrap_or(0),
            topic: v
                .get("topic")
                .and_then(|x| x.as_str())
                .unwrap_or("general")
                .to_string(),
            entry: v.get("entry")?.as_str()?.to_string(),
        })
    }
}

/// Spatial Memory Palace store (`<home>/palace.json`).
#[derive(Clone, Debug)]
pub struct MemPalace {
    path: Option<PathBuf>,
    pub wings: Vec<String>,
    pub drawers: Vec<PalaceDrawer>,
    pub kg_triples: Vec<KgTriple>,
    pub tunnels: Vec<PalaceTunnel>,
    pub diary: Vec<DiaryEntry>,
    next_seq: u64,
}

impl Default for MemPalace {
    fn default() -> Self {
        Self::in_memory()
    }
}

impl MemPalace {
    pub fn in_memory() -> Self {
        let now = now_secs();
        Self {
            path: None,
            wings: DEFAULT_WINGS.iter().map(|s| s.to_string()).collect(),
            drawers: vec![PalaceDrawer {
                id: "drw-welcome".to_string(),
                wing: "personal".to_string(),
                room: "welcome".to_string(),
                title: "How your Memory Palace works".to_string(),
                content: "Aristotele organizes your memories cleanly into Wings (life areas like Personal, Projects, Ideas, People, Knowledge) and Rooms. Add important notes manually, or let Honcho remember helpful preferences automatically as you chat.".to_string(),
                tags: vec!["guide".to_string(), "welcome".to_string()],
                importance: 3,
                created_at: now,
                source: "starter".to_string(),
            }],
            kg_triples: Vec::new(),
            tunnels: Vec::new(),
            diary: Vec::new(),
            next_seq: 1,
        }
    }

    pub fn open_or_bootstrap(home_dir: &Path) -> Result<Self, String> {
        let path = home_dir.join("palace.json");
        if path.exists() {
            let txt = fs::read_to_string(&path)
                .map_err(|e| format!("failed reading {}: {e}", path.display()))?;
            if let Ok(val) = JsonValue::parse(&txt) {
                let mut palace = Self::from_json(&val);
                palace.path = Some(path);
                return Ok(palace);
            }
        }
        let mut palace = Self::in_memory();
        palace.path = Some(path);
        palace.save()?;
        Ok(palace)
    }

    fn from_json(v: &JsonValue) -> Self {
        let mut wings: Vec<String> = v
            .get("wings")
            .and_then(|x| x.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|w| w.as_str().map(normalize_slug))
                    .filter(|s| !s.is_empty())
                    .collect()
            })
            .unwrap_or_default();
        if wings.is_empty() {
            wings = DEFAULT_WINGS.iter().map(|s| s.to_string()).collect();
        }
        let drawers = v
            .get("drawers")
            .and_then(|x| x.as_array())
            .map(|arr| arr.iter().filter_map(PalaceDrawer::from_json).collect())
            .unwrap_or_default();
        let kg_triples = v
            .get("kg_triples")
            .and_then(|x| x.as_array())
            .map(|arr| arr.iter().filter_map(KgTriple::from_json).collect())
            .unwrap_or_default();
        let tunnels = v
            .get("tunnels")
            .and_then(|x| x.as_array())
            .map(|arr| arr.iter().filter_map(PalaceTunnel::from_json).collect())
            .unwrap_or_default();
        let diary = v
            .get("diary")
            .and_then(|x| x.as_array())
            .map(|arr| arr.iter().filter_map(DiaryEntry::from_json).collect())
            .unwrap_or_default();
        let next_seq = v.get("next_seq").and_then(|x| x.as_u64()).unwrap_or(10);
        Self {
            path: None,
            wings,
            drawers,
            kg_triples,
            tunnels,
            diary,
            next_seq,
        }
    }

    pub fn save(&self) -> Result<(), String> {
        let Some(ref p) = self.path else {
            return Ok(());
        };
        if let Some(parent) = p.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("failed creating {}: {e}", parent.display()))?;
        }
        fs::write(p, self.to_json().to_json_string())
            .map_err(|e| format!("failed saving {}: {e}", p.display()))
    }

    pub fn add_wing(&mut self, wing: &str) -> Result<(), String> {
        let norm = normalize_slug(wing);
        if norm.is_empty() {
            return Err("wing name cannot be empty".to_string());
        }
        if !self.wings.iter().any(|w| w == &norm) {
            self.wings.push(norm);
        }
        self.save()
    }

    #[allow(clippy::too_many_arguments)]
    pub fn add_drawer(
        &mut self,
        wing: &str,
        room: &str,
        title: &str,
        content: &str,
        tags: Vec<String>,
        importance: u8,
        source: &str,
    ) -> Result<PalaceDrawer, String> {
        let trimmed_content = content.trim();
        if trimmed_content.is_empty() {
            return Err("memory content cannot be empty".to_string());
        }
        let wing_slug = normalize_slug(if wing.trim().is_empty() {
            "personal"
        } else {
            wing
        });
        let room_slug = normalize_slug(if room.trim().is_empty() {
            "general"
        } else {
            room
        });
        if !self.wings.iter().any(|w| w == &wing_slug) {
            self.wings.push(wing_slug.clone());
        }
        let title_str = if title.trim().is_empty() {
            trimmed_content.chars().take(48).collect::<String>()
        } else {
            title.trim().to_string()
        };
        let clean_tags: Vec<String> = tags
            .into_iter()
            .map(|t| t.trim().to_string())
            .filter(|t| !t.is_empty())
            .collect();
        self.next_seq += 1;
        let now = now_secs();
        let drawer = PalaceDrawer {
            id: format!("drw-{now}-{}", self.next_seq),
            wing: wing_slug,
            room: room_slug,
            title: title_str,
            content: trimmed_content.to_string(),
            tags: clean_tags,
            importance: importance.clamp(1, 5),
            created_at: now,
            source: if source.trim().is_empty() {
                "user".to_string()
            } else {
                source.trim().to_string()
            },
        };
        self.drawers.push(drawer.clone());
        self.save()?;
        Ok(drawer)
    }

    pub fn delete_drawer(&mut self, id: &str) -> Result<bool, String> {
        let before = self.drawers.len();
        self.drawers.retain(|d| d.id != id);
        if self.drawers.len() == before {
            return Ok(false);
        }
        self.save()?;
        Ok(true)
    }

    pub fn search_drawers(
        &self,
        query: &str,
        wing_opt: Option<&str>,
        limit: usize,
    ) -> Vec<PalaceDrawer> {
        let q = query.trim().to_ascii_lowercase();
        let wing_filter = wing_opt
            .map(normalize_slug)
            .filter(|w| !w.is_empty() && w != "all");
        let words: Vec<&str> = q.split_whitespace().filter(|w| w.len() >= 2).collect();

        let mut scored: Vec<(i64, usize, &PalaceDrawer)> = Vec::new();
        for (idx, d) in self.drawers.iter().enumerate() {
            if let Some(ref wf) = wing_filter
                && &d.wing != wf
            {
                continue;
            }
            if q.is_empty() {
                let score = (d.importance as i64) * 1000 + (d.created_at as i64 / 100);
                scored.push((score, idx, d));
                continue;
            }
            let hay_title = d.title.to_ascii_lowercase();
            let hay_body = d.content.to_ascii_lowercase();
            let hay_room = d.room.to_ascii_lowercase();
            let hay_tags = d.tags.join(" ").to_ascii_lowercase();

            let mut score: i64 = 0;
            if hay_title.contains(&q) {
                score += 120;
            }
            if hay_body.contains(&q) {
                score += 80;
            }
            if hay_room.contains(&q) || hay_tags.contains(&q) {
                score += 60;
            }
            for w in &words {
                if hay_title.contains(w) {
                    score += 35;
                }
                if hay_body.contains(w) {
                    score += 20;
                }
                if hay_tags.contains(w) || hay_room.contains(w) {
                    score += 15;
                }
            }
            if score > 0 {
                score += (d.importance as i64) * 5;
                scored.push((score, idx, d));
            }
        }

        scored.sort_by(|a, b| {
            b.0.cmp(&a.0)
                .then_with(|| b.2.created_at.cmp(&a.2.created_at))
                .then_with(|| b.1.cmp(&a.1))
        });
        scored
            .into_iter()
            .take(limit.max(1))
            .map(|(_, _, d)| d.clone())
            .collect()
    }

    pub fn kg_add(
        &mut self,
        subject: &str,
        predicate: &str,
        object: &str,
        confidence: u8,
        note: &str,
    ) -> Result<KgTriple, String> {
        let s = subject.trim();
        let p = predicate.trim();
        let o = object.trim();
        if s.is_empty() || p.is_empty() || o.is_empty() {
            return Err("subject, predicate, and object are all required".to_string());
        }
        self.next_seq += 1;
        let now = now_secs();
        let triple = KgTriple {
            id: format!("kg-{now}-{}", self.next_seq),
            subject: s.to_string(),
            predicate: p.to_string(),
            object: o.to_string(),
            valid_from: now,
            valid_until: None,
            confidence: confidence.clamp(1, 100),
            note: note.trim().to_string(),
        };
        self.kg_triples.push(triple.clone());
        self.save()?;
        Ok(triple)
    }

    pub fn kg_invalidate(&mut self, id: &str) -> Result<bool, String> {
        let Some(triple) = self.kg_triples.iter_mut().find(|t| t.id == id) else {
            return Ok(false);
        };
        if triple.valid_until.is_none() {
            triple.valid_until = Some(now_secs().max(triple.valid_from + 1));
            self.save()?;
        }
        Ok(true)
    }

    pub fn kg_query(&self, entity_or_q: &str, include_historical: bool) -> Vec<KgTriple> {
        let q = entity_or_q.trim().to_ascii_lowercase();
        let mut out: Vec<KgTriple> = self
            .kg_triples
            .iter()
            .filter(|t| include_historical || t.valid_until.is_none())
            .filter(|t| {
                if q.is_empty() {
                    return true;
                }
                t.subject.to_ascii_lowercase().contains(&q)
                    || t.predicate.to_ascii_lowercase().contains(&q)
                    || t.object.to_ascii_lowercase().contains(&q)
                    || t.note.to_ascii_lowercase().contains(&q)
            })
            .cloned()
            .collect();
        out.sort_by_key(|a| std::cmp::Reverse(a.valid_from));
        out
    }

    pub fn add_tunnel(
        &mut self,
        from_wing: &str,
        from_room: &str,
        to_wing: &str,
        to_room: &str,
        label: &str,
    ) -> Result<PalaceTunnel, String> {
        self.next_seq += 1;
        let fw = normalize_slug(from_wing);
        let fr = normalize_slug(from_room);
        let tw = normalize_slug(to_wing);
        let tr = normalize_slug(to_room);
        if fw.is_empty() || tw.is_empty() {
            return Err("source and destination wings are required".to_string());
        }
        let tunnel = PalaceTunnel {
            id: format!("tun-{}-{}", now_secs(), self.next_seq),
            from_wing: fw,
            from_room: if fr.is_empty() {
                "general".to_string()
            } else {
                fr
            },
            to_wing: tw,
            to_room: if tr.is_empty() {
                "general".to_string()
            } else {
                tr
            },
            label: label.trim().to_string(),
        };
        self.tunnels.push(tunnel.clone());
        self.save()?;
        Ok(tunnel)
    }

    pub fn delete_tunnel(&mut self, id: &str) -> Result<bool, String> {
        let before = self.tunnels.len();
        self.tunnels.retain(|t| t.id != id);
        if self.tunnels.len() == before {
            return Ok(false);
        }
        self.save()?;
        Ok(true)
    }

    pub fn add_diary(&mut self, topic: &str, entry: &str) -> Result<DiaryEntry, String> {
        let txt = entry.trim();
        if txt.is_empty() {
            return Err("diary entry cannot be empty".to_string());
        }
        let item = DiaryEntry {
            ts: now_secs(),
            topic: if topic.trim().is_empty() {
                "general".to_string()
            } else {
                topic.trim().to_string()
            },
            entry: txt.to_string(),
        };
        self.diary.push(item.clone());
        if self.diary.len() > 250 {
            let drain = self.diary.len() - 250;
            self.diary.drain(0..drain);
        }
        self.save()?;
        Ok(item)
    }

    pub fn stats_json(&self) -> JsonValue {
        let active_facts = self
            .kg_triples
            .iter()
            .filter(|t| t.valid_until.is_none())
            .count();
        JsonValue::obj(vec![
            ("wings", JsonValue::Int(self.wings.len() as i64)),
            ("drawers", JsonValue::Int(self.drawers.len() as i64)),
            ("active_facts", JsonValue::Int(active_facts as i64)),
            ("total_facts", JsonValue::Int(self.kg_triples.len() as i64)),
            ("tunnels", JsonValue::Int(self.tunnels.len() as i64)),
            ("diary", JsonValue::Int(self.diary.len() as i64)),
        ])
    }

    pub fn to_json(&self) -> JsonValue {
        JsonValue::obj(vec![
            (
                "wings",
                JsonValue::Arr(self.wings.iter().map(|w| JsonValue::Str(w.clone())).collect()),
            ),
            (
                "drawers",
                JsonValue::Arr(self.drawers.iter().map(PalaceDrawer::to_json).collect()),
            ),
            (
                "kg_triples",
                JsonValue::Arr(self.kg_triples.iter().map(KgTriple::to_json).collect()),
            ),
            (
                "tunnels",
                JsonValue::Arr(self.tunnels.iter().map(PalaceTunnel::to_json).collect()),
            ),
            (
                "diary",
                JsonValue::Arr(self.diary.iter().map(DiaryEntry::to_json).collect()),
            ),
            ("next_seq", JsonValue::Int(self.next_seq as i64)),
            ("stats", self.stats_json()),
        ])
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PeerCard {
    pub id: String,
    pub category: String,
    pub summary: String,
    pub confidence: u8,
    pub source_session: String,
    pub updated_at: u64,
    pub pinned: bool,
}

impl PeerCard {
    pub fn to_json(&self) -> JsonValue {
        JsonValue::obj(vec![
            ("id", JsonValue::Str(self.id.clone())),
            ("category", JsonValue::Str(self.category.clone())),
            ("summary", JsonValue::Str(self.summary.clone())),
            ("confidence", JsonValue::Int(self.confidence as i64)),
            (
                "source_session",
                JsonValue::Str(self.source_session.clone()),
            ),
            ("updated_at", JsonValue::Int(self.updated_at as i64)),
            ("pinned", JsonValue::Bool(self.pinned)),
        ])
    }

    pub fn from_json(v: &JsonValue) -> Option<Self> {
        let id = v.get("id")?.as_str()?.trim().to_string();
        if id.is_empty() {
            return None;
        }
        Some(Self {
            id,
            category: normalize_card_category(
                v.get("category")
                    .and_then(|x| x.as_str())
                    .unwrap_or("context"),
            ),
            summary: v.get("summary")?.as_str()?.to_string(),
            confidence: v
                .get("confidence")
                .and_then(|x| x.as_u64())
                .unwrap_or(85)
                .clamp(1, 100) as u8,
            source_session: v
                .get("source_session")
                .and_then(|x| x.as_str())
                .unwrap_or("manual")
                .to_string(),
            updated_at: v.get("updated_at").and_then(|x| x.as_u64()).unwrap_or(0),
            pinned: v.get("pinned").and_then(|x| x.as_bool()).unwrap_or(false),
        })
    }
}

/// Honcho dialectic user model & peer observation cards (`<home>/honcho.json`).
#[derive(Clone, Debug)]
pub struct HonchoStore {
    path: Option<PathBuf>,
    pub user_name: String,
    pub assistant_name: String,
    pub communication_style: String,
    pub auto_learn: bool,
    pub dialectic_summary: String,
    pub peer_cards: Vec<PeerCard>,
    next_seq: u64,
}

impl Default for HonchoStore {
    fn default() -> Self {
        Self::in_memory()
    }
}

impl HonchoStore {
    pub fn in_memory() -> Self {
        Self {
            path: None,
            user_name: String::new(),
            assistant_name: "Aristotele".to_string(),
            communication_style: "warm, clear & helpful".to_string(),
            auto_learn: true,
            dialectic_summary: "Just getting started! Tell Aristotele your name, preferred style, or what you're working on — or add cards below anytime.".to_string(),
            peer_cards: Vec::new(),
            next_seq: 1,
        }
    }

    pub fn open_or_bootstrap(home_dir: &Path) -> Result<Self, String> {
        let path = home_dir.join("honcho.json");
        if path.exists() {
            let txt = fs::read_to_string(&path)
                .map_err(|e| format!("failed reading {}: {e}", path.display()))?;
            if let Ok(val) = JsonValue::parse(&txt) {
                let mut h = Self::from_json(&val);
                h.path = Some(path);
                return Ok(h);
            }
        }
        let mut h = Self::in_memory();
        h.path = Some(path);
        h.save()?;
        Ok(h)
    }

    fn from_json(v: &JsonValue) -> Self {
        let mut h = Self::in_memory();
        if let Some(s) = v.get("user_name").and_then(|x| x.as_str()) {
            h.user_name = s.to_string();
        }
        if let Some(s) = v.get("assistant_name").and_then(|x| x.as_str())
            && !s.trim().is_empty()
        {
            h.assistant_name = s.to_string();
        }
        if let Some(s) = v.get("communication_style").and_then(|x| x.as_str())
            && !s.trim().is_empty()
        {
            h.communication_style = s.to_string();
        }
        if let Some(b) = v.get("auto_learn").and_then(|x| x.as_bool()) {
            h.auto_learn = b;
        }
        if let Some(s) = v.get("dialectic_summary").and_then(|x| x.as_str()) {
            h.dialectic_summary = s.to_string();
        }
        if let Some(arr) = v.get("peer_cards").and_then(|x| x.as_array()) {
            h.peer_cards = arr.iter().filter_map(PeerCard::from_json).collect();
        }
        if let Some(n) = v.get("next_seq").and_then(|x| x.as_u64()) {
            h.next_seq = n;
        }
        h
    }

    pub fn save(&self) -> Result<(), String> {
        let Some(ref p) = self.path else {
            return Ok(());
        };
        if let Some(parent) = p.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("failed creating {}: {e}", parent.display()))?;
        }
        fs::write(p, self.to_json().to_json_string())
            .map_err(|e| format!("failed saving {}: {e}", p.display()))
    }

    pub fn update_profile(
        &mut self,
        user_name: Option<&str>,
        assistant_name: Option<&str>,
        communication_style: Option<&str>,
        auto_learn: Option<bool>,
        dialectic_summary: Option<&str>,
    ) -> Result<(), String> {
        let mut touched_profile = false;
        if let Some(u) = user_name {
            self.user_name = u.trim().to_string();
            touched_profile = true;
        }
        if let Some(a) = assistant_name {
            let trimmed = a.trim();
            if !trimmed.is_empty() {
                self.assistant_name = trimmed.to_string();
            }
        }
        if let Some(c) = communication_style {
            let trimmed = c.trim();
            if !trimmed.is_empty() {
                self.communication_style = trimmed.to_string();
                touched_profile = true;
            }
        }
        if let Some(al) = auto_learn {
            self.auto_learn = al;
        }
        if let Some(ds) = dialectic_summary {
            self.dialectic_summary = ds.trim().to_string();
        } else if touched_profile {
            self.refresh_dialectic_summary();
        }
        self.save()
    }

    pub fn add_card(
        &mut self,
        category: &str,
        summary: &str,
        source_session: &str,
        pinned: bool,
    ) -> Result<PeerCard, String> {
        let trimmed = summary.trim();
        if trimmed.is_empty() {
            return Err("card summary cannot be empty".to_string());
        }
        let cat = normalize_card_category(category);
        let now = now_secs();
        let low = trimmed.to_ascii_lowercase();
        if let Some(existing) = self
            .peer_cards
            .iter_mut()
            .find(|c| c.summary.to_ascii_lowercase() == low)
        {
            existing.updated_at = now;
            if pinned {
                existing.pinned = true;
            }
            let copy = existing.clone();
            self.refresh_dialectic_summary();
            self.save()?;
            return Ok(copy);
        }
        self.next_seq += 1;
        let card = PeerCard {
            id: format!("hc-{now}-{}", self.next_seq),
            category: cat,
            summary: trimmed.to_string(),
            confidence: 88,
            source_session: if source_session.trim().is_empty() {
                "manual".to_string()
            } else {
                source_session.trim().to_string()
            },
            updated_at: now,
            pinned,
        };
        self.peer_cards.push(card.clone());
        self.refresh_dialectic_summary();
        self.save()?;
        Ok(card)
    }

    pub fn delete_card(&mut self, id: &str) -> Result<bool, String> {
        let before = self.peer_cards.len();
        self.peer_cards.retain(|c| c.id != id);
        if self.peer_cards.len() == before {
            return Ok(false);
        }
        self.refresh_dialectic_summary();
        self.save()?;
        Ok(true)
    }

    pub fn toggle_pin(&mut self, id: &str, pinned: bool) -> Result<bool, String> {
        let Some(card) = self.peer_cards.iter_mut().find(|c| c.id == id) else {
            return Ok(false);
        };
        card.pinned = pinned;
        self.refresh_dialectic_summary();
        self.save()?;
        Ok(true)
    }

    pub fn refresh_dialectic_summary(&mut self) {
        let mut parts = Vec::new();
        if !self.user_name.is_empty() {
            parts.push(format!("Speaking with {}.", self.user_name));
        }
        parts.push(format!("Preferred tone: {}.", self.communication_style));
        let mut sorted: Vec<&PeerCard> = self.peer_cards.iter().collect();
        sorted.sort_by(|a, b| {
            b.pinned
                .cmp(&a.pinned)
                .then_with(|| b.updated_at.cmp(&a.updated_at))
        });
        let highlights: Vec<String> = sorted
            .into_iter()
            .take(4)
            .map(|c| format!("[{}] {}", c.category, c.summary))
            .collect();
        if !highlights.is_empty() {
            parts.push(format!("Key notes: {}", highlights.join(" • ")));
        }
        if parts.is_empty() {
            self.dialectic_summary = "Just getting started!".to_string();
        } else {
            self.dialectic_summary = parts.join(" ");
        }
    }

    /// Gently detect natural preferences, name, goals, or explicit "remember ..." cues during chat.
    pub fn auto_learn_from_message(
        &mut self,
        msg: &str,
        session_id: &str,
        palace: &mut MemPalace,
    ) -> Option<String> {
        if !self.auto_learn {
            return None;
        }
        let trimmed = msg.trim();
        if trimmed.len() < 4 || trimmed.len() > 600 {
            return None;
        }
        let lower = trimmed.to_ascii_lowercase();
        // Skip recall questions so we never store "remember about me?" as a fact.
        if lower.starts_with("what do you remember")
            || lower.starts_with("do you remember")
            || lower.starts_with("who am i")
            || lower.starts_with("what do you know about me")
        {
            return None;
        }

        for prefix in ["my name is ", "call me ", "i'm called "] {
            if let Some(idx) = lower.find(prefix) {
                let rest = &trimmed[idx + prefix.len()..];
                let candidate = extract_name_phrase(rest);
                if !candidate.is_empty() && candidate.len() <= 40 {
                    self.user_name = candidate.clone();
                    let _ = self.add_card(
                        "fact",
                        &format!("Name: {candidate}"),
                        session_id,
                        true,
                    );
                    let _ = palace.add_drawer(
                        "personal",
                        "identity",
                        &format!("User's name: {candidate}"),
                        &format!("User introduced themselves as {candidate}."),
                        vec!["identity".to_string(), "honcho".to_string()],
                        5,
                        "honcho-auto",
                    );
                    return Some(format!("Your name ({candidate})"));
                }
            }
        }

        for prefix in [
            "remember that ",
            "remember: ",
            "remember ",
            "don't forget ",
            "dont forget ",
            "please note ",
        ] {
            if lower.starts_with(prefix) || lower.contains(&format!(". {prefix}")) {
                let start = if lower.starts_with(prefix) {
                    prefix.len()
                } else {
                    lower.find(prefix).unwrap_or(0) + prefix.len()
                };
                let fact = clean_fact_tail(&trimmed[start..]);
                if fact.len() >= 4 {
                    let _ = self.add_card("fact", &fact, session_id, false);
                    let _ = palace.add_drawer(
                        "personal",
                        "notes",
                        &fact.chars().take(48).collect::<String>(),
                        &fact,
                        vec!["remembered".to_string()],
                        4,
                        "honcho-auto",
                    );
                    let _ = palace.add_diary("remembered", &fact);
                    return Some(fact);
                }
            }
        }

        for prefix in ["i prefer ", "i really like ", "i like "] {
            if let Some(idx) = lower.find(prefix) {
                let fact = clean_fact_tail(&trimmed[idx..]);
                if fact.len() >= 8 && !fact.ends_with('?') {
                    let _ = self.add_card("preference", &fact, session_id, false);
                    let _ = palace.add_drawer(
                        "personal",
                        "preferences",
                        &fact.chars().take(48).collect::<String>(),
                        &fact,
                        vec!["preference".to_string()],
                        4,
                        "honcho-auto",
                    );
                    return Some(fact);
                }
            }
        }

        for prefix in [
            "i'm working on ",
            "i am working on ",
            "my goal is ",
            "i want to build ",
        ] {
            if let Some(idx) = lower.find(prefix) {
                let fact = clean_fact_tail(&trimmed[idx..]);
                if fact.len() >= 10 && !fact.ends_with('?') {
                    let _ = self.add_card("goal", &fact, session_id, false);
                    let _ = palace.add_drawer(
                        "projects",
                        "active",
                        &fact.chars().take(48).collect::<String>(),
                        &fact,
                        vec!["project".to_string(), "goal".to_string()],
                        4,
                        "honcho-auto",
                    );
                    return Some(fact);
                }
            }
        }

        None
    }

    pub fn to_json(&self) -> JsonValue {
        let mut sorted_cards = self.peer_cards.clone();
        sorted_cards.sort_by(|a, b| {
            b.pinned
                .cmp(&a.pinned)
                .then_with(|| b.updated_at.cmp(&a.updated_at))
        });
        JsonValue::obj(vec![
            ("user_name", JsonValue::Str(self.user_name.clone())),
            (
                "assistant_name",
                JsonValue::Str(self.assistant_name.clone()),
            ),
            (
                "communication_style",
                JsonValue::Str(self.communication_style.clone()),
            ),
            ("auto_learn", JsonValue::Bool(self.auto_learn)),
            (
                "dialectic_summary",
                JsonValue::Str(self.dialectic_summary.clone()),
            ),
            (
                "peer_cards",
                JsonValue::Arr(sorted_cards.iter().map(PeerCard::to_json).collect()),
            ),
            ("next_seq", JsonValue::Int(self.next_seq as i64)),
        ])
    }
}

/// Build unified memory preamble combining Honcho profile, MemPalace drawers/KG, and `MEMORY.md`.
pub fn build_unified_memory_context(
    honcho: &HonchoStore,
    palace: &MemPalace,
    memory_store: Option<&MemoryStore>,
    query: &str,
    max_chars: usize,
) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "[Assistant Identity]\nYou are {}, communicating in a {} tone.\n\n",
        honcho.assistant_name, honcho.communication_style
    ));
    if !honcho.user_name.is_empty() || !honcho.peer_cards.is_empty() {
        out.push_str(&format!("[User Model (Honcho)]\n{}\n\n", honcho.dialectic_summary));
    }

    let mut drawers = palace.search_drawers(query, None, 4);
    if drawers.is_empty() {
        drawers = palace.search_drawers("", None, 3);
    }
    let drawers: Vec<PalaceDrawer> = drawers
        .into_iter()
        .filter(|d| d.id != "drw-welcome")
        .collect();
    if !drawers.is_empty() {
        out.push_str("[Relevant Memories (MemPalace)]\n");
        for d in drawers {
            out.push_str(&format!("- ({}/{}) {}: {}\n", d.wing, d.room, d.title, d.content));
        }
        out.push('\n');
    }

    let mut triples = palace.kg_query(query, false);
    if triples.is_empty() {
        triples = palace.kg_query("", false);
    }
    if !triples.is_empty() {
        out.push_str("[Known Facts]\n");
        for t in triples.into_iter().take(4) {
            out.push_str(&format!("- {} {} {}\n", t.subject, t.predicate, t.object));
        }
        out.push('\n');
    }

    if let Some(mem) = memory_store {
        let legacy = mem.build_context_block(max_chars / 2);
        if !legacy.trim().is_empty() {
            out.push_str(&legacy);
        }
    }

    out.chars().take(max_chars).collect()
}

fn normalize_slug(raw: &str) -> String {
    raw.trim()
        .to_ascii_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '-' })
        .collect::<String>()
        .trim_matches('-')
        .to_string()
}

fn normalize_card_category(raw: &str) -> String {
    match raw.trim().to_ascii_lowercase().as_str() {
        "preference" | "pref" => "preference".to_string(),
        "goal" | "project" => "goal".to_string(),
        "fact" | "identity" => "fact".to_string(),
        "style" | "tone" => "style".to_string(),
        _ => "context".to_string(),
    }
}

fn extract_name_phrase(rest: &str) -> String {
    let raw = rest
        .split(['.', ',', '!', '?', '\n', ';'])
        .next()
        .unwrap_or("")
        .trim();
    let mut words = Vec::new();
    for w in raw.split_whitespace().take(3) {
        let low = w.to_ascii_lowercase();
        if !words.is_empty()
            && matches!(
                low.as_str(),
                "and" | "but" | "so" | "or" | "i" | "from" | "working" | "here" | "today"
            )
        {
            break;
        }
        words.push(w);
    }
    words.join(" ").trim_matches('"').trim_matches('\'').to_string()
}

fn clean_fact_tail(raw: &str) -> String {
    raw.split('\n')
        .next()
        .unwrap_or(raw)
        .trim()
        .trim_end_matches('.')
        .trim()
        .to_string()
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
    fn palace_drawers_kg_timeline_tunnels_and_honcho_autolearn() {
        let tmp = std::env::temp_dir().join(format!("aristotele_palace_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();

        let mut palace = MemPalace::open_or_bootstrap(&tmp).unwrap();
        assert!(tmp.join("palace.json").exists());
        assert!(palace.wings.contains(&"personal".to_string()));

        let d = palace
            .add_drawer(
                "projects",
                "kitchen",
                "Sourdough recipe",
                "Hydration 75%, cold ferment 14 hours in fridge.",
                vec!["baking".to_string()],
                5,
                "user",
            )
            .unwrap();
        assert_eq!(palace.search_drawers("sourdough", Some("projects"), 5).len(), 1);
        assert!(palace.search_drawers("sourdough", Some("people"), 5).is_empty());

        let kg = palace
            .kg_add("Project Atlas", "target_launch", "Spring", 95, "q1")
            .unwrap();
        assert_eq!(palace.kg_query("Atlas", false).len(), 1);
        assert!(palace.kg_invalidate(&kg.id).unwrap());
        assert!(palace.kg_query("Atlas", false).is_empty());
        assert_eq!(palace.kg_query("Atlas", true).len(), 1);

        let tun = palace
            .add_tunnel("projects", "kitchen", "personal", "notes", "weekend notes")
            .unwrap();
        assert_eq!(palace.tunnels.len(), 1);
        assert!(palace.delete_tunnel(&tun.id).unwrap());
        assert!(palace.delete_drawer(&d.id).unwrap());

        let mut honcho = HonchoStore::open_or_bootstrap(&tmp).unwrap();
        assert!(tmp.join("honcho.json").exists());
        let saved = honcho.auto_learn_from_message("Hi, my name is Peter!", "sess-1", &mut palace);
        assert!(saved.is_some());
        assert_eq!(honcho.user_name, "Peter");

        let pref = honcho.auto_learn_from_message(
            "I prefer warm, plain language summaries",
            "sess-1",
            &mut palace,
        );
        assert!(pref.is_some());
        assert!(honcho.dialectic_summary.contains("Peter"));

        // Persist reload check
        let honcho2 = HonchoStore::open_or_bootstrap(&tmp).unwrap();
        assert_eq!(honcho2.user_name, "Peter");
        assert!(honcho2.peer_cards.len() >= 2);

        let _ = fs::remove_dir_all(&tmp);
    }
}
