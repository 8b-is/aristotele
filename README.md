# Aristotele — Sovereign OS-Agnostic BeeHive Assistant

Aristotele is an **OS-agnostic**, zero-`crates.io`-dependency, 100%-safe-Rust (`0 unsafe` lines in `aristotele/crates`) sovereign AI assistant unifying:

1. **AyeFire Ingress (`aristotele-ayefire`)** — Drop-in OpenAI-compatible HTTP/1.1 + SSE daemon (`127.0.0.1:1337`), bidirectional **MCP (Model Context Protocol) JSON-RPC 2.0** server (`stdio` + `/mcp`) & `stdio` client (`mcp-call`), `honest-auth` 4-rung capability enforcement, and jailed cross-platform workspace tools.
2. **BeeHive Coordinator (`aristotele-beehive`)** — Nine-step monotone attenuation scheduler `F_TOSS = [8, 7, 6, 5, 4, 4, 3, 2, 1]` holding a co-existence plateau at `F_4 = F_5 = 4` across heterogeneous streams (`LATENT` MEM|8 integer wave router via Sinkhorn `mHC`, `O(1)` hash-addressed `EngramTable` backed by base-243 `pack5`, `SPARSE` RLVR sensitivity advisor, and optional `GEMMA`/`LL` OpenAI-compatible co-op providers) before cooling to `F_8 = 1`.
3. **Kolibry + `omnispherepop` Engine (`aristotele-engine`)** — OS-agnostic bridge into [kolibry](../kolibry) bare-metal SIMD/inline assembly (`aarch64` NEON/SDOT, `x86_64` AVX2/AVX-512), Apple Silicon Metal GPU `pack5` / 2-bit ALU kernels, AMD CDNA3 PM4 ring, and zero-copy `GGUF` v2/v3 & `Safetensors` inspection via portable `ReadAt`.
4. **Spherepop Causal Kernel (`aristotele-spherepop`)** — `#![no_std]` pure-Rust BLAKE3-256 keyed MAC engine, 64-byte cache-line-aligned `0x62` witness frames (`BeehiveLitanyFrame64`), and append-only `SPHIST/1` event ledger + persistent WAL where `REFUSE` advances the cryptographic audit head without mutating world state.
5. **HIVE-RL Compaction & Capsules (`aristotele-hiverl`)** — `Originist` (`g = 0` + verified `0x62` witness) trace gating + `Archivist` asymmetric `T_crit` trace compaction emitting Hermes-compatible `SKILL.md` cards and immutable `OSPOP1` 1.58-bit `pack5` capsules.

## Architecture

```mermaid
flowchart LR
    U[CLI / OpenAI Client / MCP Peer] --> AF[aristotele-ayefire\nHTTP :1337 + MCP + Tools]
    AF --> AUTH{honest-auth\nRung 0..3}
    AUTH -- Insufficient / Tampered --> REF[Spherepop::Refuse\nAudit Advances, World Invariant]
    AUTH -- Valid Witness --> BH[aristotele-beehive\nF_TOSS 8..4,4..1 + Engram O(1)]
    BH --> SP[aristotele-spherepop\n0x62 Frame + SPHIST/1 WAL]
    BH --> ENG[aristotele-engine\nkolibry ASM / Metal / PM4 + ospop pack5]
    BH -. Co-op Rung 3 .-> LLM[Ollama / Osaurus / llama.cpp / a6000.8b.is]
    SP -- Originist g=0 Only --> RL[aristotele-hiverl\nSKILL.md + OSPOP1 pack5 Capsule]
```

## Workspace Crates

| Crate | `#![no_std]` | External `crates.io` Deps | Role |
|---|---|---|---|
| [`aristotele-spherepop`](crates/aristotele-spherepop/src/lib.rs) | Core + optional `std` WAL | `0` | BLAKE3-256, `0x62` 64-byte wire seals, `honest-auth` Rung 0–3, `SPHIST/1` replay & WAL |
| [`aristotele-beehive`](crates/aristotele-beehive/src/lib.rs) | Core + optional `std` store | `0` | `F_TOSS` 9-step scheduler, `EngramTable` (`pack5`), MEM\|8 Sinkhorn wave router, sensitivity gate |
| [`aristotele-hiverl`](crates/aristotele-hiverl/src/lib.rs) | Core + optional `std` I/O | `0` | `Originist` (`g=0`) gate, `T_crit` compaction, `SKILL.md` + `OSPOP1` `pack5` capsule export |
| [`aristotele-engine`](crates/aristotele-engine/src/lib.rs) | `std` | `0` | Cross-OS `ReadAt` (`unix`/`windows`/fallback), GGUF/Safetensors inspector, `kolibry` CPU+Metal probe |
| [`aristotele-ayefire`](crates/aristotele-ayefire/src/lib.rs) | `std` | `0` | RFC-8259 JSON, HTTP/1.1 + SSE server/client, OpenAI `/v1/chat/completions`, MCP server & stdio client |
| [`aristotele-cli`](crates/aristotele-cli/src/main.rs) | `std` | `0` | `aristotele` binary (`verify`, `bench`, `ask`, `chat`, `serve`, `mcp`, `mcp-call`, `audit`, `hive-rl`) |

