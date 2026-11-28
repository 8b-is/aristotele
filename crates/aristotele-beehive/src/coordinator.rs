//! Bounded 9-step heuristic `F_TOSS` routing coordinator bound to `SPHIST/1` + capability checks.

use crate::engram::EngramTable;
use crate::toss::{F_REFUSE_ALL, TossSchedule};
use crate::workers::{
    BAND_COOP_LLM, BAND_DIRECT_LOCAL, LatentWaveRouter, SparseSensitivityAdvisor, WorkerVote,
};
use aristotele_spherepop::{
    AuditFrame64, AuthRefusal, CapabilityRung, CapabilityToken, FrameParams, GEN_DIRECT,
    ReplaySummary, SphistError, SphistLedger, SphistRecord, SpherepopOp, WORKER_ENGRAM,
    WORKER_GEMMA, WORKER_LATENT, WORKER_LL, WORKER_SPARSE, hash_24, state_digest_u64,
    verify_capability,
};
use kolibry_tier::PrecisionTier;

/// Request passed into `BeeHiveCoordinator::deliberate`.
#[derive(Copy, Clone, Debug)]
pub struct DeliberationRequest<'a> {
    pub prompt: &'a str,
    pub required_rung: CapabilityRung,
    pub scope: &'a [u8],
    pub token: &'a CapabilityToken,
    pub now_epoch_s: u64,
    pub timestamp_ms: u64,
    pub has_coop_llm: bool,
    pub external_engram_hit: bool,
}

/// Terminal outcome of a BeeHive deliberation round.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum DeliberationStatus {
    Collapsed,
    NoAdmissibleCandidate { reason: &'static str },
    Refused(AuthRefusal),
    LedgerError(SphistError),
}

/// Complete trace + sealed header returned by a BeeHive deliberation round.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DeliberationOutcome {
    pub status: DeliberationStatus,
    pub worker_mask: u8,
    pub winning_band: u8,
    pub precision: PrecisionTier,
    pub engram_hit: bool,
    pub toss_steps_run: usize,
    pub final_frame: AuditFrame64,
    pub last_record: Option<SphistRecord>,
    pub audit_head: [u8; 24],
    pub world_state_hash: [u8; 24],
    pub emitted_records: [Option<SphistRecord>; 4],
    pub emitted_count: usize,
}

/// Self-contained `#![no_std]` routing coordinator recording heuristic `F_TOSS`,
/// capability checks, and universal refusal into `SPHIST/1`.
pub struct BeeHiveCoordinator<const MAX_EVENTS: usize> {
    ledger: SphistLedger<MAX_EVENTS>,
    engrams: EngramTable<128, 8>,
    latent: LatentWaveRouter,
    sparse: SparseSensitivityAdvisor,
}

impl<const MAX_EVENTS: usize> Default for BeeHiveCoordinator<MAX_EVENTS> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const MAX_EVENTS: usize> BeeHiveCoordinator<MAX_EVENTS> {
    pub fn new() -> Self {
        Self {
            ledger: SphistLedger::new(),
            engrams: EngramTable::new(),
            latent: LatentWaveRouter::default(),
            sparse: SparseSensitivityAdvisor::default(),
        }
    }

    pub fn ledger(&self) -> &SphistLedger<MAX_EVENTS> {
        &self.ledger
    }

    pub fn ledger_mut(&mut self) -> &mut SphistLedger<MAX_EVENTS> {
        &mut self.ledger
    }

    pub fn engrams_mut(&mut self) -> &mut EngramTable<128, 8> {
        &mut self.engrams
    }

    pub fn replay_verify(&self, key: &[u8; 32]) -> Result<ReplaySummary, SphistError> {
        self.ledger.replay_verify(key)
    }

