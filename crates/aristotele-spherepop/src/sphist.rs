//! Append-only `SPHIST/1` hash-chained audit log (`#![no_std]` + optional `std` WAL).
//!
//! Records execution and policy events in sequential append order. Ordering in an append-only
//! log records sequence lineage rather than establishing semantic causal validity, and
//! [`SphistLedger::replay_verify`] / [`replay_slice`] verify local log structure, keyed MACs,
//! and payload hashes rather than reproducing external filesystem or network side effects.

use crate::blake3::{ct_eq_24, hash_24};
use crate::frame::{
    AuditFrame64, FrameParams, SpherepopOp, seal_audit_frame_64b, verify_audit_frame_64b,
};

/// 8-byte binary header magic for persistent `SPHIST/1` write-ahead logs.
pub const SPHIST_MAGIC: [u8; 8] = *b"SPHIST/1";

/// Fixed byte length of a serialized [`SphistRecord`].
pub const SPHIST_RECORD_BYTES: usize = 108;

/// A single append-only audit entry in `SPHIST/1`.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub struct SphistRecord {
    pub seq: u64,
    pub timestamp_ms: u64,
    pub frame: AuditFrame64,
    pub payload_hash: [u8; 24],
    pub payload_len: u32,
}

impl SphistRecord {
    /// Serialize to canonical 108-byte little-endian layout.
    pub fn to_le_bytes(&self) -> [u8; SPHIST_RECORD_BYTES] {
        let mut out = [0u8; SPHIST_RECORD_BYTES];
        out[0..8].copy_from_slice(&self.seq.to_le_bytes());
        out[8..16].copy_from_slice(&self.timestamp_ms.to_le_bytes());
        out[16..80].copy_from_slice(&self.frame.to_le_bytes());
        out[80..104].copy_from_slice(&self.payload_hash);
        out[104..108].copy_from_slice(&self.payload_len.to_le_bytes());
        out
    }

    /// Deserialize from canonical 108-byte little-endian layout.
    pub fn from_le_bytes(bytes: &[u8; SPHIST_RECORD_BYTES]) -> Option<Self> {
        let seq = u64::from_le_bytes([
            bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
        ]);
        let timestamp_ms = u64::from_le_bytes([
            bytes[8], bytes[9], bytes[10], bytes[11], bytes[12], bytes[13], bytes[14], bytes[15],
        ]);
        let mut frame_bytes = [0u8; 64];
        frame_bytes.copy_from_slice(&bytes[16..80]);
        let frame = AuditFrame64::from_le_bytes(&frame_bytes)?;
        let mut payload_hash = [0u8; 24];
        payload_hash.copy_from_slice(&bytes[80..104]);
        let payload_len = u32::from_le_bytes([bytes[104], bytes[105], bytes[106], bytes[107]]);
        Some(Self {
            seq,
            timestamp_ms,
            frame,
            payload_hash,
            payload_len,
        })
    }
}

/// Errors returned by [`SphistLedger`] and WAL replay verification.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum SphistError {
    LedgerFull,
    CollapseRequiresFreedomOne { toss_freedom: u16 },
    InvalidSequence { expected: u64, got: u64 },
    InvalidParentLink { seq: u64 },
    InvalidWitnessSeal { seq: u64 },
    AuditHeadMismatch,
    WorldStateMismatch,
}

/// Deterministic summary produced by replaying a `SPHIST/1` event log.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub struct ReplaySummary {
    pub events: usize,
    pub committed_ops: u64,
    pub refused_ops: u64,
    pub collapse_count: u64,
    pub origin_zero_collapses: u64,
    pub audit_head: [u8; 24],
    pub world_state_hash: [u8; 24],
}

#[inline]
fn initial_genesis_hash(tag: &[u8]) -> [u8; 24] {
    hash_24(tag)
}

#[inline]
fn advance_hash(prev: &[u8; 24], frame: &AuditFrame64, payload_hash: &[u8; 24]) -> [u8; 24] {
    let mut buf = [0u8; 24 + 64 + 24];
    buf[..24].copy_from_slice(prev);
    buf[24..88].copy_from_slice(&frame.to_le_bytes());
    buf[88..112].copy_from_slice(payload_hash);
    hash_24(&buf)
}

