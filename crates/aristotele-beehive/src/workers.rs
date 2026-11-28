//! Heuristic BeeHive routing lanes: `LATENT`, `ENGRAM`, `SPARSE`, and `Gemma`/`LL` escalation signals.

use aristotele_spherepop::{
    GEN_DIRECT, WORKER_ENGRAM, WORKER_GEMMA, WORKER_LATENT, WORKER_LL, WORKER_SPARSE,
    state_digest_u64,
};
use kolibry_core::{Q16_ONE, mhc_sinkhorn_4x4_q16, ratio::splitmix64};
use kolibry_tier::{LayerSensitivity, PrecisionTier, ProjectionKind, SensitivityGate};

/// Four discrete heuristic intent lanes scored by the integer router.
pub const BAND_DIRECT_LOCAL: u8 = 0;
pub const BAND_WORKSPACE_TOOLS: u8 = 1;
pub const BAND_KOLIBRY_COMPUTE: u8 = 2;
pub const BAND_COOP_LLM: u8 = 3;

/// Label for a MEM|8 intent band.
#[inline]
pub const fn band_name(band: u8) -> &'static str {
    match band {
        BAND_DIRECT_LOCAL => "direct-local",
        BAND_WORKSPACE_TOOLS => "workspace-tools",
        BAND_KOLIBRY_COMPUTE => "kolibry-compute",
        _ => "coop-llm",
    }
}

/// Proposal emitted by a single BeeHive worker stream.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub struct WorkerVote {
    pub worker_bit: u8,
    pub intent_band: u8,
    pub confidence_q16: i32,
    pub bfp64_fold: u64,
    /// Signed Q7.8 fixed-point scale factor (`256 == 1.0`).
    pub scale_q8: i16,
    pub origin_gen: u8,
    pub precision: PrecisionTier,
}

/// Pure integer `#![no_std]` MEM|8 4-band wave router using doubly-stochastic Sinkhorn mixing.
#[derive(Copy, Clone, Debug)]
pub struct LatentWaveRouter {
    coupling_seed: u64,
}

impl Default for LatentWaveRouter {
    fn default() -> Self {
        Self::new(0x5A17_BEE5_2026_0062)
    }
}

impl LatentWaveRouter {
    pub const fn new(coupling_seed: u64) -> Self {
        Self { coupling_seed }
    }

    /// Evaluate prompt waves across 4 coupled intent bands using exact integer `mhc_sinkhorn_4x4_q16`.
    pub fn propose(&self, prompt: &str) -> WorkerVote {
        let lower = prompt.as_bytes();
        let mut band_scores = [Q16_ONE / 4; 4];

        // Keyword energy accumulation purely in byte space (`#![no_std]`, zero alloc).
        if contains_ascii_ci(lower, b"status")
            || contains_ascii_ci(lower, b"health")
            || contains_ascii_ci(lower, b"verify")
            || contains_ascii_ci(lower, b"audit")
            || contains_ascii_ci(lower, b"engram")
        {
            band_scores[BAND_DIRECT_LOCAL as usize] += Q16_ONE;
        }
        if contains_ascii_ci(lower, b"file")
            || contains_ascii_ci(lower, b"read")
            || contains_ascii_ci(lower, b"tree")
            || contains_ascii_ci(lower, b"workspace")
            || contains_ascii_ci(lower, b"search")
            || contains_ascii_ci(lower, b"repo")
            || contains_ascii_ci(lower, b"code")
        {
            band_scores[BAND_WORKSPACE_TOOLS as usize] += Q16_ONE + Q16_ONE / 2;
        }
        if contains_ascii_ci(lower, b"kolibry")
            || contains_ascii_ci(lower, b"bench")
            || contains_ascii_ci(lower, b"ospop")
            || contains_ascii_ci(lower, b"pack5")
            || contains_ascii_ci(lower, b"gguf")
            || contains_ascii_ci(lower, b"safetensors")
            || contains_ascii_ci(lower, b"ternary")
            || contains_ascii_ci(lower, b"metal")
        {
            band_scores[BAND_KOLIBRY_COMPUTE as usize] += Q16_ONE + Q16_ONE / 2;
        }
        if contains_ascii_ci(lower, b"explain")
            || contains_ascii_ci(lower, b"design")
            || contains_ascii_ci(lower, b"write")
            || contains_ascii_ci(lower, b"refactor")
            || contains_ascii_ci(lower, b"summarize")
            || prompt.len() > 96
        {
            band_scores[BAND_COOP_LLM as usize] += Q16_ONE;
        }

        let mut mat = [[0i32; 4]; 4];
        let p_digest = splitmix64(self.coupling_seed ^ (prompt.len() as u64));
        for (r, row) in mat.iter_mut().enumerate() {
            for (c, cell) in row.iter_mut().enumerate() {
                let base = if r == c { band_scores[c] } else { Q16_ONE / 8 };
                let wave = (splitmix64(p_digest ^ ((r as u64) * 17 + (c as u64))) & 0x0FFF) as i32;
                *cell = base + wave;
            }
        }
        mhc_sinkhorn_4x4_q16(&mut mat, 6);

        let mut band_energy = [0i64; 4];
        for (c, slot) in band_energy.iter_mut().enumerate() {
            let mut col_w = 0i64;
            for (r, row) in mat.iter().enumerate() {
                col_w += (band_scores[r] as i64 * row[c] as i64) >> 16;
            }
            *slot = col_w;
        }

        let mut best_band = 0u8;
        let mut best_val = band_energy[0];
        for (idx, &v) in band_energy.iter().enumerate().skip(1) {
            if v > best_val {
                best_val = v;
                best_band = idx as u8;
            }
        }

        let words = [
            band_energy[0] as u64,
            band_energy[1] as u64,
            band_energy[2] as u64,
            band_energy[3] as u64,
        ];
        WorkerVote {
            worker_bit: WORKER_LATENT,
            intent_band: best_band,
            confidence_q16: (best_val.clamp(1, i32::MAX as i64)) as i32,
            bfp64_fold: state_digest_u64(&words),
            scale_q8: 256,
            origin_gen: GEN_DIRECT,
            precision: PrecisionTier::OspopPack5Ternary,
        }
    }
}

