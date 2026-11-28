//! Heuristic lossy trace compaction (`Pruner -> Rewriter -> Circulator -> Composer`)
//! with provenance filtering (`origin_gen == 0`) and compression ratio auditing.
//!
//! Note: This module implements lossy heuristic text compaction and JSONL export only;
//! it does NOT guarantee lossless evidentiary preservation, optimality, or automated model weight updates.

use aristotele_spherepop::Blake3Hasher;
use kolibry_core::Q16_ONE;

/// Heuristic token weighting factor `lambda = 3.0` boosting paths, exit codes, and identifiers.
pub const LAMBDA_Q16: i32 = 3 * Q16_ONE;

/// Empirical ~1/3 (`33.3%`, `21845 / 65536` in Q15.16) soft byte-budget heuristic for filler pruning.
///
/// Not a mathematically optimal information bound or evidentiary guarantee.
pub const TARGET_KEEP_RATIO_Q16: i32 = 21_845;

/// Raw execution episode submitted to trace compaction & JSONL export.
#[derive(Copy, Clone, Debug)]
pub struct TraceEpisode<'a> {
    pub episode_id: u64,
    pub origin_gen: u8,
    pub witness_valid: bool,
    pub exit_code: i32,
    pub prompt: &'a str,
    pub logs: &'a str,
    pub tool_calls: &'a str,
    pub reasoning: &'a str,
}

/// Reason an episode is rejected from compacted skill/trajectory export.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum HiveRlReject {
    /// Reject `gen > 0` self-summarized records; requires `origin_gen == 0` provenance only.
    NonOriginist { origin_gen: u8 },
    /// Reject traces whose local `0x62` MAC check did not verify.
    MissingWitness,
    /// Output buffer too small in `#![no_std]` fixed-buffer mode.
    BufferTooSmall,
}

/// Quantitative audit summary recorded alongside compacted output (does not imply semantic sufficiency).
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub struct ArchivistMetrics {
    pub raw_bytes: usize,
    pub kept_bytes: usize,
    pub keep_ratio_q16: i32,
    pub t_crit_total: u32,
    pub t_crit_kept: u32,
    pub t_crit_recall_q16: i32,
    pub exit_code: i32,
    pub raw_digest_24: [u8; 24],
    pub compacted_digest_24: [u8; 24],
}

/// Check `origin_gen == 0` provenance and local MAC validity before trace compaction.
///
/// Provenance at generation `0` indicates a direct trace rather than a self-summary; it does not prove semantic truth.
#[inline]
pub fn verify_originist(ep: &TraceEpisode<'_>) -> Result<(), HiveRlReject> {
    if !ep.witness_valid {
        return Err(HiveRlReject::MissingWitness);
    }
    if ep.origin_gen != 0 {
        return Err(HiveRlReject::NonOriginist {
            origin_gen: ep.origin_gen,
        });
    }
    Ok(())
}

/// Classify whether a whitespace-delimited token belongs to `T_crit`
/// (paths, exit codes, Rust symbols, hex digests, Spherepop/SPHIST markers).
pub fn is_t_crit_token(tok: &str) -> bool {
    let trimmed = tok.trim_matches(|c: char| matches!(c, ',' | ';' | '(' | ')' | '[' | ']' | '"'));
    if trimmed.is_empty() {
        return false;
    }
    let bytes = trimmed.as_bytes();
    if bytes.contains(&b'/') || bytes.contains(&b'\\') {
        return true;
    }
    if contains_sub(bytes, b"::")
        || contains_sub(bytes, b"0x")
        || contains_sub(bytes, b"SPHIST")
        || contains_sub(bytes, b"exit")
        || contains_sub(bytes, b"error")
        || contains_sub(bytes, b"Cargo")
        || contains_sub(bytes, b".rs")
        || contains_sub(bytes, b"ok")
    {
        return true;
    }
    // Any token combining alpha and digits/underscores (symbol/flag/code)
    let mut has_alpha = false;
    let mut has_digit_or_under = false;
    for &b in bytes {
        if b.is_ascii_alphabetic() {
            has_alpha = true;
        } else if b.is_ascii_digit() || b == b'_' {
            has_digit_or_under = true;
        }
    }
    has_alpha && has_digit_or_under
}

