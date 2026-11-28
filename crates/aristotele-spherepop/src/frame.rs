//! 64-byte `0x62`-tagged [`AuditFrame64`] fixed-size wire envelope (`#![no_std]`).
//!
//! Wire format and guarantees:
//! - [`GATE_MAGIC`] (`0x62`) is a protocol discriminator byte (not a security control).
//! - `#[repr(C, align(64))]` provides in-memory cache-line alignment; canonical wire serialization
//!   across platforms is strictly via [`AuditFrame64::to_le_bytes`] and [`AuditFrame64::from_le_bytes`].
//! - This 64-byte header does not carry full payloads; payloads are stored separately and bound
//!   in [`crate::sphist::SphistRecord`] via a 192-bit BLAKE3 `payload_hash` and `payload_len`.
//! - `witness_seal` is a 192-bit keyed BLAKE3 MAC over header bytes `0..40` using a local key,
//!   providing local integrity detection (not authorization or proof of semantic correctness).

use crate::blake3::{Hasher as Blake3Hasher, ct_eq_24, keyed_mac_24};

/// Wire protocol discriminator byte (`0x62`, lowercase ASCII `'b'`); not a security boundary.
pub const GATE_MAGIC: u8 = 0x62;

/// Signed Q7.8 fixed-point unit (`1.0 == 256`, stored in `i16`).
pub const Q8_ONE: i16 = 256;

/// Provenance counter value for direct (non-self-summarized) execution traces.
pub const GEN_DIRECT: u8 = 0;

/// Saturated upper bound for 8-bit lineage generation counters (`255`, never wraps to `0`).
pub const GEN_SATURATED: u8 = u8::MAX;

/// Saturating increment for 8-bit lineage counters so generation `255` never wraps back to `0`.
#[inline]
pub const fn next_origin_gen(origin_gen: u8) -> u8 {
    origin_gen.saturating_add(1)
}

/// Worker bitmasks recorded in `AuditFrame64::worker_mask`.
pub const WORKER_LATENT: u8 = 1 << 0;
pub const WORKER_ENGRAM: u8 = 1 << 1;
pub const WORKER_SPARSE: u8 = 1 << 2;
pub const WORKER_GEMMA: u8 = 1 << 3;
pub const WORKER_LL: u8 = 1 << 4;

/// Four audit-log operation opcodes (`SpherepopOp`).
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum SpherepopOp {
    /// Record selection of a routing lane or tool branch.
    Pop = 0x01,
    /// Log a policy or admissibility refusal while keeping tracked state hash unchanged.
    Refuse = 0x02,
    /// Record multi-lane binding tick at heuristic plateau `F_TOSS = 4`.
    Bind = 0x03,
    /// Record terminal execution entry at `F_TOSS = 1`.
    Collapse = 0x04,
}

impl SpherepopOp {
    #[inline]
    pub const fn from_u8(v: u8) -> Option<Self> {
        match v {
            0x01 => Some(Self::Pop),
            0x02 => Some(Self::Refuse),
            0x03 => Some(Self::Bind),
            0x04 => Some(Self::Collapse),
            _ => None,
        }
    }

    #[inline]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pop => "POP",
            Self::Refuse => "REFUSE",
            Self::Bind => "BIND",
            Self::Collapse => "COLLAPSE",
        }
    }
}

/// Parameters for sealing an [`AuditFrame64`] via [`seal_audit_frame_64b`].
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub struct FrameParams {
    pub op: SpherepopOp,
    pub worker_mask: u8,
    pub origin_gen: u8,
    pub toss_freedom: u16,
    /// Signed Q7.8 fixed-point scale factor (`256 == 1.0`).
    pub scale_q8: i16,
    /// 64-bit truncated BLAKE3 telemetry digest (not a 256-bit collision-resistant commitment).
    pub bfp64_fold: u64,
    pub parent_sphist: [u8; 24],
}

/// Cache-line-aligned 64-byte audit header frame (`to_le_bytes` defines canonical wire encoding).
#[repr(C, align(64))]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub struct AuditFrame64 {
    pub gate_magic: u8,
    pub op: SpherepopOp,
    pub worker_mask: u8,
    pub origin_gen: u8,
    pub toss_freedom: u16,
    /// Signed Q7.8 fixed-point scale factor (`256 == 1.0`).
    pub scale_q8: i16,
    /// 64-bit truncated BLAKE3 telemetry digest (`state_digest_u64`).
    pub bfp64_fold: u64,
    pub parent_sphist: [u8; 24],
    pub witness_seal: [u8; 24],
}

/// Backward-compatible type alias for [`AuditFrame64`].
pub type BeehiveLitanyFrame64 = AuditFrame64;

const _: () = assert!(core::mem::size_of::<AuditFrame64>() == 64);
const _: () = assert!(core::mem::align_of::<AuditFrame64>() == 64);

impl AuditFrame64 {
    /// Serialize the frame to canonical little-endian 64-byte wire format.
    pub fn to_le_bytes(&self) -> [u8; 64] {
        let mut out = [0u8; 64];
        out[0] = self.gate_magic;
        out[1] = self.op as u8;
        out[2] = self.worker_mask;
        out[3] = self.origin_gen;
        out[4..6].copy_from_slice(&self.toss_freedom.to_le_bytes());
        out[6..8].copy_from_slice(&self.scale_q8.to_le_bytes());
        out[8..16].copy_from_slice(&self.bfp64_fold.to_le_bytes());
        out[16..40].copy_from_slice(&self.parent_sphist);
        out[40..64].copy_from_slice(&self.witness_seal);
        out
    }

