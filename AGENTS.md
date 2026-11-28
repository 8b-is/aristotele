# Aristotele — Repo Map

6 zero-dep, `0`-unsafe Rust crates (`crates/*`) + standalone `adk-agent-loop` + Firebase AI Logic Hybrid Studio.

## Commands
- `cargo clippy --workspace --all-targets -- -D warnings -F unsafe_code`
- `cargo test --workspace`
- `cargo test --manifest-path adk-agent-loop/Cargo.toml`
- `cd firebase-app && npm run check` (JS syntax check across Firebase helpers, SW & E2E)
- `cd firebase-app && npm run test:e2e` (live headless Chrome CDP E2E against Hosted Studio)
- `cd firebase-app && npm run deploy` / `npm run deploy:rc` / `npm run deploy:rules`

## Layout & Single Source of Truth
- `crates/aristotele-spherepop`: BLAKE3 `0x62` wire frames, `SPHIST/1` WAL, capability rungs (`0..3`).
- `crates/aristotele-beehive`: Coordinator, TOSS budget schedule, O(1) pinned Engrams.
- `crates/aristotele-engine`: Pure-Rust ternary codecs (`pack5` `1.60` bpw, Maple `TQ1_0`/`TQ2_0`).
- `crates/aristotele-hiverl`: `OSPOP1` signed capsule snapshots + heuristic trace compaction.
- `crates/aristotele-ayefire`: Loopback HTTP/SSE daemon, jailed tools (`tools.rs`), Harness/Loop/Graph (`harness.rs`), Studio UI (`webapp.rs`).
- `crates/aristotele-cli`: Unified CLI, 6-tab TUI, `dev-setup`, `bench`.
- `adk-agent-loop/`: Standalone `adk-rust` Cloud Run HTTP server (`--serve`) & BigQuery NDJSON sink.
- `firebase-app/` & `docs/`: Standalone Hosted Studio, `remoteconfig.template.json`, Firestore/Storage rules.

## Rules & Invariants
1. **Zero deps / Zero unsafe:** Never add crates.io dependencies or `unsafe` blocks under `crates/*`.
2. **Single-source Studio UI:** Edit `WEBAPP_HTML` in `crates/aristotele-ayefire/src/webapp.rs` first, then extract verbatim (with `"__ARISTOTELE_CSRF_TOKEN__"` -> `""`) to `docs/studio.html` and `firebase-app/public/index.html`.
3. **Secrets & tests:** Never commit `.env`, service-account keys, or private tokens. Keep existing tests protected (`HarnessState` diff gate).

## Deeper Docs
- `SECURITY.md` · `docs/HUMAN_SETUP_TODO.md` · `.agents/skills/` · `CHANGELOG.md`