/// Append-only `SPHIST/1` audit log (`audit_head` / `world_state_hash`):
/// zero-allocation fixed array under `#![no_std]`, heap `Vec` under `std` to avoid stack frames.
pub struct SphistLedger<const MAX_EVENTS: usize> {
    #[cfg(not(feature = "std"))]
    records: [Option<SphistRecord>; MAX_EVENTS],
    #[cfg(not(feature = "std"))]
    len: usize,
    #[cfg(feature = "std")]
    records: Vec<SphistRecord>,
    audit_head: [u8; 24],
    world_state_hash: [u8; 24],
    committed_ops: u64,
    refused_ops: u64,
    collapse_count: u64,
}

impl<const MAX_EVENTS: usize> Default for SphistLedger<MAX_EVENTS> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const MAX_EVENTS: usize> SphistLedger<MAX_EVENTS> {
    pub fn new() -> Self {
        Self {
            #[cfg(not(feature = "std"))]
            records: [None; MAX_EVENTS],
            #[cfg(not(feature = "std"))]
            len: 0,
            #[cfg(feature = "std")]
            records: Vec::new(),
            audit_head: initial_genesis_hash(b"SPHIST/1::AUDIT"),
            world_state_hash: initial_genesis_hash(b"SPHIST/1::WORLD"),
            committed_ops: 0,
            refused_ops: 0,
            collapse_count: 0,
        }
    }