    /// Decode a canonical 64-byte wire frame, rejecting bad `gate_magic` or unknown opcode.
    pub fn from_le_bytes(bytes: &[u8; 64]) -> Option<Self> {
        if bytes[0] != GATE_MAGIC {
            return None;
        }
        let op = SpherepopOp::from_u8(bytes[1])?;
        let toss_freedom = u16::from_le_bytes([bytes[4], bytes[5]]);
        let scale_q8 = i16::from_le_bytes([bytes[6], bytes[7]]);
        let bfp64_fold = u64::from_le_bytes([
            bytes[8], bytes[9], bytes[10], bytes[11], bytes[12], bytes[13], bytes[14], bytes[15],
        ]);
        let mut parent_sphist = [0u8; 24];
        let mut witness_seal = [0u8; 24];
        parent_sphist.copy_from_slice(&bytes[16..40]);
        witness_seal.copy_from_slice(&bytes[40..64]);
        Some(Self {
            gate_magic: bytes[0],
            op,
            worker_mask: bytes[2],
            origin_gen: bytes[3],
            toss_freedom,
            scale_q8,
            bfp64_fold,
            parent_sphist,
            witness_seal,
        })
    }
}

/// Seal a 64-byte `AuditFrame64` header with a 192-bit keyed BLAKE3 MAC over bytes `0..40`.
pub fn seal_audit_frame_64b(key: &[u8; 32], params: FrameParams) -> AuditFrame64 {
    let mut frame = AuditFrame64 {
        gate_magic: GATE_MAGIC,
        op: params.op,
        worker_mask: params.worker_mask,
        origin_gen: params.origin_gen,
        toss_freedom: params.toss_freedom,
        scale_q8: params.scale_q8,
        bfp64_fold: params.bfp64_fold,
        parent_sphist: params.parent_sphist,
        witness_seal: [0u8; 24],
    };
    let wire = frame.to_le_bytes();
    frame.witness_seal = keyed_mac_24(key, &wire[..40]);
    frame
}

/// Verify wire tag (`0x62`) and constant-time keyed BLAKE3 MAC over bytes `0..40`.
pub fn verify_audit_frame_64b(key: &[u8; 32], frame: &AuditFrame64) -> bool {
    if frame.gate_magic != GATE_MAGIC {
        return false;
    }
    let wire = frame.to_le_bytes();
    let expected = keyed_mac_24(key, &wire[..40]);
    ct_eq_24(&frame.witness_seal, &expected)
}

/// Compatibility alias for [`seal_audit_frame_64b`].
#[inline]
pub fn seal_litany_wire_64b(key: &[u8; 32], params: FrameParams) -> AuditFrame64 {
    seal_audit_frame_64b(key, params)
}

/// Compatibility alias for [`verify_audit_frame_64b`].
#[inline]
pub fn verify_litany_wire_64b(key: &[u8; 32], frame: &AuditFrame64) -> bool {
    verify_audit_frame_64b(key, frame)
}

/// Domain-separated 64-bit truncated BLAKE3 telemetry fingerprint over `u64` words.
///
/// Order-sensitive and immune to XOR pair cancellation (`[x, x] != []`), though truncated to 64 bits
/// for telemetry rather than replacing full 192/256-bit payload hashes.
pub fn state_digest_u64(words: &[u64]) -> u64 {
    let mut h = Blake3Hasher::new();
    h.update(b"ARISTOTELE::STATE_DIGEST::v1");
    h.update(&(words.len() as u64).to_le_bytes());
    for &w in words {
        h.update(&w.to_le_bytes());
    }
    let out = h.finalize();
    u64::from_le_bytes([out[0], out[1], out[2], out[3], out[4], out[5], out[6], out[7]])
}

/// Compatibility alias delegating to domain-separated [`state_digest_u64`].
#[inline]
pub fn bfp64_xorfold(words: &[u64]) -> u64 {
    state_digest_u64(words)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wire_frame_roundtrip_and_tamper_detection() {
        let key = [0xA5u8; 32];
        let fold = state_digest_u64(&[0xDEAD_BEEF_CAFE_BABE, 0x0123_4567_89AB_CDEF, 42]);
        let mut frame = seal_audit_frame_64b(
            &key,
            FrameParams {
                op: SpherepopOp::Collapse,
                worker_mask: WORKER_LATENT | WORKER_ENGRAM | WORKER_SPARSE,
                origin_gen: GEN_DIRECT,
                toss_freedom: 1,
                scale_q8: Q8_ONE,
                bfp64_fold: fold,
                parent_sphist: [0x33u8; 24],
            },
        );
        assert!(verify_audit_frame_64b(&key, &frame));

        let wire = frame.to_le_bytes();
        let decoded = AuditFrame64::from_le_bytes(&wire).unwrap();
        assert_eq!(decoded, frame);

        // Tampering any header field invalidates MAC verification.
        frame.toss_freedom = 2;
        assert!(!verify_audit_frame_64b(&key, &frame));

        frame.toss_freedom = 1;
        frame.gate_magic = 0x63;
        assert!(!verify_audit_frame_64b(&key, &frame));
        let bad_wire = frame.to_le_bytes();
        assert!(AuditFrame64::from_le_bytes(&bad_wire).is_none());
    }

    #[test]
    fn origin_gen_saturates_and_digest_avoids_xor_flaws() {
        assert_eq!(next_origin_gen(254), 255);
        assert_eq!(next_origin_gen(GEN_SATURATED), GEN_SATURATED);
        assert_ne!(state_digest_u64(&[1, 2]), state_digest_u64(&[2, 1]));
        assert_ne!(state_digest_u64(&[0xDEAD, 0xDEAD]), state_digest_u64(&[]));
    }
}
