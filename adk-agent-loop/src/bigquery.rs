use crate::config::LoopConfig;
use crate::telemetry::AgentLogRecord;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

const EST_TOKENS_PER_TURN: u64 = 850;
const EST_CLOUD_COST_PER_TURN_USD: f64 = 0.00051;

/// Exact 12-column row matching `ailogic-74fae.aristotele_{dev,prod}.agent_events`.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BigQueryEventRow {
    pub event_id: String,
    pub recorded_at: String,
    pub environment: String,
    #[serde(default)]
    pub user_uid: Option<String>,
    #[serde(default)]
    pub session_id: Option<String>,
    pub agent_name: String,
    #[serde(default)]
    pub provider: Option<String>,
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default)]
    pub inference_source: Option<String>,
    pub latency_ms: f64,
    pub status: String,
    #[serde(default = "default_metadata")]
    pub metadata: Value,
}

fn default_metadata() -> Value {
    json!({})
}

/// Incoming telemetry payload where server-managed defaults may be omitted.
#[derive(Clone, Debug, Deserialize)]
pub struct TelemetryIngestRequest {
    pub event_id: Option<String>,
    pub recorded_at: Option<String>,
    pub environment: Option<String>,
    pub user_uid: Option<String>,
    pub session_id: Option<String>,
    pub agent_name: Option<String>,
    pub provider: Option<String>,
    pub model: Option<String>,
    pub inference_source: Option<String>,
    pub latency_ms: Option<f64>,
    pub status: Option<String>,
    pub metadata: Option<Value>,
}

#[derive(Clone, Debug, Serialize)]
pub struct HybridSavingsSummary {
    pub total_turns: u64,
    pub on_device_turns: u64,
    pub engram_turns: u64,
    pub cloud_turns: u64,
    pub privacy_pct: u64,
    pub avg_on_device_ms: f64,
    pub avg_cloud_ms: f64,
    pub est_tokens_kept_local: u64,
    pub est_cloud_cost_usd: f64,
    pub est_savings_usd: f64,
    pub bq_table: String,
    pub cloud_log_name: String,
    pub spooled_events: u64,
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
enum SourceBucket {
    Engram,
    Cloud,
    OnDevice,
}

fn classify_source(inference_source: Option<&str>, provider: Option<&str>) -> SourceBucket {
    let src = inference_source.unwrap_or("").to_ascii_lowercase();
    let prov = provider.unwrap_or("").to_ascii_lowercase();
    if src.contains("engram") || prov.contains("engram") {
        SourceBucket::Engram
    } else if src.contains("cloud") || src.contains("hf") || prov.contains("huggingface") {
        SourceBucket::Cloud
    } else {
        SourceBucket::OnDevice
    }
}

/// Convert UNIX epoch seconds into an RFC3339 UTC timestamp string without external crates.
pub fn unix_secs_to_rfc3339(secs: u64) -> String {
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    let hour = rem / 3_600;
    let minute = (rem % 3_600) / 60;
    let second = rem % 60;

    // Howard Hinnant's civil-from-days algorithm in UTC.
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = y + if m <= 2 { 1 } else { 0 };

    format!("{year:04}-{m:02}-{d:02}T{hour:02}:{minute:02}:{second:02}Z")
}

pub fn now_unix_millis() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
}

pub fn now_rfc3339() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    unix_secs_to_rfc3339(secs)
}

