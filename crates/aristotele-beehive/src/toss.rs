//! Bounded 9-step heuristic narrowing schedule (`F_TOSS = [8, 7, 6, 5, 4, 4, 3, 2, 1]`)
//! with explicit [`F_REFUSE_ALL`] (`0`) universal-refusal exit state.
//!
//! This is an engineering execution schedule for [`crate::coordinator::BeeHiveCoordinator`],
//! not a termination proof, confluence theorem, or coupled physical phase-locking oscillator.

use kolibry_core::Q16_ONE;

/// Universal refusal freedom sentinel (`0` surviving candidates).
pub const F_REFUSE_ALL: u16 = 0;

/// Bounded 9-step heuristic narrowing sequence (`F_4 = F_5 = 4` holds a two-tick multi-lane window).
pub const F_TOSS: [u16; 9] = [8, 7, 6, 5, 4, 4, 3, 2, 1];

/// Stateful stepper across the bounded 9-step `F_TOSS` schedule with explicit abort support.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub struct TossSchedule {
    step: usize,
    aborted: bool,
}

impl Default for TossSchedule {
    fn default() -> Self {
        Self::new()
    }
}

impl TossSchedule {
    #[inline]
    pub const fn new() -> Self {
        Self {
            step: 0,
            aborted: false,
        }
    }

    #[inline]
    pub const fn step(&self) -> usize {
        self.step
    }

    #[inline]
    pub const fn freedom(&self) -> u16 {
        if self.aborted {
            F_REFUSE_ALL
        } else {
            F_TOSS[self.step]
        }
    }

    /// True on steps `4` and `5` while not aborted, where `F_TOSS` holds the two-tick `4` window.
    #[inline]
    pub const fn is_coexistence_plateau(&self) -> bool {
        !self.aborted && (self.step == 4 || self.step == 5)
    }

    /// True when the schedule aborted with universal refusal (`F_REFUSE_ALL = 0`).
    #[inline]
    pub const fn is_refused_all(&self) -> bool {
        self.aborted
    }

    /// Enter universal refusal state (`freedom() == 0`, 0 surviving candidates).
    #[inline]
    pub fn refuse_all(&mut self) {
        self.aborted = true;
    }

    /// True on final step `8` when not aborted (`F_TOSS == 1`), permitting `SpherepopOp::Collapse`.
    #[inline]
    pub const fn is_collapsed(&self) -> bool {
        !self.aborted && self.step == 8 && F_TOSS[8] == 1
    }

    /// Fixed-point Q16 attenuation factor `1 - freedom() / 8` (`1.0` when aborted).
    #[inline]
    pub const fn attenuation_q16(&self) -> i32 {
        let f = self.freedom() as i32;
        ((8 - f) * Q16_ONE) / 8
    }

    /// Advance one tick along `F_TOSS`, returning the new freedom value or `None` at end/abort.
    #[inline]
    pub fn advance(&mut self) -> Option<u16> {
        if self.aborted {
            return None;
        }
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
    fn toss_schedule_plateau_collapse_and_refuse_all() {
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

        let mut abort_sched = TossSchedule::new();
        abort_sched.refuse_all();
        assert!(abort_sched.is_refused_all());
        assert!(!abort_sched.is_collapsed());
        assert!(!abort_sched.is_coexistence_plateau());
        assert_eq!(abort_sched.freedom(), F_REFUSE_ALL);
        assert_eq!(abort_sched.advance(), None);
    }
}
