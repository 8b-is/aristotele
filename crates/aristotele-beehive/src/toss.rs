//! `F_TOSS` 9-step monotone attenuation schedule (`[8, 7, 6, 5, 4, 4, 3, 2, 1]`).
//!
//! Holding the phase-locking plateau at `F_4 = F_5 = 4` allows heterogeneous BeeHive streams
//! (`LATENT`, `ENGRAM`, `SPARSE`, `Gemma`/`LL`) to couple via `BIND` before cooling to `F_8 = 1`.

use kolibry_core::Q16_ONE;

/// Official 9-step monotone attenuation trajectory with plateau at `F_4 = F_5 = 4`.
pub const F_TOSS: [u16; 9] = [8, 7, 6, 5, 4, 4, 3, 2, 1];

/// Stateful stepper across the 9 `F_TOSS` attenuation ticks.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub struct TossSchedule {
    step: usize,
}

impl Default for TossSchedule {
    fn default() -> Self {
        Self::new()
    }
}

impl TossSchedule {
    #[inline]
    pub const fn new() -> Self {
        Self { step: 0 }
    }

    #[inline]
    pub const fn step(&self) -> usize {
        self.step
    }

    #[inline]
    pub const fn freedom(&self) -> u16 {
        F_TOSS[self.step]
    }

    /// True on steps `4` and `5`, where `F_TOSS` holds the phase-locking `F_4 = F_5 = 4` plateau.
    #[inline]
    pub const fn is_coexistence_plateau(&self) -> bool {
        self.step == 4 || self.step == 5
    }

    /// True on the final step `8`, where `F_TOSS == 1` permits `SpherepopOp::Collapse`.
    #[inline]
    pub const fn is_collapsed(&self) -> bool {
        self.step == 8 && F_TOSS[8] == 1
    }

    /// Fixed-point Q16 attenuation factor `1 - F_TOSS[step] / 8`, rising cleanly from `0.0` to `0.875`.
    #[inline]
    pub const fn attenuation_q16(&self) -> i32 {
        let f = F_TOSS[self.step] as i32;
        ((8 - f) * Q16_ONE) / 8
    }

    /// Advance one tick along `F_TOSS`, returning the new freedom value or `None` once collapsed.
    #[inline]
    pub fn advance(&mut self) -> Option<u16> {
        if self.step + 1 < F_TOSS.len() {
            self.step += 1;
            Some(F_TOSS[self.step])
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toss_schedule_plateau_and_collapse() {
        let mut sched = TossSchedule::new();
        let mut trace = [0u16; 9];
        trace[0] = sched.freedom();
        assert!(!sched.is_coexistence_plateau());

        for slot in trace.iter_mut().skip(1) {
            *slot = sched.advance().unwrap();
        }
        assert_eq!(trace, F_TOSS);
        assert!(sched.is_collapsed());
        assert_eq!(sched.advance(), None);

        let mut p_check = TossSchedule::new();
        for _ in 0..4 {
            p_check.advance();
        }
        assert!(p_check.is_coexistence_plateau());
        assert_eq!(p_check.freedom(), 4);
        p_check.advance();
        assert!(p_check.is_coexistence_plateau());
        assert_eq!(p_check.freedom(), 4);
    }
}