    /// Execute the bounded 9-step `F_TOSS` heuristic schedule (`[8, 7, 6, 5, 4, 4, 3, 2, 1]`),
    /// supporting universal refusal (`F_REFUSE_ALL = 0`), capability checks, and `SPHIST/1` logging.
    pub fn deliberate(
        &mut self,
        key: &[u8; 32],
        req: &DeliberationRequest<'_>,
    ) -> DeliberationOutcome {
        let mut sched = TossSchedule::new();
        let mut emitted = [None; 4];
        let mut emitted_count = 0usize;

        // Step 0-3 (F_TOSS = 8..5): gather heuristic lane votes & check empty/inadmissible input.
        let latent_vote = self.latent.propose(req.prompt);
        let engram_hit =
            req.external_engram_hit || self.engrams.lookup(req.prompt.as_bytes()).is_some();

        let effective_band = if engram_hit {
            BAND_DIRECT_LOCAL
        } else if req.has_coop_llm && latent_vote.intent_band == BAND_COOP_LLM {
            BAND_COOP_LLM
        } else {
            latent_vote.intent_band
        };
        let sparse_vote = self
            .sparse
            .advise(effective_band, engram_hit, req.has_coop_llm);

        let mut worker_mask = WORKER_LATENT | WORKER_SPARSE;
        if engram_hit {
            worker_mask |= WORKER_ENGRAM;
        }
        if effective_band == BAND_COOP_LLM && req.has_coop_llm {
            worker_mask |= WORKER_GEMMA | WORKER_LL;
        }

        let fold = combine_folds(&latent_vote, &sparse_vote, req.prompt.as_bytes());

        // Universal refusal gate: when no candidate prompt content is admissible, refuse all (`0` survivors).
        if req.prompt.trim().is_empty() {
            sched.refuse_all();
            let reason = "no admissible candidate: empty prompt";
            let res = self.ledger.append(
                key,
                FrameParams {
                    op: SpherepopOp::Refuse,
                    worker_mask: 0,
                    origin_gen: GEN_DIRECT,
                    toss_freedom: F_REFUSE_ALL,
                    scale_q8: 0,
                    bfp64_fold: fold,
                    parent_sphist: [0u8; 24],
                },
                req.timestamp_ms,
                reason.as_bytes(),
            );
            return match res {
                Ok(rec) => {
                    emitted[0] = Some(rec);
                    DeliberationOutcome {
                        status: DeliberationStatus::NoAdmissibleCandidate { reason },
                        worker_mask: 0,
                        winning_band: effective_band,
                        precision: sparse_vote.precision,
                        engram_hit: false,
                        toss_steps_run: 0,
                        final_frame: rec.frame,
                        last_record: Some(rec),
                        audit_head: self.ledger.audit_head(),
                        world_state_hash: self.ledger.world_state_hash(),
                        emitted_records: emitted,
                        emitted_count: 1,
                    }
                }
                Err(err) => self.error_outcome(err, 0, effective_band, sparse_vote, fold, sched),
            };
        }

        // Advance to step 1 (F_TOSS = 7) for capability gate check.
        let _ = sched.advance();
        if let Err(refusal) = verify_capability(
            key,
            req.token,
            req.required_rung,
            req.scope,
            req.now_epoch_s,
        ) {
            let payload = refusal.reason_str().as_bytes();
            let res = self.ledger.append(
                key,
                FrameParams {
                    op: SpherepopOp::Refuse,
                    worker_mask,
                    origin_gen: GEN_DIRECT,
                    toss_freedom: sched.freedom(),
                    scale_q8: 0,
                    bfp64_fold: fold,
                    parent_sphist: [0u8; 24],
                },
                req.timestamp_ms,
                payload,
            );
            return match res {
                Ok(rec) => {
                    emitted[0] = Some(rec);
                    DeliberationOutcome {
                        status: DeliberationStatus::Refused(refusal),
                        worker_mask,
                        winning_band: effective_band,
                        precision: sparse_vote.precision,
                        engram_hit,
                        toss_steps_run: sched.step() + 1,
                        final_frame: rec.frame,
                        last_record: Some(rec),
                        audit_head: self.ledger.audit_head(),
                        world_state_hash: self.ledger.world_state_hash(),
                        emitted_records: emitted,
                        emitted_count: 1,
                    }
                }
                Err(err) => self.error_outcome(err, worker_mask, effective_band, sparse_vote, fold, sched),
            };
        }

        // Advance to step 4 (`F_4 = 4` window start) and record BIND across selected lanes.
        while sched.step() < 4 {
            let _ = sched.advance();
        }
        debug_assert!(sched.is_coexistence_plateau());

        let bind_payload = req.scope;
        let bind_rec = match self.ledger.append(
            key,
            FrameParams {
                op: SpherepopOp::Bind,
                worker_mask,
                origin_gen: GEN_DIRECT,
                toss_freedom: sched.freedom(),
                scale_q8: latent_vote.scale_q8,
                bfp64_fold: fold,
                parent_sphist: [0u8; 24],
            },
            req.timestamp_ms,
            bind_payload,
        ) {
            Ok(rec) => rec,
            Err(err) => {
                return self.error_outcome(err, worker_mask, effective_band, sparse_vote, fold, sched);
            }
        };
        emitted[emitted_count] = Some(bind_rec);
        emitted_count += 1;

        // Advance across F_5 = 4 -> F_6 = 3 -> POP branch commit.
        while sched.step() < 6 {
            let _ = sched.advance();
        }
        let pop_rec = match self.ledger.append(
            key,
            FrameParams {
                op: SpherepopOp::Pop,
                worker_mask,
                origin_gen: GEN_DIRECT,
                toss_freedom: sched.freedom(),
                scale_q8: sparse_vote.scale_q8,
                bfp64_fold: fold ^ (effective_band as u64),
                parent_sphist: [0u8; 24],
            },
            req.timestamp_ms,
            req.prompt.as_bytes(),
        ) {
            Ok(rec) => rec,
            Err(err) => {
                return self.error_outcome(err, worker_mask, effective_band, sparse_vote, fold, sched);
            }
        };
        emitted[emitted_count] = Some(pop_rec);
        emitted_count += 1;

        // Advance to step 8 (`F_8 = 1`): terminal COLLAPSE execution log entry.
        while sched.step() < 8 {
            let _ = sched.advance();
        }
        debug_assert!(sched.is_collapsed());

        let collapse_rec = match self.ledger.append(
            key,
            FrameParams {
                op: SpherepopOp::Collapse,
                worker_mask,
                origin_gen: GEN_DIRECT,
                toss_freedom: sched.freedom(),
                scale_q8: sparse_vote.scale_q8,
                bfp64_fold: fold,
                parent_sphist: [0u8; 24],
            },
            req.timestamp_ms,
            req.prompt.as_bytes(),
        ) {
            Ok(rec) => rec,
            Err(err) => {
                return self.error_outcome(err, worker_mask, effective_band, sparse_vote, fold, sched);
            }
        };
        emitted[emitted_count] = Some(collapse_rec);
        emitted_count += 1;

        DeliberationOutcome {
            status: DeliberationStatus::Collapsed,
            worker_mask,
            winning_band: effective_band,
            precision: sparse_vote.precision,
            engram_hit,
            toss_steps_run: sched.step() + 1,
            final_frame: collapse_rec.frame,
            last_record: Some(collapse_rec),
            audit_head: self.ledger.audit_head(),
            world_state_hash: self.ledger.world_state_hash(),
            emitted_records: emitted,
            emitted_count,
        }
    }

