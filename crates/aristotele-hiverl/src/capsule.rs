//! Witnessed `1.60-bpw` base-243 `ospop` `pack5` (`5` trits/byte) diff capsules and Markdown export.

use aristotele_spherepop::{
    AuditFrame64, GEN_DIRECT, SpherepopOp, WORKER_SPARSE, blake3_hash, verify_audit_frame_64b,
};

/// 8-byte binary header magic for `1.60-bpw` `ospop` `pack5` capsule blobs.
pub const OSPOP_CAPSULE_MAGIC: [u8; 8] = *b"OSPOP1\0\0";

/// Total header bytes (`8` magic + `64` frame + `12` shape/scale).
pub const OSPOP_CAPSULE_HEADER_BYTES: usize = 84;

/// Decoded header of a `OSPOP1` `pack5` capsule.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub struct CapsuleHeader {
    pub frame: AuditFrame64,
    pub rows: u32,
    pub cols: u32,
    pub scale_q16: i32,
}

/// Errors encountered while verifying an `OSPOP1` capsule.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum CapsuleError {
    TooShort,
    BadMagic,
    InvalidFrame,
    InvalidWitnessSeal,
    /// Rejected because `frame.origin_gen != 0` provenance filter requires direct execution.
    NonOriginist { origin_gen: u8 },
    PayloadLengthMismatch { expected: usize, got: usize },
    PayloadDigestMismatch,
}

/// Verify an `OSPOP1` `pack5` capsule header MAC, `origin_gen == 0` provenance, length, and payload digest (`#![no_std]`).
pub fn verify_ospop_capsule(key: &[u8; 32], bytes: &[u8]) -> Result<CapsuleHeader, CapsuleError> {
    if bytes.len() < OSPOP_CAPSULE_HEADER_BYTES {
        return Err(CapsuleError::TooShort);
    }
    if bytes[..8] != OSPOP_CAPSULE_MAGIC {
        return Err(CapsuleError::BadMagic);
    }
    let mut frame_buf = [0u8; 64];
    frame_buf.copy_from_slice(&bytes[8..72]);
    let frame = AuditFrame64::from_le_bytes(&frame_buf).ok_or(CapsuleError::InvalidFrame)?;
    if !verify_audit_frame_64b(key, &frame) {
        return Err(CapsuleError::InvalidWitnessSeal);
    }
    if frame.origin_gen != GEN_DIRECT {
        return Err(CapsuleError::NonOriginist {
            origin_gen: frame.origin_gen,
        });
    }
    let rows = u32::from_le_bytes([bytes[72], bytes[73], bytes[74], bytes[75]]);
    let cols = u32::from_le_bytes([bytes[76], bytes[77], bytes[78], bytes[79]]);
    let scale_q16 = i32::from_le_bytes([bytes[80], bytes[81], bytes[82], bytes[83]]);

    let pack5_stride = (cols as usize).div_ceil(5);
    let expected = (rows as usize).saturating_mul(pack5_stride);
    let actual = bytes.len() - OSPOP_CAPSULE_HEADER_BYTES;
    if actual != expected {
        return Err(CapsuleError::PayloadLengthMismatch {
            expected,
            got: actual,
        });
    }
    let payload_digest = blake3_hash(&bytes[OSPOP_CAPSULE_HEADER_BYTES..]);
    let actual_fold = u64::from_le_bytes([
        payload_digest[0],
        payload_digest[1],
        payload_digest[2],
        payload_digest[3],
        payload_digest[4],
        payload_digest[5],
        payload_digest[6],
        payload_digest[7],
    ]);
    if actual_fold != frame.bfp64_fold {
        return Err(CapsuleError::PayloadDigestMismatch);
    }
    let _ = SpherepopOp::Collapse;
    let _ = WORKER_SPARSE;

    Ok(CapsuleHeader {
        frame,
        rows,
        cols,
        scale_q16,
    })
}

#[cfg(feature = "std")]
mod host_impl {
    use super::{OSPOP_CAPSULE_HEADER_BYTES, OSPOP_CAPSULE_MAGIC};
    use crate::kompress::CompactedTrace;
    use aristotele_spherepop::{
        FrameParams, GEN_DIRECT, SpherepopOp, WORKER_ENGRAM, WORKER_SPARSE, blake3_hash,
        seal_audit_frame_64b,
    };
    use kolibry_core::{Trit, ospop_pack5_row};
    use std::fs;
    use std::io;
    use std::path::{Path, PathBuf};