/// Score a trace line in fixed Q15.16 (`lambda = 3.0` boost on `T_crit` tokens).
pub fn score_line_q16(line: &str) -> (i32, u32) {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return (0, 0);
    }
    let mut crit_count = 0u32;
    let mut total_tokens = 0u32;
    for tok in trimmed.split_whitespace() {
        total_tokens += 1;
        if is_t_crit_token(tok) {
            crit_count += 1;
        }
    }
    let density_q16 = if total_tokens == 0 {
        0
    } else {
        ((crit_count as i64 * LAMBDA_Q16 as i64) / total_tokens as i64) as i32
    };
    let crit_bonus = (crit_count as i32).saturating_mul(Q16_ONE / 2);
    (density_q16.saturating_add(crit_bonus), crit_count)
}

fn contains_sub(hay: &[u8], needle: &[u8]) -> bool {
    if needle.is_empty() || hay.len() < needle.len() {
        return false;
    }
    let end = hay.len() - needle.len() + 1;
    let mut i = 0;
    while i < end {
        if &hay[i..i + needle.len()] == needle {
            return true;
        }
        i += 1;
    }
    false
}

fn append_bytes(buf: &mut [u8], pos: &mut usize, src: &[u8]) -> Result<(), HiveRlReject> {
    if *pos + src.len() > buf.len() {
        return Err(HiveRlReject::BufferTooSmall);
    }
    buf[*pos..*pos + src.len()].copy_from_slice(src);
    *pos += src.len();
    Ok(())
}

/// Lossy heuristic compaction of a `gen = 0` episode into a caller buffer (`#![no_std]`, zero alloc).
pub fn compact_trace_no_std(
    ep: &TraceEpisode<'_>,
    out_buf: &mut [u8],
) -> Result<(usize, ArchivistMetrics), HiveRlReject> {
    verify_originist(ep)?;

    let raw_bytes = ep.prompt.len() + ep.logs.len() + ep.tool_calls.len() + ep.reasoning.len();
    let mut raw_h = Blake3Hasher::new();
    raw_h.update(ep.prompt.as_bytes());
    raw_h.update(b"\n");
    raw_h.update(ep.tool_calls.as_bytes());
    raw_h.update(b"\n");
    raw_h.update(ep.logs.as_bytes());
    raw_h.update(b"\n");
    raw_h.update(ep.reasoning.as_bytes());
    let raw_full = raw_h.finalize();
    let mut raw_digest_24 = [0u8; 24];
    raw_digest_24.copy_from_slice(&raw_full[..24]);

    let target_budget = ((raw_bytes as i64 * TARGET_KEEP_RATIO_Q16 as i64) >> 16)
        .max(128) as usize;
    let mut pos = 0usize;
    let mut t_crit_total = 0u32;
    let mut t_crit_kept = 0u32;

    // Composer always preserves prompt anchor.
    append_bytes(out_buf, &mut pos, ep.prompt.as_bytes())?;
    append_bytes(out_buf, &mut pos, b"\n")?;

    // Pass 1 (Pruner + Rewriter): keep high-density T_crit lines across tool_calls, logs, reasoning.
    for stream in [ep.tool_calls, ep.logs, ep.reasoning] {
        for line in stream.split('\n') {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            let (score, crit) = score_line_q16(trimmed);
            t_crit_total += crit;

            let must_keep = crit > 0 && score >= Q16_ONE;
            let room_left = pos < target_budget;
            if must_keep || (crit > 0 && room_left) {
                append_bytes(out_buf, &mut pos, trimmed.as_bytes())?;
                append_bytes(out_buf, &mut pos, b"\n")?;
                t_crit_kept += crit;
            }
        }
    }

    let comp_full = aristotele_spherepop::blake3_hash(&out_buf[..pos]);
    let mut compacted_digest_24 = [0u8; 24];
    compacted_digest_24.copy_from_slice(&comp_full[..24]);

    let keep_ratio_q16 = if raw_bytes == 0 {
        Q16_ONE
    } else {
        (((pos as i64) * (Q16_ONE as i64)) / (raw_bytes as i64)) as i32
    };
    let t_crit_recall_q16 = if t_crit_total == 0 {
        Q16_ONE
    } else {
        (((t_crit_kept as i64) * (Q16_ONE as i64)) / (t_crit_total as i64)) as i32
    };

    Ok((
        pos,
        ArchivistMetrics {
            raw_bytes,
            kept_bytes: pos,
            keep_ratio_q16,
            t_crit_total,
            t_crit_kept,
            t_crit_recall_q16,
            exit_code: ep.exit_code,
            raw_digest_24,
            compacted_digest_24,
        },
    ))
}

