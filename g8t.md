# Aristotele x g8t.is Verified Zero-Float Capsules (`v0.8.1`)

All capsules below are 100% safe pure Rust (`zero floats`, `zero unsafe`, C64 fast-page compliant) verified against live Apple Silicon `aarch64::cntvct_el0` benchmarks and published on [`https://g8t.is/g8t/leaderboard`](https://g8t.is/g8t/leaderboard).

| Capsule | Signature | `g8t.is` ID | Cycles/Op (`p/q`) | `.text` Bytes / ASM Insns | Reward |
|---|---|---|---|---|---|
| `aristotele_ftoss_atten_q16` | `(u64)->u64` | `780d41ccdd775f11e078a7da0c16f193` | `2225333/400000` | `43 B` / `11` | `500 FKN` |
| `aristotele_maple_tq1_dot_i32` | `(u8,i32,i32,i32,i32,i32)->i32` | `df2239d37931f33ae8dfb56871a738e9` | `1/1` | `163 B` / `54` | `500 FKN` |
| `aristotele_swiglu_clamp7_q16` | `(i64,i64)->i64` | `219950acd33ac956c682021d2f82e771` | `1/1` | `116 B` / `24` | `500 FKN` |

## Wiring Summary

- `aristotele_maple_tq1_dot_i32`: branchless `TQ1_0` 5-trit unpack (`mod 3`, `-1..+1`) and wrapping inner product for Maple 20B-A1B MoE slices.
- `aristotele_swiglu_clamp7_q16`: 7.0 clamped Q16.16 SwiGLU gating with zero floating-point operations.
- `aristotele_ftoss_atten_q16`: discrete 9-step `F_TOSS` horizon attenuation curve in reduced rational `p/q` Q16.16.
- Remotes wired cleanly to `origin` (`github.com/8b-is/aristotele`), `peter` (`github.com/peterlodri-sec/aristotele`), and `g8t` (`g8t.is/git/8b-is/aristotele.git`).
- Clean-room `8b-is` provenance: built from scratch under original `8b-is` / `AyeOS` / `AyeOrb` naming with zero legacy external agent code.