    /// Encode a balanced-ternary matrix into a witness-sealed `OSPOP1` base-243 `pack5` capsule.
    pub fn encode_ospop_capsule(
        key: &[u8; 32],
        trits: &[Trit],
        rows: u32,
        cols: u32,
        scale_q16: i32,
        parent_sphist: [u8; 24],
    ) -> Result<Vec<u8>, &'static str> {
        let total = (rows as usize)
            .checked_mul(cols as usize)
            .ok_or("shape overflow")?;
        if trits.len() != total {
            return Err("trits slice length does not match rows * cols");
        }
        let stride = (cols as usize).div_ceil(5);
        let payload_len = (rows as usize) * stride;
        let mut payload = vec![0u8; payload_len];

        for r in 0..rows as usize {
            let src = &trits[r * cols as usize..(r + 1) * cols as usize];
            let dst = &mut payload[r * stride..(r + 1) * stride];
            ospop_pack5_row(src, dst);
        }

        let digest = blake3_hash(&payload);
        let bfp64_fold = u64::from_le_bytes([
            digest[0], digest[1], digest[2], digest[3], digest[4], digest[5], digest[6], digest[7],
        ]);
        let frame = seal_audit_frame_64b(
            key,
            FrameParams {
                op: SpherepopOp::Collapse,
                worker_mask: WORKER_ENGRAM | WORKER_SPARSE,
                origin_gen: GEN_DIRECT,
                toss_freedom: 1,
                scale_q8: (scale_q16 >> 8).clamp(i16::MIN as i32, i16::MAX as i32) as i16,
                bfp64_fold,
                parent_sphist,
            },
        );

        let mut out = Vec::with_capacity(OSPOP_CAPSULE_HEADER_BYTES + payload.len());
        out.extend_from_slice(&OSPOP_CAPSULE_MAGIC);
        out.extend_from_slice(&frame.to_le_bytes());
        out.extend_from_slice(&rows.to_le_bytes());
        out.extend_from_slice(&cols.to_le_bytes());
        out.extend_from_slice(&scale_q16.to_le_bytes());
        out.extend_from_slice(&payload);
        Ok(out)
    }

    /// Synthesize a Hermes-compatible `SKILL.md` markdown card from a `gen=0` compacted trace.
    pub fn synthesize_skill_md(
        skill_name: &str,
        description: &str,
        trace: &CompactedTrace,
        witness_seal: &[u8; 24],
    ) -> String {
        let seal_hex = hex_encode(witness_seal);
        let raw_hex = hex_encode(&trace.metrics.raw_digest_24);
        let comp_hex = hex_encode(&trace.metrics.compacted_digest_24);
        let keep_pct = (trace.metrics.keep_ratio_q16 as f64) / 65536.0 * 100.0;
        let recall_pct = (trace.metrics.t_crit_recall_q16 as f64) / 65536.0 * 100.0;

        format!(
            "---\n\
name: {skill_name}\n\
description: {description}\n\
origin_gen: 0\n\
witness_seal: {seal_hex}\n\
raw_digest: {raw_hex}\n\
compacted_digest: {comp_hex}\n\
---\n\n\
# {skill_name}\n\n\
Exported by **Aristotele** from `origin_gen = 0` compacted execution logs (lossy heuristic compaction; review before reuse).\n\n\
- **Compression:** `{}` -> `{}` bytes ({keep_pct:.1}% kept; heuristic token recall {recall_pct:.1}%)\n\
- **Exit Code:** `{}`\n\
- **Audit Seal (`0x62`):** `{seal_hex}`\n\n\
## Compacted Procedure Log\n\n\
```text\n\
{}\
```\n",
            trace.metrics.raw_bytes,
            trace.metrics.kept_bytes,
            trace.metrics.exit_code,
            trace.compacted_text,
        )
    }

    /// Export a trace bundle (`SKILL.md`, `trajectories.jsonl`, and `<skill>.ospop` `1.60-bpw` `pack5` capsule).
    pub fn export_hive_rl_bundle(
        out_dir: &Path,
        key: &[u8; 32],
        skill_name: &str,
        trace: &CompactedTrace,
        parent_sphist: [u8; 24],
    ) -> io::Result<(PathBuf, PathBuf)> {
        fs::create_dir_all(out_dir)?;

        // Derive a deterministic 8x40 (320-trit, 64-byte pack5) capsule fingerprint from the trace digest.
        let mut trits = Vec::with_capacity(320);
        for i in 0..320usize {
            let b = trace.metrics.compacted_digest_24[i % 24];
            let t = match (b.wrapping_add(i as u8)) % 3 {
                0 => Trit::Neg,
                1 => Trit::Zero,
                _ => Trit::Pos,
            };
            trits.push(t);
        }

        let capsule_bytes = encode_ospop_capsule(key, &trits, 8, 40, 256, parent_sphist)
            .map_err(io::Error::other)?;
        let capsule_path = out_dir.join(format!("{skill_name}.ospop"));
        fs::write(&capsule_path, capsule_bytes)?;

        let skill_md = synthesize_skill_md(
            skill_name,
            "Direct execution (`origin_gen = 0`) compacted workflow log.",
            trace,
            &parent_sphist,
        );
        let skill_path = out_dir.join("SKILL.md");
        fs::write(&skill_path, skill_md)?;

        // Also emit ShareGPT / Atropos / Megatron-Core compatible JSONL trajectory (`origin_gen: 0` only).
        let traj_path = out_dir.join("trajectories.jsonl");
        let seal_hex = hex_encode(&parent_sphist);
        let traj_line = format!(
            "{{\"origin_gen\":0,\"witness_seal\":\"{seal_hex}\",\"skill\":\"{}\",\"conversations\":[{{\"from\":\"human\",\"value\":\"{}\"}},{{\"from\":\"gpt\",\"value\":\"{}\"}}]}}\n",
            escape_json_str(skill_name),
            escape_json_str(skill_name),
            escape_json_str(&trace.compacted_text),
        );
        fs::write(&traj_path, traj_line)?;

        Ok((skill_path, capsule_path))
    }

    fn escape_json_str(s: &str) -> String {
        let mut out = String::with_capacity(s.len());
        for ch in s.chars() {
            match ch {
                '"' => out.push_str("\\\""),
                '\\' => out.push_str("\\\\"),
                '\n' => out.push_str("\\n"),
                '\r' => out.push_str("\\r"),
                '\t' => out.push_str("\\t"),
                c if (c as u32) < 0x20 => {}
                c => out.push(c),
            }
        }
        out
    }

    fn hex_encode(bytes: &[u8]) -> String {
        const HEX: &[u8; 16] = b"0123456789abcdef";
        let mut s = String::with_capacity(bytes.len() * 2);
        for &b in bytes {
            s.push(HEX[(b >> 4) as usize] as char);
            s.push(HEX[(b & 0x0F) as usize] as char);
        }
        s
    }
}

