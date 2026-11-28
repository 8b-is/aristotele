# Contributing to Aristotele

Thank you for building sovereign, portable, witness-verified AI tooling with `8b-is`.

## Architectural Rules

1. **Zero `crates.io` bloat / zero `unsafe` in `aristotele/crates`:** All SIMD/Metal/PM4 `unsafe` kernels remain encapsulated inside [`8b-is/kolibry`](https://github.com/8b-is/kolibry).
2. **OS-agnostic `std` + bare-metal `#![no_std]` core:** Keep `aristotele-spherepop`, `aristotele-beehive`, and `aristotele-hiverl` compiling under `aarch64-unknown-none --no-default-features`. Guard platform-specific file/net helpers across macOS, Linux, and Windows.
3. **Strict verification before PR:**
   ```sh
   cargo clippy --workspace --all-targets -- -D warnings
   cargo test --workspace
   RUSTFLAGS="" cargo check --target aarch64-unknown-none -p aristotele-spherepop -p aristotele-beehive -p aristotele-hiverl --no-default-features
   ```