/// Sensitivity-gated advisor built on `kolibry-tier::SensitivityGate`.
pub struct SparseSensitivityAdvisor {
    gate: SensitivityGate<64>,
}

impl Default for SparseSensitivityAdvisor {
    fn default() -> Self {
        Self::new()
    }
}

impl SparseSensitivityAdvisor {
    pub fn new() -> Self {
        // KL protect >= 1.0 (65536), mid >= 0.25 (16384), flip protect >= 1200 ppm.
        let mut gate = SensitivityGate::<64>::new(Q16_ONE as u32, (Q16_ONE / 4) as u32, 1200);
        // Seed calibrated defaults for a 28-layer ternary+GRPO transformer profile:
        // Protect reasoning hubs (L0, L12-L14) while allowing pack5 compression on resilient layers.
        for l in 0..28 {
            gate.record(
                l,
                LayerSensitivity {
                    kl_q16: (Q16_ONE / 8) as u32,
                    trit_flip_ppm: 600,
                },
            );
        }
        for &hub in &[0usize, 12, 13, 14] {
            gate.record(
                hub,
                LayerSensitivity {
                    kl_q16: (Q16_ONE * 3) as u32,
                    trit_flip_ppm: 1250,
                },
            );
        }
        Self { gate }
    }

    /// Select target layer & projection tier given proposed intent band.
    pub fn advise(&self, intent_band: u8, engram_hit: bool, has_coop_llm: bool) -> WorkerVote {
        let (layer, proj, worker_bit, conf) = if engram_hit {
            (
                7usize,
                ProjectionKind::DownProj,
                WORKER_ENGRAM,
                Q16_ONE * 2,
            )
        } else if intent_band == BAND_COOP_LLM && has_coop_llm {
            (
                14usize,
                ProjectionKind::OProj,
                WORKER_GEMMA | WORKER_LL,
                Q16_ONE + Q16_ONE / 2,
            )
        } else {
            (
                9usize,
                ProjectionKind::UpProj,
                WORKER_SPARSE,
                Q16_ONE,
            )
        };
        let precision = self.gate.classify(layer, proj);
        let bfp = state_digest_u64(&[layer as u64, proj as u64, worker_bit as u64, precision as u64]);
        WorkerVote {
            worker_bit,
            intent_band,
            confidence_q16: conf,
            bfp64_fold: bfp,
            scale_q8: if precision == PrecisionTier::HighPrecisionFp16 {
                512
            } else {
                128
            },
            origin_gen: GEN_DIRECT,
            precision,
        }
    }
}

#[inline]
fn contains_ascii_ci(haystack: &[u8], needle: &[u8]) -> bool {
    if needle.is_empty() || haystack.len() < needle.len() {
        return false;
    }
    let end = haystack.len() - needle.len() + 1;
    let mut i = 0usize;
    while i < end {
        let mut matched = true;
        let mut j = 0usize;
        while j < needle.len() {
            let a = if haystack[i + j].is_ascii_uppercase() {
                haystack[i + j] + 32
            } else {
                haystack[i + j]
            };
            let b = if needle[j].is_ascii_uppercase() {
                needle[j] + 32
            } else {
                needle[j]
            };
            if a != b {
                matched = false;
                break;
            }
            j += 1;
        }
        if matched {
            return true;
        }
        i += 1;
    }
    false
}
