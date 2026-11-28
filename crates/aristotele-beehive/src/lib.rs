//! `aristotele-beehive`: `#![no_std]` 9-step `F_TOSS` BeeHive coordinator, `O(1)` `EngramTable`,
//! MEM|8 4-band integer wave router (`mHC`), and RLVR sensitivity-gated worker synthesis.

#![cfg_attr(not(feature = "std"), no_std)]

pub mod coordinator;
pub mod engram;
pub mod toss;
pub mod workers;

pub use coordinator::*;
pub use engram::*;
pub use toss::*;
pub use workers::*;
