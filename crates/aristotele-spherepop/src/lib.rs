//! `aristotele-spherepop`: `#![no_std]`, zero-dependency audit-log and capability crate for Aristotele.
//!
//! Provides:
//! - Pure-Rust BLAKE3 hashing and keyed MACs (`blake3`).
//! - 64-byte `0x62`-tagged [`AuditFrame64`] fixed-size wire headers (`frame`).
//! - 4-rung capability tokens for local policy checks (`auth`; validation is separate from execution truth).
//! - Append-only `SPHIST/1` hash-chained log where `REFUSE` advances the audit chain
//!   without mutating the tracked state hash (`sphist`; log replay checks local MACs/hashes only).

#![cfg_attr(not(feature = "std"), no_std)]

pub mod auth;
pub mod blake3;
pub mod frame;
pub mod sphist;

pub use auth::*;
pub use blake3::{Hasher as Blake3Hasher, ct_eq_24, hash as blake3_hash, hash_24, keyed_hash, keyed_mac_24};
pub use frame::*;
pub use sphist::*;
