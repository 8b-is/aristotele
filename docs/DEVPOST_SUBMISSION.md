# Devpost Submission Kit — #BuildHybridAI 2026

> Ready-to-paste Devpost copy, architecture overview, judging-criteria alignment, and 2-minute demo script for **Aristotele `v0.7.0` — Hybrid AI Studio**.

---

## Project Details

- **Project Name:** Aristotele Hybrid AI Studio
- **Tagline (Short Description):** Sovereign personal AI studio unifying Firebase AI Logic hybrid Gemini Nano + Cloud routing with Maple 20B-A1B ternary MoE, `SEC-01`–`SEC-07` hardening, and zero-dep Rust memory.
- **Hackathon:** `#BuildHybridAI` 2026 (Google / Firebase AI Logic)
- **Live Hosted Studio Demo:** <https://8b-is.github.io/aristotele/studio.html>
- **Project Website & Installers:** <https://8b-is.github.io/aristotele/>
- **Source Repository:** <https://github.com/8b-is/aristotele>
- **Turnkey Firebase Hosting App:** [`firebase-app/`](../firebase-app/) (`src/hybrid-router.js` + `firebase.json` + `public/index.html`)

---

## Inspiration

AI assistants today force an uncomfortable trade-off:
1. **Cloud-only apps** leak private personal notes, local files, and everyday prompts to remote servers and fail whenever Wi-Fi drops.
2. **Local-only tools** require terminal wizardry, struggle on complex multimodal reasoning, and rarely ship a warm UI anyone outside systems engineering wants to use.

We built **Aristotele `v0.7.0`** to erase that boundary: **on-device first when private or offline, seamless cloud Gemini escalation when complexity or scale demands it — inside one calm, security-hardened multi-session studio with unified long-term memory and local Maple 20B-A1B ternary MoE support.**

---

## What It Does

**Aristotele** combines the official **Firebase AI Logic Hybrid Inference Web SDK (`firebase@13.4.0`)** with a **`0`-dependency, `0 unsafe` Rust 2024 sovereign runtime** (`1.34 MiB` macOS arm64 / `1.38 MiB` Linux musl binary):

- **4-Tier Hybrid Inference Pipeline:**
  1. **Instant `EngramTable` (`O(1)`):** Pinned repeatable Q&A resolves locally in sub-microsecond time without waking any model (with 1-click **Pin / Unpin** right in the UI).
  2. **In-Browser On-Device (`InferenceMode.PREFER_ON_DEVICE` / `ONLY_ON_DEVICE`):** Runs Chrome's built-in **Gemini Nano** locally via `getGenerativeModel(ai, { mode, inCloudParams: { model: "gemini-2.5-flash" }, onDeviceParams })`, preserving data privacy and working offline.
  3. **Seamless Cloud Escalation (`GoogleAIBackend` & `AgentPlatformBackend`):** Automatically falls back or escalates on-demand (`PREFER_IN_CLOUD`, or overflow from `PREFER_ON_DEVICE`) to **Gemini 2.5 Flash / Pro** with live token streaming (`generateContentStream`) and transparent **`On-Device Gemini Nano` vs `Cloud Gemini`** attribution (`response.inferenceSource`).
  4. **Local Sovereign Daemon (`aristotele app`):** Upgrades the exact same Studio with **Maple 20B-A1B Ternary MoE** (`llama.cpp#27000`, `TQ1_0`/`TQ2_0`/`pack5`), Ollama/LM Studio auto-detect, `kolibry` NEON/Metal inference, `23` capability-gated MCP tools, `SEC-01`–`SEC-07` security hardening, and persistent cryptographic `SPHIST/1` logs (`0x62` BLAKE3 seals).
- **Unified Persistent Memory Grounded Into Hybrid Prompts (`MemPalace` + `Honcho`):**
  - **MemPalace:** Organizes memories into **Wings**, **Rooms**, searchable **Drawers**, a **Temporal Knowledge Graph**, and **Tunnels**.
  - **Honcho:** Builds a living user profile & tone model via natural auto-learning (`"My name is..."`, `"I prefer..."`, `"Remember that..."`).
  - Before calling Firebase AI Logic, the Studio queries `/v1/memory/context` (or standalone `localStorage` memory) and injects only relevant grounded personal context into `systemInstruction`.