pub fn normalize_row(cfg: &LoopConfig, req: TelemetryIngestRequest) -> BigQueryEventRow {
    let ms = now_unix_millis();
    let env_norm = match req.environment.as_deref() {
        Some("development" | "dev") => "development".to_string(),
        Some("production" | "prod") => "production".to_string(),
        _ => cfg.app_env.as_str().to_string(),
    };
    let event_id = req
        .event_id
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| format!("adk-{env_norm}-{ms}"));
    BigQueryEventRow {
        event_id,
        recorded_at: req
            .recorded_at
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(now_rfc3339),
        environment: env_norm,
        user_uid: req.user_uid.filter(|s| !s.trim().is_empty()),
        session_id: req.session_id.filter(|s| !s.trim().is_empty()),
        agent_name: req
            .agent_name
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| "aristotele-adk-loop".to_string()),
        provider: req.provider.or_else(|| Some(cfg.provider.as_str().to_string())),
        model: req.model.or_else(|| Some(cfg.model.clone())),
        inference_source: req.inference_source.or_else(|| Some("cloud".to_string())),
        latency_ms: req.latency_ms.unwrap_or(0.0).max(0.0),
        status: req
            .status
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| "ok".to_string()),
        metadata: req.metadata.unwrap_or_else(default_metadata),
    }
}

pub fn build_sample_row(cfg: &LoopConfig) -> BigQueryEventRow {
    let ms = now_unix_millis();
    BigQueryEventRow {
        event_id: format!("adk-sample-{}-{ms}", cfg.app_env.as_str()),
        recorded_at: now_rfc3339(),
        environment: cfg.app_env.as_str().to_string(),
        user_uid: None,
        session_id: Some(format!("sample-session-{ms}")),
        agent_name: "aristotele-adk-loop".to_string(),
        provider: Some(cfg.provider.as_str().to_string()),
        model: Some(cfg.model.clone()),
        inference_source: Some("adk_sample".to_string()),
        latency_ms: 4.2,
        status: "ok".to_string(),
        metadata: json!({
            "source": "adk-agent-loop",
            "schema": "agent_events_v1"
        }),
    }
}

pub struct TelemetryStore {
    pub cfg: LoopConfig,
    pub spool_path: PathBuf,
    events: Vec<BigQueryEventRow>,
    total_turns: u64,
    on_device_turns: u64,
    engram_turns: u64,
    cloud_turns: u64,
    on_device_latency_sum_ms: f64,
    cloud_latency_sum_ms: f64,
    spooled_events: u64,
}

impl TelemetryStore {
    pub fn new(cfg: LoopConfig, spool_path: PathBuf) -> Self {
        Self {
            cfg,
            spool_path,
            events: Vec::new(),
            total_turns: 0,
            on_device_turns: 0,
            engram_turns: 0,
            cloud_turns: 0,
            on_device_latency_sum_ms: 0.0,
            cloud_latency_sum_ms: 0.0,
            spooled_events: 0,
        }
    }