    fn error_outcome(
        &self,
        err: SphistError,
        worker_mask: u8,
        winning_band: u8,
        sparse_vote: WorkerVote,
        fold: u64,
        sched: TossSchedule,
    ) -> DeliberationOutcome {
        let dummy = AuditFrame64 {
            gate_magic: aristotele_spherepop::GATE_MAGIC,
            op: SpherepopOp::Refuse,
            worker_mask,
            origin_gen: GEN_DIRECT,
            toss_freedom: sched.freedom(),
            scale_q8: 0,
            bfp64_fold: fold,
            parent_sphist: self.ledger.audit_head(),
            witness_seal: [0u8; 24],
        };
        DeliberationOutcome {
            status: DeliberationStatus::LedgerError(err),
            worker_mask,
            winning_band,
            precision: sparse_vote.precision,
            engram_hit: false,
            toss_steps_run: sched.step() + 1,
            final_frame: dummy,
            last_record: None,
            audit_head: self.ledger.audit_head(),
            world_state_hash: self.ledger.world_state_hash(),
            emitted_records: [None; 4],
            emitted_count: 0,
        }
    }
}

fn combine_folds(latent: &WorkerVote, sparse: &WorkerVote, prompt: &[u8]) -> u64 {
    let p24 = hash_24(prompt);
    let p_lo = u64::from_le_bytes([
        p24[0], p24[1], p24[2], p24[3], p24[4], p24[5], p24[6], p24[7],
    ]);
    state_digest_u64(&[latent.bfp64_fold, sparse.bfp64_fold, p_lo])
}

