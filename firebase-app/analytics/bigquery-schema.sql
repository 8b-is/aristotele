-- BigQuery Schemas for Aristotele Dev & Prod Telemetry (Project: ailogic-74fae)
-- Provision datasets via:
--   bq mk --dataset --location=US ailogic-74fae:aristotele_dev
--   bq mk --dataset --location=US ailogic-74fae:aristotele_prod

CREATE SCHEMA IF NOT EXISTS `ailogic-74fae.aristotele_dev`;
CREATE SCHEMA IF NOT EXISTS `ailogic-74fae.aristotele_prod`;

CREATE TABLE IF NOT EXISTS `ailogic-74fae.aristotele_dev.agent_events` (
  event_id STRING NOT NULL,
  recorded_at TIMESTAMP NOT NULL,
  environment STRING NOT NULL,
  user_uid STRING,
  session_id STRING,
  agent_name STRING,
  provider STRING,
  model STRING,
  inference_source STRING,
  latency_ms FLOAT64,
  status STRING NOT NULL,
  metadata JSON
)
PARTITION BY DATE(recorded_at)
CLUSTER BY environment, provider, status;

CREATE TABLE IF NOT EXISTS `ailogic-74fae.aristotele_prod.agent_events` (
  event_id STRING NOT NULL,
  recorded_at TIMESTAMP NOT NULL,
  environment STRING NOT NULL,
  user_uid STRING,
  session_id STRING,
  agent_name STRING,
  provider STRING,
  model STRING,
  inference_source STRING,
  latency_ms FLOAT64,
  status STRING NOT NULL,
  metadata JSON
)
PARTITION BY DATE(recorded_at)
CLUSTER BY environment, provider, status;
