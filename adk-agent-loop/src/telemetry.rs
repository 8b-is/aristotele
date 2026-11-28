use crate::config::LoopConfig;
use serde::Serialize;
use serde_json::{Value, json};
use std::time::{SystemTime, UNIX_EPOCH};

/// Structured entry compatible with GCP Cloud Logging & BigQuery `agent_events`.
#[derive(Clone, Debug, Serialize)]
pub struct AgentLogRecord {
    pub severity: &'static str,
    #[serde(rename = "logName")]
    pub log_name: String,
    pub project_id: String,
    pub environment: &'static str,
    pub bigquery_dataset: String,
    pub component: &'static str,
    pub event: String,
    pub provider: String,
    pub model: String,
    pub latency_ms: u128,
    pub timestamp_ms: u128,
    pub metadata: Value,
}

impl AgentLogRecord {
    pub fn new(
        cfg: &LoopConfig,
        severity: &'static str,
        event: impl Into<String>,
        latency_ms: u128,
        metadata: Value,
    ) -> Self {
        let ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0);
        Self {
            severity,
            log_name: format!("projects/{}/logs/{}", cfg.firebase_project_id, cfg.cloud_log_name),
            project_id: cfg.firebase_project_id.clone(),
            environment: cfg.app_env.as_str(),
            bigquery_dataset: cfg.bigquery_dataset.clone(),
            component: "aristotele-adk-loop",
            event: event.into(),
            provider: cfg.provider.as_str().to_string(),
            model: cfg.model.clone(),
            latency_ms,
            timestamp_ms: ts,
            metadata,
        }
    }

    pub fn to_bigquery_ndjson(&self) -> String {
        json!({
            "event_id": format!("{}-{}", self.environment, self.timestamp_ms),
            "environment": self.environment,
            "agent_name": self.component,
            "provider": self.provider,
            "model": self.model,
            "latency_ms": self.latency_ms as f64,
            "status": self.severity,
            "metadata": self.metadata,
        })
        .to_string()
    }
}
