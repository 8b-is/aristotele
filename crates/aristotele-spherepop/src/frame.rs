//! 64-byte `0x62`-gated `BeehiveLitanyFrame64` wire envelope (`#![no_std]`).

use crate::blake3::{ct_eq_24, keyed_mac_24};

/// Mandatory gate magic byte (`0x62`, lowercase ASCII `'b'` for BeeHive / wupz litany).
pub const GATE_MAGIC: u8 = 0x62;

/// Worker bitmasks recorded in `BeehiveLitanyFrame64::worker_mask`.
pub const WORKER_LATENT: u8 = 1 << 0;
pub const WORKER_ENGRAM: u8 = 1 << 1;
pub const WORKER_SPARSE: u8 = 1 << 2;
pub const WORKER_GEMMA: u8 = 1 << 3;
pub const WORKER_LL: u8 = 1 << 4;

/// Four irreversible Spherepop calculus primitives.
#[repr(u8)]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum SpherepopOp {
    /// Commit to a worker or tool branch.
    Pop = 0x01,
    /// Log inadmissibility while leaving world state unchanged.
    Refuse = 0x02,
    /// Couple active orthogonal BeeHive streams at `F_TOSS = 4`.
    Bind = 0x03,
    /// Project final settled witness at `F_TOSS = 1`.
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

/// Parameters for sealing a [`BeehiveLitanyFrame64`] via [`seal_litany_wire_64b`].
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub struct FrameParams {
    pub op: SpherepopOp,
    pub worker_mask: u8,
    pub origin_gen: u8,
    pub toss_freedom: u16,
    pub scale_q16: i16,
    pub bfp64_fold: u64,
    pub parent_sphist: [u8; 24],
}

/// Cache-line-aligned 64-byte Spherepop/wupz wire seal shared across all Aristotele workers.
#[repr(C, align(64))]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub struct BeehiveLitanyFrame64 {
    pub gate_magic: u8,
    pub op: SpherepopOp,
    pub worker_mask: u8,
    pub origin_gen: u8,
    pub toss_freedom: u16,
    pub scale_q16: i16,
    pub bfp64_fold: u64,
    pub parent_sphist: [u8; 24],
    pub witness_seal: [u8; 24],
}

const _: () = assert!(core::mem::size_of::<BeehiveLitanyFrame64>() == 64);
const _: () = assert!(core::mem::align_of::<BeehiveLitanyFrame64>() == 64);

impl BeehiveLitanyFrame64 {
    /// Serialize the frame to canonical little-endian 64-byte wire format.
    pub fn to_le_bytes(&self) -> [u8; 64] {
        let mut out = [0u8; 64];
        out[0] = self.gate_magic;
        out[1] = self.op as u8;
        out[2] = self.worker_mask;
        out[3] = self.origin_gen;
        out[4..6].copy_from_slice(&self.toss_freedom.to_le_bytes());
        out[6..8].copy_from_slice(&self.scale_q16.to_le_bytes());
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
        let scale_q16 = i16::from_le_bytes([bytes[6], bytes[7]]);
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
            scale_q16,
            bfp64_fold,
            parent_sphist,
            witness_seal,
        })
    }
}

/// Seal a 64-byte `0x62` Beehive Litany frame with a keyed BLAKE3 MAC over bytes `0..40`.
pub fn seal_litany_wire_64b(key: &[u8; 32], params: FrameParams) -> BeehiveLitanyFrame64 {
    let mut frame = BeehiveLitanyFrame64 {
        gate_magic: GATE_MAGIC,
        op: params.op,
        worker_mask: params.worker_mask,
        origin_gen: params.origin_gen,
        toss_freedom: params.toss_freedom,
        scale_q16: params.scale_q16,
        bfp64_fold: params.bfp64_fold,
        parent_sphist: params.parent_sphist,
        witness_seal: [0u8; 24],
    };
    let wire = frame.to_le_bytes();
    frame.witness_seal = keyed_mac_24(key, &wire[..40]);
    frame
}

/// Verify gate magic (`0x62`) and constant-time keyed BLAKE3 `witness_seal`.
pub fn verify_litany_wire_64b(key: &[u8; 32], frame: &BeehiveLitanyFrame64) -> bool {
    if frame.gate_magic != GATE_MAGIC {
        return false;
    }
    let wire = frame.to_le_bytes();
    let expected = keyed_mac_24(key, &wire[..40]);
    ct_eq_24(&frame.witness_seal, &expected)
}

/// 4-way XORFold bitplane digest over `u64` words.
pub fn bfp64_xorfold(words: &[u64]) -> u64 {
    let mut lanes = [0u64; 4];
    for (idx, &w) in words.iter().enumerate() {
        let lane = idx & 3;
        lanes[lane] ^= w.rotate_left(((idx * 13) & 63) as u32);
    }
    lanes[0]
        ^ lanes[1].rotate_left(17)
        ^ lanes[2].rotate_left(33)
        ^ lanes[3].rotate_left(49)
        ^ (words.len() as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wire_frame_roundtrip_and_tamper_detection() {
        let key = [0xA5u8; 32];
        let fold = bfp64_xorfold(&[0xDEAD_BEEF_CAFE_BABE, 0x0123_4567_89AB_CDEF, 42]);
        let mut frame = seal_litany_wire_64b(
            &key,
            FrameParams {
                op: SpherepopOp::Collapse,
                worker_mask: WORKER_LATENT | WORKER_ENGRAM | WORKER_SPARSE,
                origin_gen: 0,
                toss_freedom: 1,
                scale_q16: 128,
                bfp64_fold: fold,
                parent_sphist: [0x33u8; 24],
            },
        );
        assert!(verify_litany_wire_64b(&key, &frame));

        let wire = frame.to_le_bytes();
        let decoded = BeehiveLitanyFrame64::from_le_bytes(&wire).unwrap();
        assert_eq!(decoded, frame);

        // Tampering any header field invalidates witness verification.
        frame.toss_freedom = 2;
        assert!(!verify_litany_wire_64b(&key, &frame));

        frame.toss_freedom = 1;
        frame.gate_magic = 0x63;
        assert!(!verify_litany_wire_64b(&key, &frame));
        let bad_wire = frame.to_le_bytes();
        assert!(BeehiveLitanyFrame64::from_le_bytes(&bad_wire).is_none());
    }
}
