# Changelog

All notable changes to **Aristotele** are documented in this file.

## [0.6.0] - 2026-11-28 — #BuildHybridAI 2026 Edition

### Added
- **Official Firebase AI Logic Hybrid Inference (`firebase@13.4.0`):**
  - Wired `GoogleAIBackend` and `AgentPlatformBackend` with `InferenceMode` (`PREFER_ON_DEVICE`, `ONLY_ON_DEVICE`, `PREFER_IN_CLOUD`, `ONLY_IN_CLOUD`), `inCloudParams` (`gemini-2.5-flash`, `gemini-2.5-pro`), streaming `generateContentStream`, `response.inferenceSource` badges (`On-Device Gemini Nano` vs. `Cloud Gemini`), multimodal `inlineData` image attachments, and optional Firebase App Check (`ReCaptchaEnterpriseProvider` + localhost debug toggle).
  - Added persisted `FirebaseHybridConfig` (`memory.rs`), live `HybridTelemetry` (`on_device_turns`, `cloud_turns`, `engram_turns`, `local_turns`, `privacy_pct`), and HTTP endpoints `GET/POST /v1/firebase`, `POST /v1/sessions/record`, and `POST /v1/memory/context` (`runtime.rs`, `server.rs`).
- **Live Hosted Studio & Standalone Fallback (`docs/studio.html`):**
  - Identical Studio WebApp published directly to GitHub Pages with browser `localStorage` fallback for Chat sessions, Honcho profile, MemPalace drawers, and Firebase hybrid config when opened without a local daemon.
- **Instant Answers Unpin (`aristotele-beehive` & `server.rs`):**
  - Added `EngramTable::remove_slot`, `EngramStore::remove`, `POST /v1/engram/delete`, and a 1-click **Unpin** action in the Studio Instant Answers view.
- **Turnkey Firebase App & Devpost Submission Kit:**
  - Added [`firebase-app/`](firebase-app/) (`package.json`, `firebase.json`, `src/hybrid-router.js`, `public/index.html`) for instant Firebase Emulator / Hosting deployment and [`docs/DEVPOST_SUBMISSION.md`](docs/DEVPOST_SUBMISSION.md) for `#BuildHybridAI` 2026.

### Changed
- **WebApp UI/UX Polish (`crates/aristotele-ayefire/src/webapp.rs`):**
  - Replaced emoji icons with crisp inline SVGs, added a top-bar **Hybrid Mode Segmented Bar**, **Live Hybrid Privacy Pill**, multimodal image picker & preview chips, and Firebase AI Logic paste-JSON + **Test Hybrid Route** card.
- Updated `docs/index.html` and `README.md` with Live Studio links (`studio.html`), `v0.6.0` installer metadata, and `#BuildHybridAI` 2026 documentation.

## [0.5.0] - 2026-11-28

### Fixed
- **Cross-Directory `default.wal` Stability & Legacy Recovery (`runtime.rs`, `main.rs`):**
  - Persisted a dedicated 32-byte home-scoped key at `<home>/sovereign.key` (`0600` on Unix; overridable via `ARISTOTELE_KEY`) via `resolve_sovereign_key` and `RuntimeConfig::for_home_and_workspace`, so launching `aristotele app`, `tui`, `ask`, `audit`, `doctor`, or `hive-rl` from any directory verifies the same `~/.aristotele/sessions/default.wal`.
  - When encountering an older workspace-keyed WAL (`InvalidWitnessSeal`), runtime startup archives the prior file safely to `<wal_path>.legacy-<epoch>.bak` and initializes a fresh home-keyed WAL instead of aborting. `aristotele audit` remains strict.

### Changed / Performance
- **BLAKE3 Single-Block Fast Path & Compile-Time Schedule (`aristotele-spherepop/src/blake3.rs`):**
  - Replaced runtime `permute()` copies with a compile-time `MSG_SCHEDULE` table and inline `round_indexed`, plus a direct single-block path for `<= 64`-byte inputs (eliminating `cv_stack` zeroing on `0x62` seals and `SPHIST/1` hashes).
- **`O(1)` Engram Canonical `pack5` Check (`aristotele-beehive/src/engram.rs`):**
  - Eliminated two redundant `ospop_unpack5_row` decode loops per Engram lookup via direct canonical byte comparison.
