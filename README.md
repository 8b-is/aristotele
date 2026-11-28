# Aristotele `v0.4.0` — Sovereign OS-Agnostic BeeHive AI Assistant

[![CI](https://github.com/8b-is/aristotele/actions/workflows/ci.yml/badge.svg)](https://github.com/8b-is/aristotele/actions/workflows/ci.yml)
[![Release](https://github.com/8b-is/aristotele/actions/workflows/release.yml/badge.svg)](https://github.com/8b-is/aristotele/actions/workflows/release.yml)
[![License: Apache-2.0](https://img.shields.io/badge/License-Apache_2.0-f5c542.svg)](LICENSE)

**Landing Page:** <https://8b-is.github.io/aristotele/>

Aristotele is a **zero-`crates.io`-dependency, `0 unsafe` (in `aristotele/crates`), OS-agnostic** Rust 2024 personal sovereign AI assistant uniting:

1. **Easy One-Command Install (`macOS` / `Linux` / `Windows` / `Cargo` / `#![no_std]`):** Self-contained binary (~1.1 MiB on `macos/aarch64`) backed by pinned Git integration with [`8b-is/kolibry`](https://github.com/8b-is/kolibry).
2. **Hermes-Style Multi-Session Studio WebApp (`aristotele app`) & 6-Tab TUI (`aristotele tui`):** Approachable non-technical-first interface with persistent multi-session chat sidebar, **6 curated themes** (`Midnight Honey`, `Daylight Paper`, `Nordic Frost`, `Matcha Sage`, `Sunset Ember`, `High Contrast`), 1-click **Auto-Detect Local AI**, inline API key saving, and an optional **Dev Mode** toggle for witness telemetry.
3. **Built-In MemPalace + Honcho Complete Memory System:**
   - **MemPalace (`palace.json`):** Organize notes cleanly into **Wings**, **Rooms**, searchable **Drawers**, a **Temporal Knowledge Graph** (tracks facts & marks outdated ones cleanly), **Cross-Wing Tunnels**, and **Agent Diary**.
   - **Honcho (`honcho.json`):** Dialectic user model, customizable tone, pinned peer cards, and transparent auto-learning during conversation.
   - **Classic Markdown Memory & Safety Policy:** `MEMORY.md`, `USER.md`, `SOUL.md`, `config.json` (`0600`), `policy.json`, `connectors.json`, `sessions/`, `skills/`, and `.aye_consciousness.m8`.
4. **23 Built-In Model Providers Across 4 Transports (with Multi-Turn History):**
   - **In-Process:** `kolibry` (`#![no_std]` ASM NEON/AVX + Metal/CUDA/PM4) & `O(1)` `EngramTable`
   - **Local / LAN HTTP:** `ollama`, `osaurus`, `lmstudio`, `llamacpp`, `vllm`, `a6000` (`a6000.8b.is`)
   - **Cloud HTTPS (OS `curl`):** `openai`, `anthropic` (`/v1/messages`), `gemini` (`:generateContent`), `openrouter`, `nous`, `deepseek`, `groq`, `xai`, `mistral`, `together`, `fireworks`, `github`
   - **Subscription CLI Bridges (Zero Per-Token API Billing):** `cli:claude`, `cli:gemini`, `cli:codex`, `cli:ollama`
   - Inline key entry + automatic fallback chains + any custom `http(s)://...` endpoint.
5. **Multi-Protocol Server (`127.0.0.1:1337`) & Bidirectional MCP 2.0:**
   - `GET /` & `GET /app` (WebApp Studio), `/v1/sessions/*` (Hermes-style multi-session chat), `/v1/palace/*` (MemPalace CRUD, search, KG timeline, tunnels, diary), `/v1/honcho/*` (Honcho user model & peer cards), `POST /v1/providers/{key,auto-detect}`, `POST /v1/chat/completions` (OpenAI JSON + SSE), `POST /v1/messages` (Anthropic Messages API), `POST /mcp` & `stdio` (MCP 2.0), `GET /.well-known/agent.json` & `POST /a2a` (Google A2A), `POST /v1/webhook`, `GET,POST /v1/settings`, `GET,POST /v1/connectors/{,toggle,test,delete}`, `GET /v1/tools`, `POST /v1/tools/call`, `GET /v1/providers`, `GET /v1/ecosystem`, `GET,POST /v1/memory`, `GET /v1/sphist`, `GET,POST /v1/engram`.
6. **Wired `8b-is` Sovereign Ecosystem (`aristotele ecosystem`):**
   - Live probing and wiring for `kolibry`, `omnispherepop`, `smart-tree`, `smart-vault`, `crabcc`, `MLX-QUANT`, `spherepop-kernel`, `wupz`, `kompress-ultra`, `RustyNanoKVM`, `substack-mcp-rs`, `colibri` / `ayeos`, `rustybox`, and `zeno`.

## One-Command Installation

**macOS / Linux / WSL2:**

```sh
curl -fsSL https://raw.githubusercontent.com/8b-is/aristotele/main/scripts/install.sh | sh
```

**Windows (PowerShell):**

```powershell
irm https://raw.githubusercontent.com/8b-is/aristotele/main/scripts/install.ps1 | iex
```

**Cargo (Any OS with Rust 1.85+ / Edition 2024):**

```sh
cargo install --git https://github.com/8b-is/aristotele aristotele-cli
aristotele setup
```

## Quick Start

```sh
# Bootstrap ~/.aristotele memory, config, policy, and .aye_consciousness.m8
aristotele setup

# Inspect hardware, WAL integrity, available providers, and 8b-is CLI binaries
aristotele doctor
aristotele providers
aristotele ecosystem

# Manage default persistent memory
aristotele memory add --section Architecture "Use kolibry pack5 on resilient layers"
aristotele memory search "pack5"
aristotele memory show

# Single-shot or persistent REPL with monotonic multi-session SPHIST/1 WAL resume
aristotele ask "inspect workspace architecture"
aristotele chat

# Audit causal SPHIST/1 WAL & synthesize Originist g=0 HIVE-RL outputs (SKILL.md + .ospop + trajectories.jsonl)
aristotele audit
aristotele hive-rl --skill architecture-probe

# Start Sovereign Studio WebApp & open browser (Chat, Providers, Connectors, Memory, Settings)
aristotele app --bind 127.0.0.1:1337 --rung 3

# Or launch the OS-agnostic 6-tab ANSI TUI in any terminal
aristotele tui

# Headless server only (Studio + OpenAI + Anthropic + MCP + A2A + Webhook)
aristotele serve --bind 127.0.0.1:1337 --rung 3
```

## Workspace Crates

| Crate | `#![no_std]` | External `crates.io` Deps | Responsibility |
|---|---|---|---|
| [`aristotele-spherepop`](crates/aristotele-spherepop/src/lib.rs) | Core + optional `std` WAL | `0` | BLAKE3-256, `0x62` 64-byte seals, `honest-auth` Rung 0–3, `SPHIST/1` replay, hydration & WAL |
| [`aristotele-beehive`](crates/aristotele-beehive/src/lib.rs) | Core + optional `std` store | `0` | `F_TOSS` 9-step scheduler, `EngramTable` (`pack5`), MEM\|8 Sinkhorn router, sensitivity gate |
| [`aristotele-hiverl`](crates/aristotele-hiverl/src/lib.rs) | Core + optional `std` I/O | `0` | `Originist` (`g=0`) gate, `T_crit` compaction, `SKILL.md` + `OSPOP1` `.ospop` + ShareGPT `trajectories.jsonl` |
| [`aristotele-engine`](crates/aristotele-engine/src/lib.rs) | `std` | `0` | Cross-OS `ReadAt`, GGUF/Safetensors inspection, `8b-is/kolibry` CPU ASM + Metal/PM4 `pack5` |
| [`aristotele-ayefire`](crates/aristotele-ayefire/src/lib.rs) | `std` | `0` | 23-provider router, `MemoryStore`, `PolicyConfig`, `8b-is` ecosystem probe, multi-protocol server & MCP 2.0 |
| [`aristotele-cli`](crates/aristotele-cli/src/main.rs) | `std` | `0` | Unified CLI (`setup`, `doctor`, `providers`, `ecosystem`, `memory`, `ask`, `chat`, `serve`, `mcp`, `mcp-call`, `audit`, `hive-rl`, `verify`, `bench`) |

## Cross-Platform Verification Matrix

```sh
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
RUSTFLAGS="" cargo check --target aarch64-unknown-none -p aristotele-spherepop -p aristotele-beehive -p aristotele-hiverl --no-default-features
RUSTFLAGS="" cargo check --target aarch64-unknown-linux-musl --workspace
RUSTFLAGS="" cargo check --target x86_64-apple-darwin --workspace
```

## Observed `v0.2.0` Release Benchmark (`macos/aarch64`, Apple M1 Max)

Measured directly via `aristotele bench` (`aarch64-neon-4row-sdot`, `apple-metal-lut-1cb`):

- **`0x62` Wire Seals (`BeehiveLitanyFrame64`):** `50,000` frames in `6.49 ms` (**7,708,169 frames/s**)
- **`O(1)` Engram Lookup (`pack5` verified):** `20,000/20,000` hits at **0.314 µs/lookup**
- **`F_TOSS` 9-step Coordinator + `SPHIST/1` Commit:** `1,000` rounds at **3.33 µs/deliberation**
- **`Kolibry` `1024x4096` Ternary / `ospop` `pack5`:** `820 KiB` `pack5` | CPU 2-bit: `128.6 µs` | CPU `pack5`: `560.2 µs` | Metal GPU `pack5`: `3173.125 µs` | `max_err = 0.00000`