#[cfg(feature = "std")]
pub use host_impl::{encode_ospop_capsule, export_hive_rl_bundle, synthesize_skill_md};

#[cfg(all(test, feature = "std"))]
mod tests {
    use super::*;
    use crate::kompress::{TraceEpisode, compact_episode};
    use kolibry_core::Trit;

    #[test]
    fn ospop_capsule_and_skill_export_roundtrip() {
        let key = [0x55u8; 32];
        let trits = vec![Trit::Pos; 8 * 40];
        let blob = encode_ospop_capsule(&key, &trits, 8, 40, 512, [0x77u8; 24]).unwrap();
        let hdr = verify_ospop_capsule(&key, &blob).unwrap();
        assert_eq!(hdr.rows, 8);
        assert_eq!(hdr.cols, 40);
        assert_eq!(hdr.scale_q16, 512);
        assert_eq!(hdr.frame.origin_gen, 0);

        let ep = TraceEpisode {
            episode_id: 9,
            origin_gen: 0,
            witness_valid: true,
            exit_code: 0,
            prompt: "verify capsule",
            logs: "ok exit=0",
            tool_calls: "kolibry_eval 64x128",
            reasoning: "short note",
        };
        let compacted = compact_episode(&ep).unwrap();
        let tmp = std::env::temp_dir().join(format!("aristotele_hiverl_{}", std::process::id()));
        let (skill_p, cap_p) =
            export_hive_rl_bundle(&tmp, &key, "beehive-probe", &compacted, [0x11u8; 24]).unwrap();
        let cap_bytes = std::fs::read(&cap_p).unwrap();
        assert!(verify_ospop_capsule(&key, &cap_bytes).is_ok());

        // Mutating any payload byte must be caught via PayloadDigestMismatch.
        let mut tampered_payload = cap_bytes.clone();
        tampered_payload[OSPOP_CAPSULE_HEADER_BYTES] ^= 0xFF;
        assert_eq!(
            verify_ospop_capsule(&key, &tampered_payload),
            Err(CapsuleError::PayloadDigestMismatch)
        );

        let skill_txt = std::fs::read_to_string(&skill_p).unwrap();
        assert!(skill_txt.contains("origin_gen: 0"));
        let _ = std::fs::remove_dir_all(&tmp);
    }
}
