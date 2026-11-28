# Aristotele `v0.7.0` — Personal Sovereign, Maple 20B-A1B & Firebase Hybrid AI Studio

[![CI](https://github.com/8b-is/aristotele/actions/workflows/ci.yml/badge.svg)](https://github.com/8b-is/aristotele/actions/workflows/ci.yml)
[![Release](https://github.com/8b-is/aristotele/actions/workflows/release.yml/badge.svg)](https://github.com/8b-is/aristotele/releases/tag/v0.7.0)
[![Pages](https://img.shields.io/badge/Site-8b--is.github.io%2Faristotele-f3c247.svg)](https://8b-is.github.io/aristotele/)
[![Live Studio](https://img.shields.io/badge/Live_Hybrid_Studio-Try_Online-3bd6c6.svg)](https://8b-is.github.io/aristotele/studio.html)
[![Security](https://img.shields.io/badge/Security-SEC--01_to_SEC--07_Audited-3bd6c6.svg)](SECURITY.md)
[![License: Apache-2.0](https://img.shields.io/badge/License-Apache_2.0-3bd6c6.svg)](LICENSE)

**Live Hybrid Studio (No Install Needed):** <https://8b-is.github.io/aristotele/studio.html>  
**Website & One-Click Installers:** <https://8b-is.github.io/aristotele/>  
**Security Audit (`SEC-01` – `SEC-07`):** [`SECURITY.md`](SECURITY.md) · **Devpost Kit:** [`docs/DEVPOST_SUBMISSION.md`](docs/DEVPOST_SUBMISSION.md) · **Firebase App:** [`firebase-app/`](firebase-app/)

**Aristotele** is a fast, private, **zero-`crates.io`-dependency** Rust 2024 AI assistant built for both everyday users (**Live Hybrid Studio**, `aristotele app`, `aristotele tui`) and bare-metal engineers (`#![no_std]`, `0 unsafe` in workspace crates, deterministic `SPHIST/1` audit logs, and [`8b-is/kolibry`](https://github.com/8b-is/kolibry) Metal/NEON acceleration). **New in `v0.7.0`:** **Maple 20B-A1B Ternary MoE** (`ggml-org/llama.cpp#27000`: `24` layers, `256` experts / `8` active, `3:1` SWA-512, `TQ1_0`/`TQ2_0`/`pack5` codecs), a **Full Security Hardening Audit ([`SECURITY.md`](SECURITY.md))**, and **Studio `Cmd+K` Command Palette + Code Copy + `.md` Export** on top of official **Firebase AI Logic Hybrid Inference** (`firebase@13.4.0`).

---

## Key Capabilities

- **Maple 20B-A1B Ternary MoE (`ggml-org/llama.cpp#27000`):**
  - Pure-Rust `#![no_std]`-aligned [`maple.rs`](crates/aristotele-engine/src/maple.rs) supporting DeepGrove's `MapleForCausalLM` (`24` layers = `18` SWA-512 + `6` Global attention `3:1`, `256` experts / `8` active = `96.875%` sparsity, `7.0` clamped SwiGLU).
  - Native **`GGML_TYPE_TQ1_0`** (`54` B / `256` trits, `1.6875 bpw`) and **`GGML_TYPE_TQ2_0`** (`66` B / `256` trits, `2.0625 bpw`) codecs, zero-copy GGUF ternary tensor inspection (`ospop_inspect`), `maple_moe_eval` MCP tool, `"maple"` OpenAI preset (`127.0.0.1:8080/v1`), and interactive **Run Local Maple MoE Benchmark** (`POST /v1/maple/bench`) inside **AI Models**.
- **Security Hardened (`v0.7.0` Audit — [`SECURITY.md`](SECURITY.md)):**
  - **`SEC-01` – `SEC-07` Verified:** Anti-DNS-rebinding loopback `Host` checks, `Sec-Fetch-Site` + validated loopback CORS + per-session `X-Aristotele-Token` CSRF protection, strict HTML Content-Security-Policy, zero dynamic DOM XSS handlers + `safeImageUrl()`, secretless `0600` temp `--config` `curl` invocation, allowlisted `cli:` bridges, bounded TCP concurrency (`64`), symlink-skipping jailed workspace tools, `/dev/urandom` entropy seeding for new `sovereign.key` files, and `0600` atomic storage writes (`write_private_atomic`).
- **Official Firebase AI Logic Hybrid Inference (`#BuildHybridAI` 2026):**
  - **4-Tier Hybrid Routing:** Sub-microsecond `O(1)` Instant `Engram` (with 1-click **Pin / Unpin**) -> Chrome **Gemini Nano** on-device (`InferenceMode.PREFER_ON_DEVICE` / `ONLY_ON_DEVICE`) -> Cloud **Gemini 2.5 Flash / Pro** (`GoogleAIBackend` or `AgentPlatformBackend`, streaming `generateContentStream`) -> Local Sovereign Rust / Maple / Ollama / LM Studio daemon.
  - **Transparent Privacy & Multimodal UX:** Real-time **Hybrid Privacy Meter** (`% On-Device / Sovereign`), explicit `On-Device Gemini Nano` vs. `Cloud Gemini` attribution badges via `response.inferenceSource`, drag/attach multimodal images (`inlineData`), and optional Firebase **App Check** (`ReCaptchaEnterpriseProvider`).
  - **Two Zero-Friction Modes:** Open the **Live Hybrid Studio** directly in any browser (`studio.html` / `firebase-app/`) with `localStorage` persistence, or run `aristotele app` locally to unlock filesystem `MemPalace`, `SPHIST/1` audit proofs, `23` MCP tools, and native GPU kernels.
- **Polished, Non-Technical-First Studio (`aristotele app`):**
  - **Hermes/Claude-Style Multi-Session Chat** sidebar (`+ New Chat`, search, pin, rename, delete, `.md` export), **`Cmd+K` / `Ctrl+K` Command Palette**, 1-click **Copy** buttons on Markdown code blocks, auto-growing composer, and crisp inline SVG iconography.
  - **6 Curated Themes:** `Midnight Honey`, `Daylight Paper`, `Nordic Frost`, `Matcha Sage`, `Sunset Ember`, and `High Contrast`.
  - **1-Click AI Setup:** **Auto-Detect Local AI** (Ollama, LM Studio, llama.cpp / Maple, vLLM, installed CLIs), paste your Firebase web config JSON to test hybrid routing, or attach cloud API keys cleanly (`0600` atomic storage — never echoed back).
  - **Dev Mode Toggle (Off by Default):** Keeps technical witness hashes, policy rules, and MCP runners tucked cleanly out of sight until enabled (`Dev Mode` or `ARISTOTELE_DEV=1`).
- **Complete Built-In Memory System (`MemPalace` + `Honcho`):**
  - **MemPalace (`palace.json`):** Organizes memories spatially by **Wings** (`personal`, `projects`, `ideas`, `people`, `knowledge`), **Rooms**, searchable **Drawers**, a **Temporal Knowledge Graph** (tracks active vs. outdated facts cleanly), **Cross-Wing Tunnels**, and **Agent Diary**.
  - **Honcho (`honcho.json`):** Dialectic user profile, customizable assistant tone, pinned **Peer Cards**, and transparent auto-learning during conversation (`"My name is..."`, `"I prefer..."`, `"Remember that..."`). Grounded into Firebase Hybrid prompts via `POST /v1/memory/context`.
  - **Markdown & Ecosystem Memory:** `MEMORY.md`, `USER.md`, `SOUL.md`, `connectors.json`, `policy.json`, `skills/`, `.aye_consciousness.m8` (`smart-tree` / `smart-vault`), and persistent home-scoped `SPHIST/1` WAL (`sovereign.key` + `sessions/default.wal`).
- **24 Built-In Model Providers + Firebase AI Logic Across 5 Transports:**
  - **Hybrid Web SDK (`firebase@13.4.0`):** Chrome `Gemini Nano` (`InferenceMode.PREFER_ON_DEVICE`) <-> `GoogleAIBackend` / `AgentPlatformBackend` (`gemini-2.5-flash` / `gemini-2.5-pro`)
  - **In-Process (Private Offline):** `kolibry` (`#![no_std]` ASM NEON/AVX + Metal/CUDA/PM4 + Maple `TQ1_0`/`TQ2_0` codecs) & `O(1)` `EngramTable`
  - **Local / LAN HTTP:** `ollama`, `osaurus`, `lmstudio`, `llamacpp`, `maple` (Maple 20B-A1B MoE), `vllm`, `a6000` (`a6000.8b.is`)
  - **Cloud HTTPS (`0600` curl config):** `openai`, `anthropic` (`/v1/messages`), `gemini` (`:generateContent`), `openrouter`, `nous`, `deepseek`, `groq`, `xai`, `mistral`, `together`, `fireworks`, `github`
  - **Allowlisted CLI Bridges:** `cli:claude`, `cli:gemini`, `cli:codex`, `cli:ollama`
- **Drop-In Hardened Server (`127.0.0.1:1337`) & 23 Built-In MCP Tools:**
  - OpenAI (`/v1/chat/completions`, `/v1/models`), Anthropic (`/v1/messages`), MCP 2.0 (`POST /mcp` & `stdio`, including `maple_moe_eval`), Google A2A (`/.well-known/agent.json`, `/a2a`), Maple MoE (`/v1/maple/bench`), Sessions (`/v1/sessions/*`, `/v1/sessions/record`), Firebase Hybrid (`/v1/firebase`, `/v1/memory/context`), MemPalace (`/v1/palace/*`), Honcho (`/v1/honcho/*`), Providers (`/v1/providers/*`), Connectors (`/v1/connectors/*`), Settings (`/v1/settings`), Audit (`/v1/sphist`), and Instant Answers (`/v1/engram`, `/v1/engram/delete`).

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

*(Note: `v0.7.0` builds a `1.34 MiB` (`1,399,952` B) stripped binary on `macos/aarch64` and a `1.38 MiB` (`1,443,056` B) stripped static ELF on `aarch64-unknown-linux-musl`.)*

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
| [`aristotele-engine`](crates/aristotele-engine/src/lib.rs) | `std` | `0` | Cross-OS `ReadAt`, GGUF (`TQ1_0`/`TQ2_0`) & Safetensors inspection, Maple 20B-A1B MoE (`maple.rs`), `8b-is/kolibry` CPU ASM + Metal/CUDA/PM4 `pack5`, cached `HardwareProfile` |
| [`aristotele-ayefire`](crates/aristotele-ayefire/src/lib.rs) | `std` | `0` | Multi-session `SessionStore`, native `MemPalace` + `HonchoStore`, 24-provider router, MCP 2.0 (`23` tools), hardened HTTP daemon (`SEC-01`–`SEC-07`) & XSS-free WebApp |
| [`aristotele-cli`](crates/aristotele-cli/src/main.rs) | `std` | `0` | CLI, 6-tab ANSI TUI, WebApp launcher, `setup`, `doctor`, `audit`, `hive-rl`, `verify`, `bench` |

---

## Observed `v0.7.0` Verification & Benchmarks (`macos/aarch64`, Apple M1 Max)

Measured directly via `aristotele verify` and `aristotele bench` (`aarch64-neon-4row-sdot`, `apple-metal-lut-1cb`):

- **`0x62` Wire Seals (`BeehiveLitanyFrame64`):** `50,000` frames in `4.30 ms` (**11,625,541 frames/s**)
- **`O(1)` Engram Lookup (`pack5` verified):** `20,000/20,000` hits at **0.258 µs/lookup**
- **`F_TOSS` 9-step Coordinator + `SPHIST/1` Commit:** `1,000` rounds at **3.19 µs/deliberation** (`events=3000`)
- **`Kolibry` `1024x4096` Ternary / `ospop` `pack5`:** `820 KiB` `pack5` | CPU 2-bit: `150.4 µs` | CPU `pack5`: `608.5 µs` | Metal GPU `pack5`: `2686.583 µs` | `max_err = 0.00000`
- **Maple 20B-A1B Ternary MoE (`8/256` Experts, `SWA-512` `3:1`):** `820 KiB` `pack5` vs `864 KiB` `TQ1_0` vs `1056 KiB` `TQ2_0` vs `8192 KiB` `FP16` | CPU `pack5`: `910.2 µs` | CPU 2-bit: `163.1 µs` | `max_err = 0.00000`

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

## Website, WebMCP, LAN & Hugging Face Catalog (`v0.7.0`)

- **Website & Discovery (`aristotele.vaked.dev`):** [docs/index.html](docs/index.html), [docs/studio.html](docs/studio.html), [docs/manifest.webmanifest](docs/manifest.webmanifest), icon pack (`docs/icons/`), [`llms.txt`](docs/llms.txt), [`llms-full.txt`](docs/llms-full.txt), [`robots.txt`](docs/robots.txt), [`sitemap.xml`](docs/sitemap.xml), and `.well-known/{agent.json,mcp.json,ai-plugin.json,security.txt}`.
- **Firebase AI Logic Upgrades:** Supports `GoogleAIBackend` & canonical `AgentPlatformBackend` (`agent_platform`), full multimodal inputs (`Image/PDF/Audio/Video`), Google Search Grounding (`googleSearch`), and browser WebMCP function calling (`window.AristoteleWebMCP` / `navigator.modelContext`).
- **6 Built-In Skills & LAN/Offline Wizard:** Exposed via `GET /v1/skills` & Studio **Apps / Models** tabs (`--local-only`, Ollama, vLLM, LM Studio, `llama.cpp` Maple 20B-A1B, MLX-QUANT).
- **18 `8b-is` Integrations & 13 HF Models:** Exposed via `GET /v1/ecosystem` and `GET /v1/models/catalog` (`eightb`, `PeetPedro`, `deepgrove`).
- **Human Setup Guide:** Follow [docs/HUMAN_SETUP_TODO.md](docs/HUMAN_SETUP_TODO.md) for Firebase Console, App Check, Cloudflare CNAME, Chrome Nano flags, and LAN setup.

See [CONTRIBUTING.md](CONTRIBUTING.md) to get involved and [CHANGELOG.md](CHANGELOG.md) for release notes.
