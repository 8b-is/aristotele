/**
 * Structured Cloud Logging & BigQuery telemetry helpers (Dev vs Prod isolation).
 */

export function buildCloudLogEntry({
  environment = "production",
  severity = "INFO",
  component = "studio",
  event = "turn",
  userUid = null,
  sessionId = null,
  provider = "local",
  model = "",
  inferenceSource = "",
  latencyMs = 0,
  status = "ok",
  metadata = {},
} = {}) {
  const isDev = environment === "development" || environment === "dev";
  return {
    severity,
    logName: isDev
      ? "projects/ailogic-74fae/logs/aristotele-dev"
      : "projects/ailogic-74fae/logs/aristotele-prod",
    projectId: "ailogic-74fae",
    environment: isDev ? "development" : "production",
    component,
    event,
    timestamp: new Date().toISOString(),
    labels: {
      env: isDev ? "dev" : "prod",
      bigquery_dataset: isDev ? "aristotele_dev" : "aristotele_prod",
    },
    payload: {
      user_uid: userUid,
      session_id: sessionId,
      provider,
      model,
      inference_source: inferenceSource,
      latency_ms: latencyMs,
      status,
      metadata,
    },
  };
}

export function formatBigQueryRow(entry) {
  return {
    event_id:
      (typeof crypto !== "undefined" && crypto.randomUUID && crypto.randomUUID()) ||
      String(Date.now()),
    recorded_at: entry.timestamp || new Date().toISOString(),
    environment: entry.environment || "production",
    user_uid: entry.payload?.user_uid || null,
    session_id: entry.payload?.session_id || null,
    agent_name: entry.component || "studio",
    provider: entry.payload?.provider || null,
    model: entry.payload?.model || null,
    inference_source: entry.payload?.inference_source || null,
    latency_ms: Number(entry.payload?.latency_ms || 0),
    status: entry.payload?.status || "ok",
    metadata: JSON.stringify(entry.payload?.metadata || {}),
  };
}