- **Zero-Jitter Blocking HTTP & Parallel Loopback Probing (`server.rs`, `providers.rs`, `runtime.rs`):**
  - Removed the 10ms `WouldBlock` poll loop in `spawn_http_server` / `serve_http`, enabled `TCP_NODELAY`, and parallelized `127.0.0.1` provider port probes with `std::thread::scope` (`15ms` timeout).
- **Release Binary Size (`Cargo.toml`):** Enabled symbol stripping (`strip = "symbols"`) in `[profile.release]`.

### Documentation & Tooling
- Aligned `README.md`, `CONTRIBUTING.md`, `docs/index.html`, `scripts/install.sh`, and `scripts/install.ps1` around clear installation, everyday quick-start vs. developer commands, `MemPalace` + `Honcho`, and verified `v0.5.0` benchmarks.

## [0.4.0] - 2026-11-28

### Added
- **Hermes-Style Persistent Multi-Session Chat (`sessions.rs`, `/v1/sessions/*`):**
  - Full conversation history persisted per session in `<home>/sessions/chats/<id>.json` with sidebar switcher, search filter, auto-titling from the first message, rename, pin, and delete.
  - Multi-turn context forwarded seamlessly to OpenAI-compatible, Anthropic `/v1/messages`, Gemini, and CLI bridges.
- **Built-In Native MemPalace + Honcho Memory System (`palace.rs`, `/v1/palace/*`, `/v1/honcho/*`):**
  - **MemPalace (`palace.json`):** Organized spatial memory across **Wings** (`personal`, `projects`, `ideas`, `people`, `knowledge`), **Rooms**, searchable **Drawers** with tags & importance, **Temporal Knowledge Graph** triples with historical invalidation, **Cross-Wing Tunnels**, and **Agent Diary**.
  - **Honcho (`honcho.json`):** Dialectic user model, customizable assistant personality/tone, pinned peer cards, and automatic transparent memory capture (`"My name is..."`, `"I prefer..."`, `"Remember that..."`).
  - Added 6 native MCP tools (`palace_search`, `palace_add_drawer`, `palace_kg_query`, `palace_kg_add`, `honcho_profile`, `honcho_remember`).
- **6 Curated Themes & Non-Technical-First WebApp + TUI:**
  - Redesigned `WEBAPP_HTML` (`aristotele app` / `GET /`) with 6 instant themes (`Midnight Honey`, `Daylight Paper`, `Nordic Frost`, `Matcha Sage`, `Sunset Ember`, `High Contrast`), warm onboarding cards, Markdown rendering, 1-click **Auto-Detect Local AI**, inline API key saving (`config.json` `0600`), automatic `Rung3ExternalNet` unlock on provider switch, loopback self-call guard (`X-Aristotele-Internal: 1`), and optional **Dev Mode** toggle.
  - Friendly conversational offline responses replace raw low-level diagnostic output in chat UI, TUI, and `aristotele ask` / `chat` (set `ARISTOTELE_DEV=1` or toggle **Dev Mode** to view witness seals).

## [0.3.0] - 2026-11-27

### Added
- **Offline-First Sovereign WebApp Studio (`GET /`, `GET /app`, `aristotele app`):**
  - Clean responsive single-page interface with Obsidian & Honeycomb-Gold + Light theme toggle across 6 dedicated tabs: **Chat**, **Providers**, **Integrations**, **Connectors**, **Memory & Tools**, and **Settings & Audit**.
  - 1-click provider switching, Engram promotion, Markdown editor (`MEMORY.md`, `USER.md`, `SOUL.md`), interactive MCP tool runner, and `honest-auth` 4-rung capability selector.
- **OS-Agnostic 6-Tab ANSI TUI (`aristotele tui`):**
  - Safe-Rust interactive terminal UI (`Chat`, `Providers`, `Integrations`, `Connectors`, `Memory`, `Settings`) with `--tab <name>` and `--once` snapshot mode across macOS, Linux, and Windows terminals.
- **Persistent Connectors & Live Settings API:**
  - `connectors.json` in `$ARISTOTELE_HOME` / `~/.aristotele` seeded with curated `8b-is` & local defaults (`smart-tree`, `crabcc`, `smart-vault`, `ospop`, `rusty-nanokvm`, `substack-mcp`, `ollama-local`, `a6000-node`).
  - Live HTTP endpoints (`GET,POST /v1/settings`, `GET,POST /v1/connectors`, `/v1/connectors/toggle`, `/v1/connectors/test`, `/v1/connectors/delete`, `GET /v1/tools`, `POST /v1/tools/call`, and upgraded `GET,POST /v1/memory` full-doc save).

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
