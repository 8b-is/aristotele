# Contributing to Aristotele

Thank you for contributing to **Aristotele** — the `8b-is` OS-agnostic personal AI Assistant combining 6 zero-`crates.io`-dependency workspace crates (`#![no_std]` audit/routing/compaction core crates + OS-hosted engine/daemon/CLI), `MemPalace` + `Honcho` persistent memory, `kolibry` SIMD/GPU acceleration, and clean everyday interfaces (`aristotele app` and `aristotele tui`).

---

## Architecture Map

| Crate | Target Mode | External Deps | Responsibility |
|---|---|---|---|
| [`crates/aristotele-spherepop`](crates/aristotele-spherepop/src/lib.rs) | `#![no_std]` + optional `std` | `0` | Reference BLAKE3-256 (single-block fast path & compile-time schedule), `0x62` 64-byte [`AuditFrame64`](crates/aristotele-spherepop/src/frame.rs) headers, `Rung 0..=3` capability tokens, `SPHIST/1` append/verify WAL |
| [`crates/aristotele-beehive`](crates/aristotele-beehive/src/lib.rs) | `#![no_std]` + optional `std` | `0` | Heuristic `F_TOSS` 9-step scheduler + `F_REFUSE_ALL = 0` universal refusal, `EngramTable` (`O(1)` canonical `1.60-bpw pack5`), integer lane router, sensitivity gate |
| [`crates/aristotele-hiverl`](crates/aristotele-hiverl/src/lib.rs) | `#![no_std]` + optional `std` | `0` | Provenance filter (`origin_gen == 0`), lossy heuristic trace compaction, `SKILL.md` + `OSPOP1` (`1.60-bpw pack5`) + ShareGPT JSONL export |
| [`crates/aristotele-engine`](crates/aristotele-engine/src/lib.rs) | `std` | `0` (`kolibry` git dep) | Cross-OS `ReadAt`, GGUF (`TQ1_0`/`TQ2_0`) & Safetensors inspection, Maple 20B-A1B MoE codecs/probe (`maple.rs`), `8b-is/kolibry` CPU ASM + Metal/CUDA/PM4 `pack5` parity |
| [`crates/aristotele-ayefire`](crates/aristotele-ayefire/src/lib.rs) | `std` | `0` | Multi-session `SessionStore`, native `MemPalace` + `HonchoStore` (`palace.rs`), 24-preset provider router, MCP 2.0 (`23` tools), hardened HTTP daemon (`http.rs`/`server.rs`) & XSS-free WebApp (`webapp.rs`) |
| [`crates/aristotele-cli`](crates/aristotele-cli/src/main.rs) | `std` | `0` | OS-hosted CLI, 6-tab ANSI TUI (`tui.rs`), WebApp launcher, `setup`, `doctor`, `audit`, `verify`, `bench` |

---

## Non-Negotiable Engineering Invariants

1. **Zero `crates.io` dependencies:** Do not add crates from crates.io. All JSON, HTTP/1.1, SSE, MCP 2.0, `MemPalace`, `Honcho`, and TUI/WebApp assets live natively inside the 6 workspace crates (`8b-is/kolibry` crates are git dependencies pinned in `Cargo.lock`).
2. **Zero `unsafe` in `aristotele/crates`:** Keep all hardware intrinsics, Objective-C Metal wrappers, and GPU/ASM `unsafe` code encapsulated upstream inside [`8b-is/kolibry`](https://github.com/8b-is/kolibry). Verify with:
   ```sh
   cargo clippy --workspace --all-targets -- -D warnings -F unsafe_code
   ```
3. **Preserve `#![no_std]` core crates:** `aristotele-spherepop`, `aristotele-beehive`, and `aristotele-hiverl` must always compile with `--no-default-features` on `aarch64-unknown-none` (note: the top-level `aristotele-cli` binary itself is OS-hosted and links standard OS/driver libraries).
4. **OS-agnostic portability:** Support macOS, Linux, Windows, and static musl cleanly. Use standard Rust APIs (`std::net`, `std::fs`, `std::thread`) and conditional compilation only where file permissions (`0o600` on Unix) or browser launchers (`open` / `xdg-open` / `cmd /C start`) genuinely differ by OS.
5. **UI accessibility (non-tech barrier first):** Default `chat`, `aristotele app`, and `aristotele tui` output must remain warm, clear, and free of raw hex/ledger noise unless **Dev Mode** (`ARISTOTELE_DEV=1`) is explicitly toggled on.
6. **Never expose secrets:** API keys saved in `<home>/config.json` (`0600`) must never be echoed back through HTTP JSON responses, TUI screens, or logs.

---

## Local Development Workflow

```sh
# 1. Clone and enter workspace
git clone https://github.com/8b-is/aristotele.git
cd aristotele

# 2. Lint (zero warnings allowed)
cargo clippy --workspace --all-targets -- -D warnings

# 3. Full unit & live loopback HTTP/MCP/MemPalace/WAL test suite
cargo test --workspace

# 4. Bare-metal & cross-platform target verification
RUSTFLAGS="" cargo check --target aarch64-unknown-none -p aristotele-spherepop -p aristotele-beehive -p aristotele-hiverl --no-default-features
RUSTFLAGS="" cargo check --target aarch64-unknown-linux-musl --workspace
RUSTFLAGS="" cargo check --target x86_64-apple-darwin --workspace
```

---

## Testing CLI, TUI & Studio Without Touching `~/.aristotele`

Always pass an isolated `--home` directory during local experiments so you do not overwrite personal sessions or WAL files:

```sh
TMP_HOME="$(mktemp -d)"
cargo run -p aristotele-cli -- setup --home "$TMP_HOME" --non-interactive
cargo run -p aristotele-cli -- ask --home "$TMP_HOME" "hello"
cargo run -p aristotele-cli -- tui --home "$TMP_HOME" --once --tab memory
cargo run -p aristotele-cli -- app --home "$TMP_HOME" --bind 127.0.0.1:0 --no-open --once
cargo run -p aristotele-cli -- audit --home "$TMP_HOME"
```

---

## Performance & Release Checklist

Before opening a PR that bumps a version or touches `blake3.rs`, `engram.rs`, `server.rs`, or `kolibry`:

1. Build stripped release binary and run `verify` + `bench`:
   ```sh
   cargo build --release -p aristotele-cli
   cargo run --release -p aristotele-cli -- verify
   cargo run --release -p aristotele-cli -- bench
   ```
2. Update `CHANGELOG.md`, `README.md`, and `docs/index.html` only with directly observed benchmark and test outputs.
3. Verify `git diff` touches no extraneous files outside scope and passes every check above with `0` warnings and `0` failures.