#[cfg(test)]
mod tests {
    use super::*;
    use aristotele_spherepop::mint_capability;

    #[test]
    fn coordinator_collapse_and_refuse_invariants() {
        let key = [0x31u8; 32];
        let mut coord = BeeHiveCoordinator::<32>::new();
        let tok_r1 = mint_capability(&key, 7, CapabilityRung::Rung1WorkspaceRead, b"*", 0);

        let ok_out = coord.deliberate(
            &key,
            &DeliberationRequest {
                prompt: "read Cargo.toml in workspace",
                required_rung: CapabilityRung::Rung1WorkspaceRead,
                scope: b"read_file",
                token: &tok_r1,
                now_epoch_s: 100,
                timestamp_ms: 1000,
                has_coop_llm: false,
                external_engram_hit: false,
            },
        );
        assert_eq!(ok_out.status, DeliberationStatus::Collapsed);
        assert_eq!(ok_out.toss_steps_run, 9);
        assert_eq!(ok_out.emitted_count, 3);
        assert_eq!(ok_out.final_frame.op, SpherepopOp::Collapse);
        assert_eq!(ok_out.final_frame.toss_freedom, 1);

        let world_before = coord.ledger().world_state_hash();
        let audit_before = coord.ledger().audit_head();

        let ref_out = coord.deliberate(
            &key,
            &DeliberationRequest {
                prompt: "execute command",
                required_rung: CapabilityRung::Rung2ToolExec,
                scope: b"run_command",
                token: &tok_r1,
                now_epoch_s: 101,
                timestamp_ms: 1001,
                has_coop_llm: false,
                external_engram_hit: false,
            },
        );
        assert_eq!(
            ref_out.status,
            DeliberationStatus::Refused(AuthRefusal::InsufficientRung {
                required: CapabilityRung::Rung2ToolExec,
                granted: CapabilityRung::Rung1WorkspaceRead,
            })
        );
        assert_eq!(coord.ledger().world_state_hash(), world_before);
        assert_ne!(coord.ledger().audit_head(), audit_before);

        let replay = coord.replay_verify(&key).unwrap();
        assert_eq!(replay.events, 4);
        assert_eq!(replay.refused_ops, 1);
        assert_eq!(replay.collapse_count, 1);
    }

    #[test]
    fn coordinator_universal_refusal_empty_prompt() {
        let key = [0x44u8; 32];
        let mut coord = BeeHiveCoordinator::<16>::new();
        let tok_r3 = mint_capability(&key, 9, CapabilityRung::Rung3ExternalNet, b"*", 0);
        let world_before = coord.ledger().world_state_hash();
        let audit_before = coord.ledger().audit_head();

        let out = coord.deliberate(
            &key,
            &DeliberationRequest {
                prompt: "   ",
                required_rung: CapabilityRung::Rung1WorkspaceRead,
                scope: b"read_file",
                token: &tok_r3,
                now_epoch_s: 100,
                timestamp_ms: 2000,
                has_coop_llm: true,
                external_engram_hit: false,
            },
        );
        assert!(matches!(
            out.status,
            DeliberationStatus::NoAdmissibleCandidate { .. }
        ));
        assert_eq!(out.final_frame.op, SpherepopOp::Refuse);
        assert_eq!(out.final_frame.toss_freedom, F_REFUSE_ALL);
        assert_eq!(coord.ledger().world_state_hash(), world_before);
        assert_ne!(coord.ledger().audit_head(), audit_before);

        let replay = coord.replay_verify(&key).unwrap();
        assert_eq!(replay.refused_ops, 1);
        assert_eq!(replay.collapse_count, 0);
    }
}
