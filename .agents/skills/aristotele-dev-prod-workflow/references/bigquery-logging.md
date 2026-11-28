# BigQuery & Cloud Logging Reference (`ailogic-74fae`)

Aristotele isolates development and production observability across both BigQuery datasets and Cloud Logging log streams.

## 1. BigQuery Provisioning (`firebase-app/analytics/bigquery-schema.sql`)

```sh
bq mk --dataset --location=US ailogic-74fae:aristotele_dev
bq mk --dataset --location=US ailogic-74fae:aristotele_prod
bq query --project_id=ailogic-74fae --use_legacy_sql=false < firebase-app/analytics/bigquery-schema.sql
```

Both `aristotele_dev.agent_events` and `aristotele_prod.agent_events` are partitioned by `DATE(recorded_at)` and clustered by `(environment, provider, status)`:

| Column | Type | Notes |
| :--- | :--- | :--- |
| `event_id` | `STRING NOT NULL` | Unique event identifier |
| `recorded_at` | `TIMESTAMP NOT NULL` | Partition column |
| `environment` | `STRING NOT NULL` | `"development"` or `"production"` |
| `user_uid` | `STRING` | Nullable Firebase Auth UID |
| `session_id` | `STRING` | Nullable session ID |
| `agent_name` | `STRING` | `"studio"`, `"aristotele-adk-loop"`, etc. |
| `provider` | `STRING` | `"gemini"`, `"openai"`, `"anthropic"`, `"ollama"`, `"local"` |
| `model` | `STRING` | Model ID (`gemini-2.5-flash`, `qwen2.5-coder:7b`, etc.) |
| `inference_source` | `STRING` | `"chrome-nano"`, `"local-kolibry"`, `"firebase-ai-logic"`, etc. |
| `latency_ms` | `FLOAT64` | Turn latency in milliseconds |
| `status` | `STRING NOT NULL` | `"ok"` / `"INFO"` / `"ERROR"` |
| `metadata` | `JSON` | Arbitrary structured tool/routing attributes |

## 2. Cloud Logging JSON Format

Both Studio (`firebase-app/src/observability.js` -> `buildCloudLogEntry`) and `adk-agent-loop` (`adk-agent-loop/src/telemetry.rs` -> `AgentLogRecord`) emit structured logs targeted to:
- **Dev:** `projects/ailogic-74fae/logs/aristotele-dev` (`bigquery_dataset: "aristotele_dev"`)
- **Prod:** `projects/ailogic-74fae/logs/aristotele-prod` (`bigquery_dataset: "aristotele_prod"`)

Use `AgentLogRecord::to_bigquery_ndjson()` when exporting ADK runner events for newline-delimited BigQuery batch loads (`bq load --source_format=NEWLINE_DELIMITED_JSON`).
