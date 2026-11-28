# `adk-rust` v2.3.0 Crates & Feature Flags Reference

Verified against `adk-rust` `v2.3.0` (`edition = "2024"`, `rust-version = "1.95"`).

## Preset Tiers

| Tier | Feature Flag | Included Capabilities |
| :--- | :--- | :--- |
| Minimal (default) | `minimal` | `agents`, `models`, `gemini`, `runner`, `sessions` |
| Standard | `standard` | `minimal` + `openai`, `anthropic`, `anthropic-client`, `skills`, `graph`, `auth`, `server`, `eval`, `guardrail`, `plugin`, `artifacts`, `tools`, `memory`, `telemetry`, `computer-use` |
| Enterprise | `enterprise` | `standard` + `realtime`, `browser`, `rag`, `payments`, `awp` |
| Full | `full` | `enterprise` + `audio`, `code`, `sandbox`, `code-tools`, `graph-functional`, `graph-node-cache`, `graph-delta`, `graph-time-travel` |

## Focused Custom Subset (Aristotele Default)

```toml
adk-rust = { version = "2.3.0", default-features = false, features = [
    "agents",
    "models",
    "gemini",
    "openai",
    "anthropic",
    "ollama",
    "tools",
    "runner",
    "sessions",
    "memory",
] }
```

## Model Providers & Feature Flags

- **Gemini Developer API:** `gemini` (`GeminiModel::new(&api_key, "gemini-2.5-flash")`)
- **Vertex AI Gemini:** `gemini-vertex`
- **OpenAI & OpenAI-compatible:** `openai` (`OpenAIClient`, `OpenAICompatible`, `AzureOpenAIClient`)
- **Anthropic:** `anthropic` (`AnthropicClient`, `AnthropicConfig`)
- **Local Ollama:** `ollama` (`OllamaModel`, `OllamaConfig`)
- **Other providers:** `openrouter`, `deepseek`, `groq`, `mistral`, `fireworks`, `together`, `perplexity`, `cerebras`, `sambanova`, `bedrock`, `azure-ai`, `opencode`

## GCP, Firebase & Persistence Features

- `firestore-session` -> enables `adk-session/firestore`
- `bigquery` -> enables `adk-tool/bigquery`
- `gcp-telemetry` -> enables `adk-telemetry/gcp`
- `gcp-secrets` -> enables `adk-auth/gcp-secrets`
- `gcs-artifacts` -> enables `adk-artifact/gcs`
- `gemini-agent-platform` / `gemini-agent-platform-full` -> full GCP Agent Platform bundle (`gemini-vertex`, `vertex-session`, `vertex-memory`, `gcp-telemetry`, `agent-engine`, `vertex-eval`, `vertex-rag`)
- `mcp` / `mcp-http` / `mcp-sampling` -> native `McpToolset` via `adk-tool`

## Multi-Agent & Graph Primitives (`agents` / `graph`)

- `LlmAgentBuilder`, `CustomAgentBuilder`, `LlmConditionalAgentBuilder`
- Workflow agents: `SequentialAgent`, `ParallelAgent`, `LoopAgent` (paired with `ExitLoopTool` when `tools` is enabled)
- Graph execution (`graph` feature): `StateGraph`, `GraphAgent`, `NodeOutput`, `Router`, `START`, `END`
- Repository note: `crates.io` serves `v2.3.0`; upstream `zavora-ai/adk-rust` `main` also tracks `3.0.0-rc` modular additions (`adk-harness`, `adk-kernel`, `adk-surface`, `adk-vision`).
