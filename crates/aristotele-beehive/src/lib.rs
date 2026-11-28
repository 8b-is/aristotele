//! `aristotele-beehive`: `#![no_std]` heuristic 9-step `F_TOSS` routing coordinator,
//! `O(1)` `EngramTable`, integer heuristic lane router, and sensitivity advisor.

#![cfg_attr(not(feature = "std"), no_std)]

pub mod coordinator;
pub mod engram;
pub mod toss;
pub mod workers;

pub use coordinator::*;
pub use engram::*;
pub use toss::*;
pub use workers::*;
