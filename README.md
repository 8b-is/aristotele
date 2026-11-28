# Aristotele `v0.5.0` — Personal Sovereign OS-Agnostic AI Assistant

[![CI](https://github.com/8b-is/aristotele/actions/workflows/ci.yml/badge.svg)](https://github.com/8b-is/aristotele/actions/workflows/ci.yml)
[![Release](https://github.com/8b-is/aristotele/actions/workflows/release.yml/badge.svg)](https://github.com/8b-is/aristotele/releases/tag/v0.5.0)
[![Pages](https://img.shields.io/badge/Site-8b--is.github.io%2Faristotele-f3c247.svg)](https://8b-is.github.io/aristotele/)
[![License: Apache-2.0](https://img.shields.io/badge/License-Apache_2.0-3bd6c6.svg)](LICENSE)

**Website & One-Click Installers:** <https://8b-is.github.io/aristotele/>

**Aristotele** is a fast, private, **zero-`crates.io`-dependency** Rust 2024 AI assistant built for both everyday users (`aristotele app` Web Studio & `aristotele tui`) and bare-metal engineers (`#![no_std]`, `0 unsafe` in workspace crates, deterministic `SPHIST/1` audit logs, and [`8b-is/kolibry`](https://github.com/8b-is/kolibry) Metal/NEON acceleration).

---

## Key Capabilities

- **Friendly, Non-Technical-First Studio (`aristotele app`):**
  - Clean Hermes/Claude-inspired **Multi-Session Chat** sidebar (`+ New Chat`, search, pin, rename, delete, and automatic multi-turn history forwarding).
  - **6 Curated Themes:** `Midnight Honey`, `Daylight Paper`, `Nordic Frost`, `Matcha Sage`, `Sunset Ember`, and `High Contrast`.
  - **1-Click AI Setup:** **Auto-Detect Local AI** (Ollama, LM Studio, llama.cpp, vLLM, installed CLIs) or paste a cloud API key cleanly inside the **AI Models** tab (`0600` local storage — never leaked back in API responses).
  - **Dev Mode Toggle (Off by Default):** Keeps technical witness hashes, policy rules, and MCP runners tucked cleanly out of sight until enabled (`Dev Mode` or `ARISTOTELE_DEV=1`).
- **Complete Built-In Memory System (`MemPalace` + `Honcho`):**
  - **MemPalace (`palace.json`):** Organizes memories spatially by **Wings** (`personal`, `projects`, `ideas`, `people`, `knowledge`), **Rooms**, searchable **Drawers**, a **Temporal Knowledge Graph** (tracks active vs. outdated facts cleanly), **Cross-Wing Tunnels**, and **Agent Diary**.
  - **Honcho (`honcho.json`):** Dialectic user profile, customizable assistant tone, pinned **Peer Cards**, and transparent auto-learning during conversation (`"My name is..."`, `"I prefer..."`, `"Remember that..."`).
  - **Markdown & Ecosystem Memory:** `MEMORY.md`, `USER.md`, `SOUL.md`, `connectors.json`, `policy.json`, `skills/`, `.aye_consciousness.m8` (`smart-tree` / `smart-vault`), and persistent home-scoped `SPHIST/1` WAL (`sovereign.key` + `sessions/default.wal`).
- **23 Built-In Model Providers Across 4 Transports:**
  - **In-Process (Private Offline):** `kolibry` (`#![no_std]` ASM NEON/AVX + Metal/CUDA/PM4) & `O(1)` `EngramTable`
  - **Local / LAN HTTP:** `ollama`, `osaurus`, `lmstudio`, `llamacpp`, `vllm`, `a6000` (`a6000.8b.is`)
  - **Cloud HTTPS (OS `curl`):** `openai`, `anthropic` (`/v1/messages`), `gemini` (`:generateContent`), `openrouter`, `nous`, `deepseek`, `groq`, `xai`, `mistral`, `together`, `fireworks`, `github`
  - **CLI Subscription Bridges:** `cli:claude`, `cli:gemini`, `cli:codex`, `cli:ollama`
- **Drop-In Multi-Protocol Server (`127.0.0.1:1337`) & 22 Built-In MCP Tools:**
  - OpenAI (`/v1/chat/completions`, `/v1/models`), Anthropic (`/v1/messages`), MCP 2.0 (`POST /mcp` & `stdio`), Google A2A (`/.well-known/agent.json`, `/a2a`), Sessions (`/v1/sessions/*`), MemPalace (`/v1/palace/*`), Honcho (`/v1/honcho/*`), Providers (`/v1/providers/*`), Connectors (`/v1/connectors/*`), Settings (`/v1/settings`), Audit (`/v1/sphist`), and Instant Answers (`/v1/engram`).

---

## Installation

### macOS / Linux / WSL2 (One Command)

```sh
curl -fsSL https://raw.githubusercontent.com/8b-is/aristotele/main/scripts/install.sh | sh
```

### Windows (PowerShell)

```powershell
irm https://raw.githubusercontent.com/8b-is/aristotele/main/scripts/install.ps1 | iex
```

### Cargo (Any OS with Rust 1.85+ / Edition 2024)

```sh
cargo install --git https://github.com/8b-is/aristotele aristotele-cli
aristotele setup
```

### Build From Source

```sh
git clone https://github.com/8b-is/aristotele.git
cd aristotele
cargo build --release -p aristotele-cli
install -m 755 target/release/aristotele ~/.local/bin/aristotele   # or /usr/local/bin
```

*(Note: this workspace builds a `1.2 MiB` stripped binary on `macos/aarch64` and a `1.2 MiB` stripped static ELF on `aarch64-unknown-linux-musl`.)*

---

## Usage

### Everyday Quick Start

```sh
# 1. Launch the browser Web Studio (starts local daemon on 127.0.0.1:1337 and opens your browser)
aristotele app

# 2. Or launch the clean 6-tab terminal dashboard
aristotele tui

# 3. Quick single-shot ask or multi-turn persistent terminal chat
aristotele ask "hello"
aristotele chat
```

Once **Aristotele** is open:
- Click **+ New Chat** in the sidebar to start separate conversations.
- Say `"My name is Alex"` or `"Remember that I prefer concise bullet points"` to save automatically to **Honcho** & **MemPalace**.
- Open **AI Models -> Auto-Detect Local AI** to connect Ollama / LM Studio in one click, or paste an API key for Claude, OpenAI, Gemini, or OpenRouter.
- Click the color swatches in the top bar (or open **Settings**) to switch between all **6 themes**.

### Developer & Power-User CLI

```sh
# Bootstrap / inspect ~/.aristotele state, WAL signature health, providers, and 8b-is tools
aristotele setup
aristotele doctor
aristotele providers
aristotele ecosystem

# Manage classic MEMORY.md alongside MemPalace + Honcho
aristotele memory show
aristotele memory add --section Architecture "Prefer pack5 quantized layers"
aristotele memory search "pack5"

# Start headless server (Studio + OpenAI + Anthropic + MCP + A2A) without opening a browser tab
aristotele serve --bind 127.0.0.1:1337 --rung 3

# Run MCP stdio server or call an external MCP tool behind honest-auth witness checks
aristotele mcp
aristotele mcp-call --cmd st --arg --mcp --tool workspace_tree --json '{"path":"."}' --rung 2

# Cryptographic WAL verification, HIVE-RL Skill/OSPOP export, self-test, and benchmark
aristotele audit
aristotele hive-rl --skill architecture-probe
aristotele verify
aristotele bench
```

### Environment Variables

| Variable | Purpose |
|---|---|
| `ARISTOTELE_HOME` | Override state directory (defaults to `~/.aristotele` / `%USERPROFILE%\.aristotele`) |
| `ARISTOTELE_KEY` | Override `<home>/sovereign.key` with an explicit passphrase for `SPHIST/1` WAL signing |
| `ARISTOTELE_PROVIDER` | Override primary provider preset (`ollama`, `anthropic`, `openai`, `cli:claude`, ...) or URL |
| `ARISTOTELE_MODEL` | Override default model ID |
| `ARISTOTELE_DEV=1` | Include provider, band, worker, latency, and witness seal footers in `ask` / `chat` CLI output |

---

## Workspace Crates

| Crate | `#![no_std]` | External `crates.io` Deps | Responsibility |
|---|---|---|---|
| [`aristotele-spherepop`](crates/aristotele-spherepop/src/lib.rs) | Core + optional `std` WAL | `0` | Reference BLAKE3-256 (single-block fast path & compile-time schedule), `0x62` 64-byte seals, `honest-auth` Rung 0–3, `SPHIST/1` WAL |
| [`aristotele-beehive`](crates/aristotele-beehive/src/lib.rs) | Core + optional `std` store | `0` | `F_TOSS` 9-step scheduler, `EngramTable` (`O(1)` canonical `pack5`), MEM\|8 Sinkhorn router, sensitivity gate |
| [`aristotele-hiverl`](crates/aristotele-hiverl/src/lib.rs) | Core + optional `std` I/O | `0` | `Originist` (`g=0`) gate, `T_crit` compaction, `SKILL.md` + `OSPOP1` `.ospop` + ShareGPT `trajectories.jsonl` |
| [`aristotele-engine`](crates/aristotele-engine/src/lib.rs) | `std` | `0` | Cross-OS `ReadAt`, GGUF/Safetensors inspection, `8b-is/kolibry` CPU ASM + Metal/CUDA/PM4 `pack5` |
| [`aristotele-ayefire`](crates/aristotele-ayefire/src/lib.rs) | `std` | `0` | Multi-session `SessionStore`, native `MemPalace` + `HonchoStore`, 23-provider router, MCP 2.0, HTTP server & WebApp |
| [`aristotele-cli`](crates/aristotele-cli/src/main.rs) | `std` | `0` | CLI, 6-tab ANSI TUI, WebApp launcher, `setup`, `doctor`, `audit`, `hive-rl`, `verify`, `bench` |

---

## Observed `v0.5.0` Performance Benchmarks (`macos/aarch64`, Apple M1 Max)

Measured directly via `aristotele bench` (`aarch64-neon-4row-sdot`, `apple-metal-lut-1cb`):

- **`0x62` Wire Seals (`BeehiveLitanyFrame64`):** `50,000` frames in `4.02 ms` (**12,433,172 frames/s**) — `+51%` vs `v0.4.0`
- **`O(1)` Engram Lookup (`pack5` verified):** `20,000/20,000` hits at **0.230 µs/lookup** — `20%` faster than `v0.4.0`
- **`F_TOSS` 9-step Coordinator + `SPHIST/1` Commit:** `1,000` rounds at **2.53 µs/deliberation** — `24%` faster than `v0.4.0`
- **`Kolibry` `1024x4096` Ternary / `ospop` `pack5`:** `820 KiB` `pack5` | CPU 2-bit: `126.7 µs` | CPU `pack5`: `517.1 µs` | Metal GPU `pack5`: `3523.833 µs` | `max_err = 0.00000`

---

## Cross-Platform Verification Matrix

```sh
grep -rn '\bunsafe\b' crates/
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
RUSTFLAGS="" cargo check --target aarch64-unknown-none -p aristotele-spherepop -p aristotele-beehive -p aristotele-hiverl --no-default-features
RUSTFLAGS="" cargo check --target aarch64-unknown-linux-musl --workspace
RUSTFLAGS="" cargo check --target x86_64-apple-darwin --workspace
```

See [CONTRIBUTING.md](CONTRIBUTING.md) to get involved and [CHANGELOG.md](CHANGELOG.md) for release notes.
