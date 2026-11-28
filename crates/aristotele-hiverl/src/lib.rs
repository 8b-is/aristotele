//! `aristotele-hiverl`: Originist `g=0` witness-only trace compaction (`kompress`),
//! `SKILL.md` synthesis, and immutable 1.58-bit `ospop` `pack5` diff capsules.

#![cfg_attr(not(feature = "std"), no_std)]

pub mod capsule;
pub mod kompress;

pub use capsule::*;
pub use kompress::*;
