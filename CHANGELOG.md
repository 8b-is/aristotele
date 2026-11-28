# Changelog

All notable changes to **Aristotele** are documented in this file.

## [0.2.0] - 2026-11-27

### Added
- **Universal Multi-Transport Provider System (`23` presets + custom endpoints):**
  - In-process `kolibry` + `EngramTable`
  - Loopback & LAN HTTP/1.1 (`ollama`, `osaurus`, `lmstudio`, `llamacpp`, `vllm`, `a6000.8b.is`)
  - Cloud HTTPS via OS `curl` (`openai`, `anthropic` `/v1/messages`, `gemini` `:generateContent`, `openrouter`, `nous`, `deepseek`, `groq`, `xai`, `mistral`, `together`, `fireworks`, `github`)
  - Subscription CLI bridges (`cli:claude`, `cli:gemini`, `cli:codex`, `cli:ollama`) with fallback chain routing (`query_with_fallback`)
- **Hermes-Inspired Default Persistent Memory & Policy Governance:**
  - `MemoryStore` in `$ARISTOTELE_HOME` / `~/.aristotele` (`MEMORY.md`, `USER.md`, `SOUL.md`, `config.json`, `policy.json`, `sessions/`, `skills/`)
  - `PolicyConfig` command execution allowlist/denylist enforced before `run_command`
  - `.aye_consciousness.m8` export for `8b-is/smart-tree` & `8b-is/smart-vault` interop
- **`8b-is` Ecosystem Discovery & Integration (`aristotele ecosystem`):**
  - Registry & live binary probing across `kolibry`, `omnispherepop`, `smart-tree`, `smart-vault`, `crabcc`, `MLX-QUANT`, `spherepop-kernel`, `wupz`, `kompress-ultra`, `RustyNanoKVM`, `substack-mcp-rs`, `colibri`, `ayeos`, `rustybox`, and `zeno`
  - New built-in MCP tools (`memory_read`, `memory_search`, `memory_write`, `providers_status`, `ecosystem_probe`, `crabcc_query`) and MCP `memory://MEMORY.md`, `USER.md`, `SOUL.md` resources
- **Multi-Protocol AyeFire Server (`127.0.0.1:1337`):**
  - `GET /` embedded Sovereign Web Console
  - `POST /v1/messages` Anthropic Messages API compatibility
  - `GET /.well-known/agent.json` & `POST /a2a` Agent-to-Agent discovery & tasks
  - `GET /v1/providers`, `GET /v1/ecosystem`, `GET,POST /v1/memory`, `POST /v1/webhook`
- **Multi-Session `SPHIST/1` WAL Resume:**
  - `SphistLedger::hydrate_from_verified` preserves causal sequence & audit heads across restarts
- **HIVE-RL ShareGPT Export & Portable Packaging:**
  - `export_hive_rl_bundle` emits `SKILL.md`, `<skill>.ospop`, and `trajectories.jsonl`
  - Pinned Git dependencies to `8b-is/kolibry`, OS-agnostic installers (`scripts/install.sh`, `scripts/install.ps1`), GitHub Actions CI/Release/Pages workflows, and landing page (`docs/index.html`)

## [0.1.0] - 2026-11-27

### Added
- Initial 6-crate Sovereign BeeHive workspace (`aristotele-spherepop`, `aristotele-beehive`, `aristotele-hiverl`, `aristotele-engine`, `aristotele-ayefire`, `aristotele-cli`).
- Pure `#![no_std]` BLAKE3-256, 64-byte `0x62` wire seals, `honest-auth` 4-rung capability gate, `F_TOSS` 9-step coordinator, `O(1)` `pack5` Engram table, OpenAI HTTP/SSE daemon, and bidirectional MCP JSON-RPC 2.0 server & stdio client.