## Build & Cross-Platform Matrix

```bash
# Build release binary (~889 KiB on macOS ARM64)
cargo build --release -p aristotele-cli

# Run test suite & strict clippy
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# Bare-metal embedded #![no_std] check (zero std, zero heap allocations)
RUSTFLAGS="" cargo check --target aarch64-unknown-none \
  -p aristotele-spherepop -p aristotele-beehive -p aristotele-hiverl --no-default-features

# Linux static musl cross-check & x86_64 check
RUSTFLAGS="" cargo check --target aarch64-unknown-linux-musl --workspace
RUSTFLAGS="" cargo check --target x86_64-apple-darwin --workspace
```

Windows targets compile using standard `std::net::TcpStream` and `std::os::windows::fs::FileExt::seek_read` in [`portable_io.rs`](crates/aristotele-engine/src/portable_io.rs).

## Quick Start

```bash
# 1. Verify BLAKE3 vectors, 0x62 witness seals, F_TOSS + REFUSE invariance, and Metal/CPU parity
aristotele verify

# 2. Ask locally with persistent SPHIST/1 audit WAL
aristotele ask "inspect workspace architecture" --wal ./session.wal

# 3. Cryptographically replay & verify the WAL
aristotele audit ./session.wal

# 4. Compact Originist (g=0) verified traces into Hermes SKILL.md + 1.58-bit pack5 capsule
aristotele hive-rl --wal ./session.wal --out ./skills --skill architecture-probe
```

### OpenAI-Compatible & Co-Op Daemon (`127.0.0.1:1337`)

```bash
# Sovereign local server (Rung 1 workspace read-only tools enabled)
aristotele serve --bind 127.0.0.1:1337 --rung 1 --wal ./aristotele.wal

# Or bridge co-op LLMs (Ollama, Osaurus, llama.cpp, LAN GPU node) at Rung 3:
aristotele serve \
  --bind 127.0.0.1:1337 \
  --rung 3 \
  --provider http://127.0.0.1:11434/v1 \
  --model qwen2.5-coder:14b
```

Exposed HTTP routes:
- `GET /health` — hardware profile, active `kolibry` backend, `SPHIST/1` event count, `audit_head`
- `GET /v1/models` — OpenAI model list (`aristotele-beehive`, `kolibry-pack5`)
- `POST /v1/chat/completions` — OpenAI chat completions (`"stream": false` JSON or `"stream": true` SSE)
- `POST /mcp` — HTTP MCP JSON-RPC 2.0 endpoint
- `GET /v1/sphist` — live `SPHIST/1` replay verification summary
- `GET,POST /v1/engram` — query or promote verified entries into the `O(1)` Engram table

### Bidirectional MCP Usage

Run Aristotele as a `stdio` MCP server (Cursor, Claude Desktop, OpenCode, etc.):

```json
{
  "mcpServers": {
    "aristotele": {
      "command": "/path/to/aristotele",
      "args": ["mcp", "--workspace", "/path/to/repo", "--rung", "1"]
    }
  }
}
```

Or invoke any external stdio MCP server (e.g., `smart-tree` or another `aristotele` node) from Aristotele under `Rung2ToolExec` capability gating:

```bash
aristotele mcp-call \
  --cmd smart-tree --arg --mcp \
  --tool overview \
  --json '{"path":"."}' \
  --rung 2 \
  --wal ./mcp.wal
```

## Observed Release Benchmark (Apple M1 Max, `macos/aarch64`)

Measured directly with `aristotele bench` (`release` profile, `aarch64-neon-4row-sdot`, `apple-metal-lut-1cb`):

- **`0x62` Wire Seals (`BeehiveLitanyFrame64`):** `50,000` frames in `6.26 ms` (**7,983,235 frames/s**)
- **`O(1)` Engram Lookup (`pack5` verified):** `20,000/20,000` hits at **0.312 µs/lookup**
- **`F_TOSS` 9-step Coordinator + `SPHIST/1` Commit:** `1,000` rounds at **3.31 µs/deliberation** (`3,000` ledger events)
- **`Kolibry` `1024x4096` Ternary / `ospop` `pack5`:** `820 KiB` `pack5` footprint | CPU 2-bit: `131.3 µs` | CPU `pack5`: `509.5 µs` | Metal GPU `pack5`: `2523.834 µs` | `max_err = 0.00000`