- **Multimodal + Grounding + WebMCP:**
  - Attach **Images, PDFs, Audio, or Video** directly in chat (`{ inlineData: { data, mimeType } }`) for multimodal Firebase hybrid turns.
  - Optional **Google Search Grounding** (`{ googleSearch: {} }`) with live source citations, plus **WebMCP (`window.AristoteleWebMCP` / `navigator.modelContext`)** function calling and **6 one-click Skills** (`GET /v1/skills`).
- **LAN / Offline & Sovereign `8b-is` + Hugging Face Integration:**
  - Connects air-gapped `--local-only` mode, `llama.cpp` Maple 20B-A1B, Ollama, vLLM, `8b-is/MLX-QUANT`, `8b-is/omnispherepop`, and 13 live-verified `eightb` / `PeetPedro` / `deepgrove` Hugging Face models (`GET /v1/models/catalog`), plus complete website discovery at [`aristotele.vaked.dev`](https://aristotele.vaked.dev) (`llms.txt`, `.well-known/mcp.json`, `.well-known/agent.json`).
- **Enterprise-Ready App Check Support:**
  - Built-in optional Firebase App Check (`initializeAppCheck` + `ReCaptchaEnterpriseProvider`) and localhost debug token support (`self.FIREBASE_APPCHECK_DEBUG_TOKEN = true`).

---

## Architecture

```mermaid
flowchart LR
    U[User Prompt + Optional Image] --> E{Pinned Instant Engram?}
    E -- Hit --> ER[Sub-microsecond Local Reply]
    E -- Miss --> M[Grounding Context: MemPalace + Honcho]
    M --> R{Hybrid Mode Selector}
    R -- PREFER_ON_DEVICE / ONLY_ON_DEVICE --> NANO[Chrome Gemini Nano On-Device]
    NANO -- Available --> TAG1[Badge: ON_DEVICE]
    NANO -- Fallback when PREFER_ON_DEVICE --> CLOUD[Firebase AI Logic Cloud: Gemini 2.5 Flash/Pro]
    R -- PREFER_IN_CLOUD --> CLOUD
    R -- Local Sovereign --> RUST[aristotele Daemon: kolibry / Ollama / 24 Presets]
    CLOUD --> TAG2[Badge: IN_CLOUD]
    TAG1 --> TEL[Live Privacy Meter + SPHIST/1 Audit Log]
    TAG2 --> TEL
    RUST --> TEL
```

---

## Alignment With #BuildHybridAI Judging Criteria

### 1. Technological Implementation
- Uses official **`firebasejs/13.4.0`** (`initializeApp`, `getAI`, `getGenerativeModel`, `GoogleAIBackend`, `AgentPlatformBackend`, `InferenceMode`, `generateContentStream`, `inferenceSource`, `initializeAppCheck`, `ReCaptchaEnterpriseProvider`) in both the embedded Studio (`crates/aristotele-ayefire/src/webapp.rs`) and standalone [`firebase-app/src/hybrid-router.js`](../firebase-app/src/hybrid-router.js).
- Supports **Multimodal `inlineData` parts (Image, PDF, Audio, Video)**, **Google Search Grounding**, and **WebMCP** tool calling alongside text prompts.
- Powered by a **`0`-`crates.io`-dependency, `0 unsafe` Rust 2024 workspace** across `#![no_std]` bare-metal cores (`aristotele-spherepop`, `aristotele-beehive`, `aristotele-hiverl`) and native cross-platform daemon/CLI (`aristotele-engine`, `aristotele-ayefire`, `aristotele-cli`).
- Exposes real HTTP observability (`GET/POST /v1/firebase`, `GET /v1/models/catalog`, `GET /v1/skills`, `GET /.well-known/mcp.json`, `POST /v1/maple/bench`, `POST /v1/sessions/record`, `POST /v1/memory/context`, `POST /v1/engram/delete`) tracking `on_device_turns`, `cloud_turns`, `engram_turns`, `local_turns`, and live `privacy_pct`.

### 2. Design
- Built to pass the non-technical barrier: crisp inline **SVG iconography**, **6 curated color themes** (`Midnight Honey`, `Daylight Paper`, `Nordic Frost`, `Matcha Sage`, `Sunset Ember`, `High Contrast`), Hermes-style searchable/pinnable multi-session chat, and **Dev Mode hidden by default**.
- Top-bar **Live Hybrid Privacy Pill** (`Hybrid · 100% On-Device`) gives instant visual assurance of where data ran.
- **Dual-Mode Zero-Friction UX:** Judges can test the exact Studio **instantly in the browser** via GitHub Pages (`studio.html`) with `localStorage` fallback, or run **`aristotele app`** locally for the full Rust + MCP + MemPalace stack.

### 3. Potential Impact
- Lets privacy-sensitive professionals, researchers, students, and everyday users keep personal memories and routine questions **on-device (0 cloud cost, works offline)** while retaining one-click cloud escalation to **Gemini 2.5 Flash / Pro** when deep reasoning or multimodal cloud capacity is required.
- OS-agnostic installation (`curl | sh` on macOS/Linux/WSL2, `irm | iex` on Windows, Firebase Hosting for zero-install Web).

### 4. Quality of the Idea
- Instead of building yet another thin Firebase AI wrapper, Aristotele solves **both halves of Hybrid AI**:
  - **Smart Routing (`InferenceMode` + `Engram` + Local Rust/Ollama)** minimizes latency and API cost.
  - **Portable Personal Memory (`MemPalace` + `Honcho` + `SPHIST/1`)** ensures users own their context forever rather than locking their history inside a single vendor.

---

## 2-Minute Demo Script (Video Walkthrough)

1. **0:00 – 0:20 | Instant Live Studio & Theme Polish:**
   - Open <https://8b-is.github.io/aristotele/studio.html> (or run `aristotele app`).
   - Show clean Hermes-style multi-session sidebar, inline SVG workspace UI, and switch between `Midnight Honey` and `Daylight Paper` themes.
2. **0:20 – 0:50 | Firebase AI Logic Setup & Test Hybrid Route:**
   - Open **AI Models → Firebase AI Logic Hybrid Routing**.
   - Paste Firebase web config JSON, select `Prefer On-Device (Gemini Nano → Cloud)`, model `gemini-2.5-flash` (or `gemini-2.5-pro`), optionally toggle App Check, and click **Test Hybrid Route** — highlight instant `ON_DEVICE` vs `IN_CLOUD` detection.
3. **0:50 – 1:25 | Multimodal Hybrid Streaming + Privacy Meter:**
   - Switch to **Chat**, ensure top segmented bar is on **Prefer On-Device**, attach a diagram/photo, and send a prompt.
   - Point out streamed output, the **`On-Device Gemini Nano`** / **`Cloud Gemini`** attribution pill on the reply, and the live **Hybrid Privacy `%`** counter updating in the header.
   - Click **Prefer Cloud** for a heavy synthesis follow-up and compare the badge transition (`ON_DEVICE` -> `IN_CLOUD`).
4. **1:25 – 1:45 | Grounded MemPalace + Honcho + Unpin Instant Answers:**
   - Say `"My name is Alex and I am building a robotics telemetry rig"` -> show automatic **Honcho** & **MemPalace** memory capture.
   - Open **Instant Answers** to demonstrate pinning and unpinning cached local responses (`<1 µs`).
5. **1:45 – 2:00 | Sovereign Rust Core Close:**
   - Briefly flash terminal running `aristotele verify` & `aristotele doctor`: `0` `crates.io` deps, `0 unsafe` in workspace crates, `1.34 MiB` macOS (`1.38 MiB` Linux musl) stripped binary, Apache-2.0 open source.

---

## Verification Checklist (Reproducible Locally)

```sh
git clone https://github.com/8b-is/aristotele.git && cd aristotele
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
node --check firebase-app/src/hybrid-router.js
cargo run -p aristotele-cli -- verify
```
