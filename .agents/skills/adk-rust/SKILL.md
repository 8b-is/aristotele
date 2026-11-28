---
name: adk-rust
description: Build, configure, test, and integrate Rust multi-agent loops and MCP tool bridges using zavora-ai/adk-rust (v2.3.0), including feature presets, LlmAgentBuilder, FunctionTool, Runner, MemoryServiceAdapter, and Aristotele's isolated adk-agent-loop crate.
---

# ADK-Rust (`zavora-ai/adk-rust` v2.3.0) Skill

Use this skill when building or maintaining Rust AI agent runtimes powered by [`zavora-ai/adk-rust`](https://github.com/zavora-ai/adk-rust), or extending Aristotele's behind-the-scenes agentic loop (`adk-agent-loop/`).

## Core Principles

1. **Isolate from Zero-Dependency Cores:** Keep `adk-rust` in its own standalone `[workspace]` crate (like `adk-agent-loop/`) when pairing with dependency-free workspaces such as `aristotele`'s 6 core crates. Bridge over JSON-RPC / MCP (`http://127.0.0.1:1337/mcp`) instead of polluting core `Cargo.lock` graphs.
2. **Pick Minimal Feature Flags:** `adk-rust = "2.3.0"` pulls all 40+ sub-crates only when `standard`/`enterprise`/`full` are enabled. Use `default-features = false` with explicit features to keep compile times fast.
3. **Top-Level Core Re-Exports:** In `v2.3.0`, `adk_core` items (`Agent`, `Content`, `Llm`, `LlmResponse`, `Memory`, `SessionId`, `UserId`, `EventTextDeltas`) are re-exported directly from `adk_rust::*` and included in `adk_rust::prelude::*`. Do not write `adk_rust::adk_core::*`.
4. **Adapt `MemoryService` for `Runner`:** `InMemoryMemoryService` implements `adk_memory::MemoryService`; wrap it with `adk_rust::memory::MemoryServiceAdapter::new(service, app_name, user_id)` before passing it to `Runner::builder().memory_service(...)` (which takes `Arc<dyn Memory>`).

## Quick Start Pattern (`adk-rust` v2.3.0)

```rust
use adk_rust::memory::MemoryServiceAdapter;
use adk_rust::model::GeminiModel;
use adk_rust::prelude::*;
use adk_rust::session::CreateRequest;
use adk_rust::{EventTextDeltas, Memory, SessionId, UserId};
use futures::StreamExt;
use std::{collections::HashMap, sync::Arc};

pub async fn run_once(api_key: &str, prompt: &str) -> Result<String> {
    let model = Arc::new(GeminiModel::new(api_key, "gemini-2.5-flash")?);
    let agent = Arc::new(
        LlmAgentBuilder::new("assistant")
            .description("Helpful agent")
            .instruction("Answer concisely and invoke tools when needed.")
            .model(model)
            .build()?,
    );

    let session_service: Arc<dyn adk_rust::session::SessionService> =
        Arc::new(InMemorySessionService::new());
    let memory_service: Arc<dyn Memory> = Arc::new(MemoryServiceAdapter::new(
        Arc::new(InMemoryMemoryService::new()),
        "my-app",
        "user-1",
    ));

    let session_id = SessionId::generate();
    session_service
        .create(CreateRequest {
            app_name: "my-app".into(),
            user_id: "user-1".into(),
            session_id: Some(session_id.to_string()),
            state: HashMap::new(),
        })
        .await?;

    let runner = Runner::builder()
        .app_name("my-app")
        .agent(agent)
        .session_service(session_service)
        .memory_service(memory_service)
        .build()?;

    let mut stream = runner
        .run(UserId::new("user-1")?, session_id, Content::new("user").with_text(prompt))
        .await?;

    let mut out = String::new();
    let mut deltas = EventTextDeltas::default();
    while let Some(evt) = stream.next().await {
        let evt = evt?;
        let evt = deltas.push(&evt);
        if let Some(c) = &evt.llm_response.content {
            for part in &c.parts {
                if let Some(text) = part.text() {
                    out.push_str(text);
                }
            }
        }
    }
    Ok(out)
}
```

## Aristotele `adk-agent-loop` CLI & Modes

```sh
# Offline deterministic smoke check (uses MockLlm, dev telemetry)
cargo run --manifest-path adk-agent-loop/Cargo.toml -- --check --env dev

# Production run with Gemini + Aristotele MCP tools
export GOOGLE_API_KEY=...
cargo run --manifest-path adk-agent-loop/Cargo.toml -- \
  --env prod --provider gemini --model gemini-2.5-flash \
  --prompt "Inspect SPHIST/1 status and search MemPalace for project milestones"

# Local Ollama run without cloud API keys
cargo run --manifest-path adk-agent-loop/Cargo.toml -- \
  --env dev --provider ollama --model qwen2.5-coder:7b --prompt "Summarize active tools"
```

## Detailed References

- Feature presets, model providers, and optional GCP/Firebase backends: [references/crates-and-features.md](references/crates-and-features.md)
- Offline `MockLlm` testing, `FunctionTool` MCP wrappers, and BigQuery/Cloud Logging schemas: [references/agentic-loop-patterns.md](references/agentic-loop-patterns.md)