#[cfg(feature = "std")]
mod host_impl {
    use super::{
        ArchivistMetrics, HiveRlReject, LAMBDA_Q16, Q16_ONE, TARGET_KEEP_RATIO_Q16, TraceEpisode,
        score_line_q16, verify_originist,
    };
    use aristotele_spherepop::{Blake3Hasher, blake3_hash};

    /// Host-owned output from `compact_episode`.
    #[derive(Clone, Debug, Eq, PartialEq)]
    pub struct CompactedTrace {
        pub compacted_text: String,
        pub metrics: ArchivistMetrics,
    }

    /// Run lossy heuristic trace compaction with `origin_gen == 0` provenance filtering.
    pub fn compact_episode(ep: &TraceEpisode<'_>) -> Result<CompactedTrace, HiveRlReject> {
        verify_originist(ep)?;

        let raw_bytes = ep.prompt.len() + ep.logs.len() + ep.tool_calls.len() + ep.reasoning.len();
        let mut raw_h = Blake3Hasher::new();
        raw_h.update(ep.prompt.as_bytes());
        raw_h.update(b"\n");
        raw_h.update(ep.tool_calls.as_bytes());
        raw_h.update(b"\n");
        raw_h.update(ep.logs.as_bytes());
        raw_h.update(b"\n");
        raw_h.update(ep.reasoning.as_bytes());
        let raw_full = raw_h.finalize();
        let mut raw_digest_24 = [0u8; 24];
        raw_digest_24.copy_from_slice(&raw_full[..24]);

        let target_budget = ((raw_bytes as i64 * TARGET_KEEP_RATIO_Q16 as i64) >> 16)
            .max(128) as usize;

        struct ScoredLine<'a> {
            section: &'static str,
            text: &'a str,
            score_q16: i32,
            crit: u32,
            order: usize,
        }

        let mut lines = Vec::new();
        let mut t_crit_total = 0u32;
        let mut order = 0usize;
        for (section, body) in [
            ("tools", ep.tool_calls),
            ("logs", ep.logs),
            ("reasoning", ep.reasoning),
        ] {
            for raw_line in body.lines() {
                let text = raw_line.trim();
                if text.is_empty() {
                    continue;
                }
                let (mut score_q16, crit) = score_line_q16(text);
                if section == "tools" {
                    score_q16 = score_q16.saturating_add(LAMBDA_Q16 / 3);
                }
                t_crit_total += crit;
                lines.push(ScoredLine {
                    section,
                    text,
                    score_q16,
                    crit,
                    order,
                });
                order += 1;
            }
        }

        // Prioritize T_crit / high-score lines while deduplicating identical lines (Circulator).
        lines.sort_by(|a, b| b.score_q16.cmp(&a.score_q16).then(a.order.cmp(&b.order)));

