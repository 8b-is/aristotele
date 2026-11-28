//! `aristotele-spherepop`: `#![no_std]`, zero-dependency causal kernel for Aristotele.
//!
//! Enforces:
//! - Reference-exact pure-Rust BLAKE3 hashing and keyed MACs (`blake3`).
//! - 64-byte `0x62`-gated `BeehiveLitanyFrame64` witness frames (`frame`).
//! - `honest-auth` 4-rung capability tokens: *Reasons Are Not Permissions* (`auth`).
//! - Append-only `SPHIST/1` event-sourced ledger where `REFUSE` advances the audit
//!   history without mutating world state (`sphist`).

#![cfg_attr(not(feature = "std"), no_std)]

pub mod auth;
pub mod blake3;
pub mod frame;
pub mod sphist;

pub use auth::*;
pub use blake3::{Hasher as Blake3Hasher, ct_eq_24, hash as blake3_hash, hash_24, keyed_hash, keyed_mac_24};
pub use frame::*;
pub use sphist::*;
