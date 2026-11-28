//! `aristotele-hiverl`: Provenance-filtered (`origin_gen == 0`) heuristic trace compaction
//! (`kompress`), Markdown workflow export, and `1.60-bpw` base-243 `ospop` `pack5` capsules.
//!
//! Performs lossy heuristic compaction and trace/capsule serialization only; does not train or
//! modify model weights or guarantee lossless evidentiary preservation.

#![cfg_attr(not(feature = "std"), no_std)]

pub mod capsule;
pub mod kompress;

pub use capsule::*;
pub use kompress::*;
