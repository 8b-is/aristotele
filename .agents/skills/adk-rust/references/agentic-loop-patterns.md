# ADK-Rust Agentic Loop & Testing Patterns

Patterns used in `adk-agent-loop/` to keep Aristotele's behind-the-scenes orchestration deterministic, testable offline, and separated between `development` and `production`.

## 1. Bridging External MCP Servers with `FunctionTool`

When the agent loop targets a running JSON-RPC MCP daemon (such as Aristotele on `http://127.0.0.1:1337/mcp`), mark read-only inspection tools explicitly so the planner knows they are side-effect free:

```rust
let engram_lookup = FunctionTool::new(
    "engram_lookup",
    "Query Aristotele's local O(1) pinned Engram answer table.",
    move |_ctx, args| {
        let url = mcp_url.clone();
        async move { call_aristotele_mcp(&url, "engram_lookup", args).await }
    },
)
.with_read_only(true)
.with_concurrency_safe(true);
```

Forward CSRF / session tokens (`X-Aristotele-Token`) from environment variables (`ARISTOTELE_CSRF_TOKEN`) rather than hardcoding secrets.

## 2. Offline Verification via `MockLlm`

Verify `LlmAgentBuilder`, `FunctionTool` registration, `InMemorySessionService`, `MemoryServiceAdapter`, and `Runner` streaming without network calls or API keys:

```rust
use adk_rust::model::MockLlm;
use adk_rust::prelude::*;
use std::sync::Arc;

pub fn build_mock_model(reply_text: &str) -> Arc<dyn Llm> {
    let resp = LlmResponse::new(Content::new("model").with_text(reply_text));
    Arc::new(MockLlm::new("aristotele-mock").with_response(resp))
}
```

## 3. Standalone Cargo Workspace Rule

When adding an `adk-rust` crate inside a parent repo whose own root `Cargo.toml` excludes it (e.g. `exclude = ["adk-agent-loop"]`), include an explicit `[workspace]` table inside the sub-crate's `Cargo.toml`:

```toml
[package]
name = "aristotele-adk-loop"
version = "0.7.1"
edition = "2024"

[workspace]
```

This prevents Cargo from climbing past the excluded directory into sibling repositories in parent folders.

## 4. Environment & Telemetry Separation (`AgentLogRecord`)

Emit one structured JSON line to stderr (`eprintln!`) per run so Cloud Logging sinks and `bq load` ingestion partition cleanly:

- `--env dev` -> `aristotele_dev` BigQuery dataset, `projects/ailogic-74fae/logs/aristotele-dev`, loads `firebase-app/.env.development` (non-overriding via `dotenvy`).
- `--env prod` -> `aristotele_prod` BigQuery dataset, `projects/ailogic-74fae/logs/aristotele-prod`, loads `firebase-app/.env.production`.