    pub fn len(&self) -> usize {
        #[cfg(not(feature = "std"))]
        {
            self.len
        }
        #[cfg(feature = "std")]
        {
            self.records.len()
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn audit_head(&self) -> [u8; 24] {
        self.audit_head
    }

    pub fn world_state_hash(&self) -> [u8; 24] {
        self.world_state_hash
    }

    pub fn committed_ops(&self) -> u64 {
        self.committed_ops
    }

    pub fn refused_ops(&self) -> u64 {
        self.refused_ops
    }

    pub fn collapse_count(&self) -> u64 {
        self.collapse_count
    }

    #[cfg(not(feature = "std"))]
    pub fn records(&self) -> impl Iterator<Item = &SphistRecord> {
        self.records[..self.len].iter().flatten()
    }

    #[cfg(feature = "std")]
    pub fn records(&self) -> impl Iterator<Item = &SphistRecord> {
        self.records.iter()
    }

    /// Append a new log entry, sealing an `AuditFrame64` chained to `audit_head`.
    ///
    /// Note: `params.parent_sphist` is overwritten with the current `audit_head` to
    /// preserve sequential hash chaining across append operations.
    pub fn append(
        &mut self,
        key: &[u8; 32],
        mut params: FrameParams,
        timestamp_ms: u64,
        payload: &[u8],
    ) -> Result<SphistRecord, SphistError> {
        let cur_len = self.len();
        if cur_len >= MAX_EVENTS {
            return Err(SphistError::LedgerFull);
        }
        if params.op == SpherepopOp::Collapse && params.toss_freedom != 1 {
            return Err(SphistError::CollapseRequiresFreedomOne {
                toss_freedom: params.toss_freedom,
            });
        }

        params.parent_sphist = self.audit_head;
        let frame = seal_audit_frame_64b(key, params);
        let payload_hash = hash_24(payload);
        let record = SphistRecord {
            seq: cur_len as u64,
            timestamp_ms,
            frame,
            payload_hash,
            payload_len: payload.len().min(u32::MAX as usize) as u32,
        };

        self.audit_head = advance_hash(&self.audit_head, &frame, &payload_hash);
        match frame.op {
            SpherepopOp::Refuse => {
                // World state must remain strictly invariant under REFUSE.
                self.refused_ops += 1;
            }
            SpherepopOp::Pop | SpherepopOp::Bind => {
                self.world_state_hash =
                    advance_hash(&self.world_state_hash, &frame, &payload_hash);
                self.committed_ops += 1;
            }
            SpherepopOp::Collapse => {
                self.world_state_hash =
                    advance_hash(&self.world_state_hash, &frame, &payload_hash);
                self.committed_ops += 1;
                self.collapse_count += 1;
            }
        }

        #[cfg(not(feature = "std"))]
        {
            self.records[self.len] = Some(record);
            self.len += 1;
        }
        #[cfg(feature = "std")]
        {
            self.records.push(record);
        }
        Ok(record)
    }

    /// Deterministically replay all recorded entries from genesis and verify local `0x62` MAC seals.
    pub fn replay_verify(&self, key: &[u8; 32]) -> Result<ReplaySummary, SphistError> {
        let mut expected_audit = initial_genesis_hash(b"SPHIST/1::AUDIT");
        let mut expected_world = initial_genesis_hash(b"SPHIST/1::WORLD");
        let mut committed_ops = 0u64;
        let mut refused_ops = 0u64;
        let mut collapse_count = 0u64;
        let mut origin_zero_collapses = 0u64;

        for (idx, rec) in self.records().enumerate() {
            let expected_seq = idx as u64;
            if rec.seq != expected_seq {
                return Err(SphistError::InvalidSequence {
                    expected: expected_seq,
                    got: rec.seq,
                });
            }
            if !ct_eq_24(&rec.frame.parent_sphist, &expected_audit) {
                return Err(SphistError::InvalidParentLink { seq: rec.seq });
            }
            if !verify_audit_frame_64b(key, &rec.frame) {
                return Err(SphistError::InvalidWitnessSeal { seq: rec.seq });
            }
            if rec.frame.op == SpherepopOp::Collapse && rec.frame.toss_freedom != 1 {
                return Err(SphistError::CollapseRequiresFreedomOne {
                    toss_freedom: rec.frame.toss_freedom,
                });
            }

            expected_audit = advance_hash(&expected_audit, &rec.frame, &rec.payload_hash);
            match rec.frame.op {
                SpherepopOp::Refuse => refused_ops += 1,
                SpherepopOp::Pop | SpherepopOp::Bind => {
                    expected_world = advance_hash(&expected_world, &rec.frame, &rec.payload_hash);
                    committed_ops += 1;
                }
                SpherepopOp::Collapse => {
                    expected_world = advance_hash(&expected_world, &rec.frame, &rec.payload_hash);
                    committed_ops += 1;
                    collapse_count += 1;
                    if rec.frame.origin_gen == 0 {
                        origin_zero_collapses += 1;
                    }
                }
            }
        }

        if !ct_eq_24(&expected_audit, &self.audit_head) {
            return Err(SphistError::AuditHeadMismatch);
        }
        if !ct_eq_24(&expected_world, &self.world_state_hash) {
            return Err(SphistError::WorldStateMismatch);
        }

        Ok(ReplaySummary {
            events: self.len(),
            committed_ops,
            refused_ops,
            collapse_count,
            origin_zero_collapses,
            audit_head: expected_audit,
            world_state_hash: expected_world,
        })
    }

    /// Resume ledger state monotonically from previously persisted verified entries.
    pub fn hydrate_from_verified(
        &mut self,
        entries: &[(SphistRecord, &[u8])],
        key: &[u8; 32],
    ) -> Result<ReplaySummary, SphistError> {
        if !self.is_empty() {
            return Err(SphistError::InvalidSequence {
                expected: 0,
                got: self.len() as u64,
            });
        }
        #[cfg(not(feature = "std"))]
        if entries.len() > MAX_EVENTS {
            return Err(SphistError::LedgerFull);
        }

        let summary = replay_slice(key, entries)?;
        for (rec, _) in entries {
            #[cfg(not(feature = "std"))]
            {
                self.records[self.len] = Some(*rec);
                self.len += 1;
            }
            #[cfg(feature = "std")]
            {
                self.records.push(*rec);
            }
        }
        self.audit_head = summary.audit_head;
        self.world_state_hash = summary.world_state_hash;
        self.committed_ops = summary.committed_ops;
        self.refused_ops = summary.refused_ops;
        self.collapse_count = summary.collapse_count;
        Ok(summary)
    }
}

/// Replay an arbitrary slice of decoded `SPHIST/1` records and payloads without fixed capacity.
pub fn replay_slice(
    key: &[u8; 32],
    entries: &[(SphistRecord, &[u8])],
) -> Result<ReplaySummary, SphistError> {
    let mut audit_head = initial_genesis_hash(b"SPHIST/1::AUDIT");
    let mut world_state_hash = initial_genesis_hash(b"SPHIST/1::WORLD");
    let mut committed_ops = 0u64;
    let mut refused_ops = 0u64;
    let mut collapse_count = 0u64;
    let mut origin_zero_collapses = 0u64;

    for (idx, (rec, payload)) in entries.iter().enumerate() {
        let expected_seq = idx as u64;
        if rec.seq != expected_seq {
            return Err(SphistError::InvalidSequence {
                expected: expected_seq,
                got: rec.seq,
            });
        }
        if !ct_eq_24(&rec.frame.parent_sphist, &audit_head) {
            return Err(SphistError::InvalidParentLink { seq: rec.seq });
        }
        if !verify_audit_frame_64b(key, &rec.frame) {
            return Err(SphistError::InvalidWitnessSeal { seq: rec.seq });
        }
        let ph = hash_24(payload);
        if !ct_eq_24(&ph, &rec.payload_hash) {
            return Err(SphistError::InvalidWitnessSeal { seq: rec.seq });
        }
        if rec.frame.op == SpherepopOp::Collapse && rec.frame.toss_freedom != 1 {
            return Err(SphistError::CollapseRequiresFreedomOne {
                toss_freedom: rec.frame.toss_freedom,
            });
        }

        audit_head = advance_hash(&audit_head, &rec.frame, &rec.payload_hash);
        match rec.frame.op {
            SpherepopOp::Refuse => refused_ops += 1,
            SpherepopOp::Pop | SpherepopOp::Bind => {
                world_state_hash = advance_hash(&world_state_hash, &rec.frame, &rec.payload_hash);
                committed_ops += 1;
            }
            SpherepopOp::Collapse => {
                world_state_hash = advance_hash(&world_state_hash, &rec.frame, &rec.payload_hash);
                committed_ops += 1;
                collapse_count += 1;
                if rec.frame.origin_gen == 0 {
                    origin_zero_collapses += 1;
                }
            }
        }
    }

    Ok(ReplaySummary {
        events: entries.len(),
        committed_ops,
        refused_ops,
        collapse_count,
        origin_zero_collapses,
        audit_head,
        world_state_hash,
    })
}

/// OS-agnostic persistent `SPHIST/1` write-ahead log (`std` feature only).
#[cfg(feature = "std")]
pub mod wal {
    use super::{
        ReplaySummary, SPHIST_MAGIC, SPHIST_RECORD_BYTES, SphistError, SphistRecord, replay_slice,
    };
    use std::fs::{File, OpenOptions};
    use std::io::{self, Read, Write};
    use std::path::{Path, PathBuf};

    /// Verified record + UTF-8/binary payload read from a persistent `SPHIST/1` WAL.
    #[derive(Clone, Debug, Eq, PartialEq)]
    pub struct WalEntry {
        pub record: SphistRecord,
        pub payload: Vec<u8>,
    }

    /// Persistent `SPHIST/1` binary WAL file handle.
    pub struct SphistWal {
        path: PathBuf,
        file: File,
    }

    impl SphistWal {
        /// Open an existing `SPHIST/1` WAL or create a new one initialized with the `SPHIST/1` magic header.
        pub fn open_or_create(path: &Path) -> io::Result<Self> {
            if let Some(parent) = path.parent()
                && !parent.as_os_str().is_empty()
            {
                std::fs::create_dir_all(parent)?;
            }

            let exists_nonempty = path
                .metadata()
                .map(|m| m.len() >= SPHIST_MAGIC.len() as u64)
                .unwrap_or(false);

            if exists_nonempty {
                let mut check = File::open(path)?;
                let mut magic = [0u8; 8];
                check.read_exact(&mut magic)?;
                if magic != SPHIST_MAGIC {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        "invalid SPHIST/1 WAL magic header",
                    ));
                }
            }

            let mut file = OpenOptions::new().create(true).append(true).open(path)?;
            if !exists_nonempty {
                file.write_all(&SPHIST_MAGIC)?;
                file.flush()?;
            }

            Ok(Self {
                path: path.to_path_buf(),
                file,
            })
        }

        pub fn path(&self) -> &Path {
            &self.path
        }

        /// Append a serialized record and its payload bytes, flushing to OS storage.
        pub fn append_entry(&mut self, record: &SphistRecord, payload: &[u8]) -> io::Result<()> {
            if payload.len() != record.payload_len as usize {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "SPHIST/1 WAL payload length does not match record.payload_len",
                ));
            }
            self.file.write_all(&record.to_le_bytes())?;
            self.file.write_all(payload)?;
            self.file.flush()?;
            Ok(())
        }

        /// Read and cryptographically replay all entries in a `SPHIST/1` WAL file.
        pub fn read_all_and_verify(
            path: &Path,
            key: &[u8; 32],
        ) -> io::Result<(Vec<WalEntry>, Result<ReplaySummary, SphistError>)> {
            let bytes = std::fs::read(path)?;
            if bytes.len() < SPHIST_MAGIC.len() || bytes[..8] != SPHIST_MAGIC {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "missing SPHIST/1 header magic",
                ));
            }

            let mut entries = Vec::new();
            let mut pos = SPHIST_MAGIC.len();
            while pos < bytes.len() {
                if pos + SPHIST_RECORD_BYTES > bytes.len() {
                    return Err(io::Error::new(
                        io::ErrorKind::UnexpectedEof,
                        "truncated SPHIST/1 record header",
                    ));
                }
                let mut rec_buf = [0u8; SPHIST_RECORD_BYTES];
                rec_buf.copy_from_slice(&bytes[pos..pos + SPHIST_RECORD_BYTES]);
                pos += SPHIST_RECORD_BYTES;
                let record = SphistRecord::from_le_bytes(&rec_buf).ok_or_else(|| {
                    io::Error::new(io::ErrorKind::InvalidData, "corrupt AuditFrame64")
                })?;
                let plen = record.payload_len as usize;
                if pos + plen > bytes.len() {
                    return Err(io::Error::new(
                        io::ErrorKind::UnexpectedEof,
                        "truncated SPHIST/1 record payload",
                    ));
                }
                let payload = bytes[pos..pos + plen].to_vec();
                pos += plen;
                entries.push(WalEntry { record, payload });
            }

            let borrowed: Vec<(SphistRecord, &[u8])> = entries
                .iter()
                .map(|e| (e.record, e.payload.as_slice()))
                .collect();
            let verify_res = replay_slice(key, &borrowed);
            Ok((entries, verify_res))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::frame::{WORKER_ENGRAM, WORKER_LATENT};

    #[test]
    fn refuse_preserves_world_state_while_advancing_audit() {
        let key = [0x42u8; 32];
        let mut ledger = SphistLedger::<16>::new();

        ledger
            .append(
                &key,
                FrameParams {
                    op: SpherepopOp::Pop,
                    worker_mask: WORKER_LATENT,
                    origin_gen: 0,
                    toss_freedom: 8,
                    scale_q8: 64,
                    bfp64_fold: 0x1111,
                    parent_sphist: [0u8; 24],
                },
                1000,
                b"pop workspace branch",
            )
            .unwrap();

        let world_before_refuse = ledger.world_state_hash();
        let audit_before_refuse = ledger.audit_head();

        ledger
            .append(
                &key,
                FrameParams {
                    op: SpherepopOp::Refuse,
                    worker_mask: WORKER_ENGRAM,
                    origin_gen: 0,
                    toss_freedom: 7,
                    scale_q8: 0,
                    bfp64_fold: 0x2222,
                    parent_sphist: [0u8; 24],
                },
                1001,
                b"insufficient rung",
            )
            .unwrap();

        assert_eq!(ledger.world_state_hash(), world_before_refuse);
        assert_ne!(ledger.audit_head(), audit_before_refuse);
        assert_eq!(ledger.refused_ops(), 1);

        // Collapse with F_TOSS != 1 must be rejected.
        let bad_collapse = ledger.append(
            &key,
            FrameParams {
                op: SpherepopOp::Collapse,
                worker_mask: WORKER_LATENT,
                origin_gen: 0,
                toss_freedom: 4,
                scale_q8: 64,
                bfp64_fold: 0x3333,
                parent_sphist: [0u8; 24],
            },
            1002,
            b"bad",
        );
        assert_eq!(
            bad_collapse,
            Err(SphistError::CollapseRequiresFreedomOne { toss_freedom: 4 })
        );

        ledger
            .append(
                &key,
                FrameParams {
                    op: SpherepopOp::Collapse,
                    worker_mask: WORKER_LATENT | WORKER_ENGRAM,
                    origin_gen: 0,
                    toss_freedom: 1,
                    scale_q8: 100,
                    bfp64_fold: 0x4444,
                    parent_sphist: [0u8; 24],
                },
                1003,
                b"final witness",
            )
            .unwrap();

        let summary = ledger.replay_verify(&key).unwrap();
        assert_eq!(summary.events, 3);
        assert_eq!(summary.committed_ops, 2);
        assert_eq!(summary.refused_ops, 1);
        assert_eq!(summary.collapse_count, 1);
        assert_eq!(summary.origin_zero_collapses, 1);
    }

    #[cfg(feature = "std")]
    #[test]
    fn wal_roundtrip_and_tamper_detection() {
        let key = [0x99u8; 32];
        let tmp = std::env::temp_dir().join(format!("aristotele_sphist_wal_{}.wal", std::process::id()));
        let _ = std::fs::remove_file(&tmp);

        let mut ledger = SphistLedger::<8>::new();
        let rec0 = ledger
            .append(
                &key,
                FrameParams {
                    op: SpherepopOp::Bind,
                    worker_mask: WORKER_LATENT | WORKER_ENGRAM,
                    origin_gen: 0,
                    toss_freedom: 4,
                    scale_q8: 32,
                    bfp64_fold: 0x55AA,
                    parent_sphist: [0u8; 24],
                },
                2000,
                b"bind plateau",
            )
            .unwrap();
        let rec1 = ledger
            .append(
                &key,
                FrameParams {
                    op: SpherepopOp::Collapse,
                    worker_mask: WORKER_LATENT | WORKER_ENGRAM,
                    origin_gen: 0,
                    toss_freedom: 1,
                    scale_q8: 32,
                    bfp64_fold: 0x66BB,
                    parent_sphist: [0u8; 24],
                },
                2001,
                b"collapse ok",
            )
            .unwrap();

        {
            let mut wal = wal::SphistWal::open_or_create(&tmp).unwrap();
            wal.append_entry(&rec0, b"bind plateau").unwrap();
            wal.append_entry(&rec1, b"collapse ok").unwrap();
        }

        let (entries, replay) = wal::SphistWal::read_all_and_verify(&tmp, &key).unwrap();
        assert_eq!(entries.len(), 2);
        let sum = replay.unwrap();
        assert_eq!(sum.audit_head, ledger.audit_head());
        assert_eq!(sum.world_state_hash, ledger.world_state_hash());

        // Wrong key must fail verification.
        let bad_key = [0x01u8; 32];
        let (_, bad_replay) = wal::SphistWal::read_all_and_verify(&tmp, &bad_key).unwrap();
        assert_eq!(bad_replay, Err(SphistError::InvalidWitnessSeal { seq: 0 }));

        let _ = std::fs::remove_file(&tmp);
    }

    #[cfg(feature = "std")]
    #[test]
    fn wal_multisession_hydrate_resume() {
        let key = [0x88u8; 32];
        let tmp =
            std::env::temp_dir().join(format!("aristotele_sphist_resume_{}.wal", std::process::id()));
        let _ = std::fs::remove_file(&tmp);

        {
            let mut l1 = SphistLedger::<16>::new();
            let r0 = l1
                .append(
                    &key,
                    FrameParams {
                        op: SpherepopOp::Pop,
                        worker_mask: WORKER_LATENT,
                        origin_gen: 0,
                        toss_freedom: 8,
                        scale_q8: 64,
                        bfp64_fold: 1,
                        parent_sphist: [0u8; 24],
                    },
                    100,
                    b"turn1",
                )
                .unwrap();
            let mut wal = wal::SphistWal::open_or_create(&tmp).unwrap();
            wal.append_entry(&r0, b"turn1").unwrap();
        }

        // Reopen WAL in second session, hydrate ledger, append seq=1
        {
            let (entries, _) = wal::SphistWal::read_all_and_verify(&tmp, &key).unwrap();
            let borrowed: Vec<(SphistRecord, &[u8])> = entries
                .iter()
                .map(|e| (e.record, e.payload.as_slice()))
                .collect();
            let mut l2 = SphistLedger::<16>::new();
            l2.hydrate_from_verified(&borrowed, &key).unwrap();
            let r1 = l2
                .append(
                    &key,
                    FrameParams {
                        op: SpherepopOp::Collapse,
                        worker_mask: WORKER_LATENT | WORKER_ENGRAM,
                        origin_gen: 0,
                        toss_freedom: 1,
                        scale_q8: 64,
                        bfp64_fold: 2,
                        parent_sphist: [0u8; 24],
                    },
                    101,
                    b"turn2",
                )
                .unwrap();
            assert_eq!(r1.seq, 1);
            let mut wal = wal::SphistWal::open_or_create(&tmp).unwrap();
            wal.append_entry(&r1, b"turn2").unwrap();
        }

        let (all_entries, verify) = wal::SphistWal::read_all_and_verify(&tmp, &key).unwrap();
        assert_eq!(all_entries.len(), 2);
        let sum = verify.unwrap();
        assert_eq!(sum.collapse_count, 1);
        let _ = std::fs::remove_file(&tmp);
    }
}