    pub fn record_event(&mut self, row: BigQueryEventRow) -> anyhow::Result<HybridSavingsSummary> {
        if let Some(parent) = self.spool_path.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent)?;
        }
        let line = serde_json::to_string(&row)?;
        let mut f = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.spool_path)?;
        writeln!(f, "{line}")?;

        self.total_turns += 1;
        self.spooled_events += 1;
        match classify_source(row.inference_source.as_deref(), row.provider.as_deref()) {
            SourceBucket::Engram => {
                self.engram_turns += 1;
                self.on_device_latency_sum_ms += row.latency_ms.max(0.0);
            }
            SourceBucket::Cloud => {
                self.cloud_turns += 1;
                self.cloud_latency_sum_ms += row.latency_ms.max(0.0);
            }
            SourceBucket::OnDevice => {
                self.on_device_turns += 1;
                self.on_device_latency_sum_ms += row.latency_ms.max(0.0);
            }
        }

        let log = AgentLogRecord::new(
            &self.cfg,
            if row.status.eq_ignore_ascii_case("error") {
                "ERROR"
            } else {
                "INFO"
            },
            "bq_telemetry_event",
            row.latency_ms.round().max(0.0) as u128,
            json!({
                "event_id": row.event_id,
                "bigquery_table": format!("{}.{}.agent_events", self.cfg.firebase_project_id, self.cfg.bigquery_dataset),
                "inference_source": row.inference_source,
                "model": row.model,
            }),
        );
        if let Ok(log_line) = serde_json::to_string(&log) {
            eprintln!("{log_line}");
        }

        self.events.push(row);
        if self.events.len() > 500 {
            let drain_n = self.events.len() - 500;
            self.events.drain(0..drain_n);
        }

        Ok(self.summary())
    }

    pub fn summary(&self) -> HybridSavingsSummary {
        let local_turns = self.on_device_turns + self.engram_turns;
        let privacy_pct = (local_turns * 100)
            .checked_div(self.total_turns)
            .unwrap_or(100);
        let avg_on_device_ms = if local_turns == 0 {
            0.0
        } else {
            ((self.on_device_latency_sum_ms / (local_turns as f64)) * 100.0).round() / 100.0
        };
        let avg_cloud_ms = if self.cloud_turns == 0 {
            0.0
        } else {
            ((self.cloud_latency_sum_ms / (self.cloud_turns as f64)) * 100.0).round() / 100.0
        };
        let est_tokens_kept_local = local_turns * EST_TOKENS_PER_TURN;
        let est_cloud_cost_usd =
            (((self.cloud_turns as f64) * EST_CLOUD_COST_PER_TURN_USD) * 10_000.0).round()
                / 10_000.0;
        let est_savings_usd =
            (((local_turns as f64) * EST_CLOUD_COST_PER_TURN_USD) * 10_000.0).round() / 10_000.0;

        HybridSavingsSummary {
            total_turns: self.total_turns,
            on_device_turns: self.on_device_turns,
            engram_turns: self.engram_turns,
            cloud_turns: self.cloud_turns,
            privacy_pct,
            avg_on_device_ms,
            avg_cloud_ms,
            est_tokens_kept_local,
            est_cloud_cost_usd,
            est_savings_usd,
            bq_table: format!(
                "{}.{}.agent_events",
                self.cfg.firebase_project_id, self.cfg.bigquery_dataset
            ),
            cloud_log_name: format!(
                "projects/{}/logs/{}",
                self.cfg.firebase_project_id, self.cfg.cloud_log_name
            ),
            spooled_events: self.spooled_events,
        }
    }

    pub fn recent_events(&self, limit: usize) -> Vec<BigQueryEventRow> {
        let len = self.events.len();
        let start = len.saturating_sub(limit);
        self.events[start..].iter().rev().cloned().collect()
    }

    pub fn reset_spool_counter(&mut self) {
        self.spooled_events = 0;
    }
}

pub fn default_spool_path(cfg: &LoopConfig) -> PathBuf {
    std::env::temp_dir().join(format!(
        "aristotele-adk-{}.ndjson",
        cfg.app_env.as_str()
    ))
}

pub fn flush_spool_to_bigquery(
    project_id: &str,
    dataset: &str,
    spool_path: &Path,
) -> anyhow::Result<String> {
    if !spool_path.exists() {
        anyhow::bail!("spool file {} does not exist", spool_path.display());
    }
    let meta = fs::metadata(spool_path)?;
    if meta.len() == 0 {
        anyhow::bail!("spool file {} is empty", spool_path.display());
    }
    let table_spec = format!("{project_id}:{dataset}.agent_events");
    let out = Command::new("bq")
        .args([
            "load",
            &format!("--project_id={project_id}"),
            "--source_format=NEWLINE_DELIMITED_JSON",
            &table_spec,
            &spool_path.to_string_lossy(),
        ])
        .output()
        .map_err(|e| anyhow::anyhow!("failed executing bq CLI: {e}"))?;

    let combined = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
    .trim()
    .to_string();

    if !out.status.success() {
        anyhow::bail!("bq load exited with {}: {}", out.status, combined);
    }
    Ok(if combined.is_empty() {
        format!("Loaded NDJSON batch into {project_id}.{dataset}.agent_events")
    } else {
        combined
    })
}