        let mut kept: Vec<ScoredLine<'_>> = Vec::new();
        let mut seen = std::collections::HashSet::new();
        let mut used_bytes = ep.prompt.len() + 32;

        for item in lines {
            if !seen.insert(item.text) {
                continue;
            }
            if item.crit > 0 || used_bytes < target_budget {
                used_bytes += item.text.len() + item.section.len() + 4;
                kept.push(item);
            }
        }

        // Re-order chronologically for Composer emission.
        kept.sort_by_key(|item| item.order);

        let mut out = String::with_capacity(used_bytes);
        out.push_str("[prompt] ");
        out.push_str(ep.prompt.trim());
        out.push('\n');
        let mut t_crit_kept = 0u32;
        for item in &kept {
            out.push('[');
            out.push_str(item.section);
            out.push_str("] ");
            out.push_str(item.text);
            out.push('\n');
            t_crit_kept += item.crit;
        }

        let comp_full = blake3_hash(out.as_bytes());
        let mut compacted_digest_24 = [0u8; 24];
        compacted_digest_24.copy_from_slice(&comp_full[..24]);

        let kept_bytes = out.len();
        let keep_ratio_q16 = if raw_bytes == 0 {
            Q16_ONE
        } else {
            (((kept_bytes as i64) * (Q16_ONE as i64)) / (raw_bytes as i64)) as i32
        };
        let t_crit_recall_q16 = if t_crit_total == 0 {
            Q16_ONE
        } else {
            (((t_crit_kept as i64) * (Q16_ONE as i64)) / (t_crit_total as i64)) as i32
        };

        Ok(CompactedTrace {
            compacted_text: out,
            metrics: ArchivistMetrics {
                raw_bytes,
                kept_bytes,
                keep_ratio_q16,
                t_crit_total,
                t_crit_kept,
                t_crit_recall_q16,
                exit_code: ep.exit_code,
                raw_digest_24,
                compacted_digest_24,
            },
        })
    }
}

#[cfg(feature = "std")]
pub use host_impl::{CompactedTrace, compact_episode};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn originist_blocks_non_originist_and_unwitnessed_traces() {
        let ep_bad_gen = TraceEpisode {
            episode_id: 1,
            origin_gen: 1,
            witness_valid: true,
            exit_code: 0,
            prompt: "test",
            logs: "exit 0",
            tool_calls: "read_file Cargo.toml",
            reasoning: "thinking filler",
        };
        assert_eq!(
            verify_originist(&ep_bad_gen),
            Err(HiveRlReject::NonOriginist { origin_gen: 1 })
        );

        let ep_no_wit = TraceEpisode {
            origin_gen: 0,
            witness_valid: false,
            ..ep_bad_gen
        };
        assert_eq!(
            verify_originist(&ep_no_wit),
            Err(HiveRlReject::MissingWitness)
        );
    }

    #[cfg(feature = "std")]
    #[test]
    fn kompress_preserves_t_crit_and_compresses_filler() {
        let filler = "So then I thought maybe we should think about exploring verbose fluff without symbols.\n".repeat(12);
        let ep = TraceEpisode {
            episode_id: 42,
            origin_gen: 0,
            witness_valid: true,
            exit_code: 0,
            prompt: "audit crates/aristotele-spherepop/src/sphist.rs",
            logs: "SPHIST/1 replay_verify ok exit_code=0 0x62",
            tool_calls: "read_file crates/aristotele-spherepop/src/sphist.rs",
            reasoning: &filler,
        };
        let compacted = compact_episode(&ep).unwrap();
        assert!(compacted.compacted_text.contains("crates/aristotele-spherepop/src/sphist.rs"));
        assert!(compacted.compacted_text.contains("SPHIST/1"));
        assert!(compacted.metrics.t_crit_kept == compacted.metrics.t_crit_total);
        assert!(compacted.metrics.kept_bytes < compacted.metrics.raw_bytes);
    }
}
