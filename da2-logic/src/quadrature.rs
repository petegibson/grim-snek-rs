//! Quadrature decoder for the scroll-wheel encoder (pins A/B).
//! The firmware now uses `crate::detent`; this counting decoder is kept for
//! reference and comparison.
//!
//! State is `(A << 1) | B`. Valid transitions follow the Gray sequence
//! `00 → 01 → 11 → 10 → 00` (one direction) or its reverse. Transitions where
//! both bits change at once are invalid (a sample was missed or the contacts
//! glitched) and are ignored.
//!
//! The decoder counts quarter-steps and emits one wheel step every
//! `transitions_per_detent` quarter-steps in the same direction.
//!
//! VERIFY: open-questions #9 — the detent/transition ratio of this encoder and
//! which rotation direction is "up" must be checked on the hardware. Both are
//! configurable here (`transitions_per_detent`, `invert`).

/// Direction of one quarter-step for each (previous, current) state pair.
/// +1 = sequence 00→01→11→10, -1 = reverse, 0 = no change or invalid.
const TABLE: [[i8; 4]; 4] = [
    //        to: 00  01  10  11
    /* 00 */ [0, 1, -1, 0],
    /* 01 */ [-1, 0, 0, 1],
    /* 10 */ [1, 0, 0, -1],
    /* 11 */ [0, -1, 1, 0],
];

#[derive(Clone, Debug)]
pub struct Quadrature {
    prev: u8,
    acc: i8,
    per_detent: i8,
    invert: bool,
    invalid: u32,
}

impl Quadrature {
    /// `initial` is the (A,B) state at start-up (sample the pins first so the
    /// first update does not produce a spurious step).
    pub fn new(initial_a: bool, initial_b: bool, transitions_per_detent: u8, invert: bool) -> Self {
        Self {
            prev: state(initial_a, initial_b),
            acc: 0,
            per_detent: transitions_per_detent.clamp(1, 4) as i8,
            invert,
            invalid: 0,
        }
    }

    /// Feed one sample of pins A and B. Returns completed detent steps
    /// (normally -1, 0 or +1).
    pub fn update(&mut self, a: bool, b: bool) -> i8 {
        let cur = state(a, b);
        if cur == self.prev {
            return 0;
        }
        let dir = TABLE[self.prev as usize][cur as usize];
        self.prev = cur;
        if dir == 0 {
            // both bits changed: direction unknown, drop partial progress
            self.invalid = self.invalid.wrapping_add(1);
            self.acc = 0;
            return 0;
        }
        // A reversal mid-detent discards progress made in the other direction.
        if (self.acc > 0 && dir < 0) || (self.acc < 0 && dir > 0) {
            self.acc = 0;
        }
        self.acc += dir;
        if self.acc.abs() >= self.per_detent {
            let step = self.acc.signum();
            self.acc = 0;
            if self.invert {
                -step
            } else {
                step
            }
        } else {
            0
        }
    }

    /// Number of invalid (double-bit) transitions seen; diagnostic only.
    pub fn invalid_transitions(&self) -> u32 {
        self.invalid
    }
}

fn state(a: bool, b: bool) -> u8 {
    ((a as u8) << 1) | b as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Gray sequence in the "+" direction, as (A, B).
    const FWD: [(bool, bool); 4] = [(false, false), (false, true), (true, true), (true, false)];

    fn feed(q: &mut Quadrature, seq: impl IntoIterator<Item = (bool, bool)>) -> i32 {
        seq.into_iter().map(|(a, b)| q.update(a, b) as i32).sum()
    }

    fn fwd_cycle(n: usize) -> Vec<(bool, bool)> {
        FWD.iter().cycle().skip(1).take(4 * n).copied().collect()
    }

    #[test]
    fn four_per_detent_forward() {
        let mut q = Quadrature::new(false, false, 4, false);
        assert_eq!(feed(&mut q, fwd_cycle(3)), 3);
    }

    #[test]
    fn four_per_detent_reverse() {
        let mut q = Quadrature::new(false, false, 4, false);
        let rev: Vec<_> = FWD.iter().rev().cycle().take(8).copied().collect();
        assert_eq!(feed(&mut q, rev), -2);
    }

    #[test]
    fn two_per_detent() {
        let mut q = Quadrature::new(false, false, 2, false);
        assert_eq!(feed(&mut q, fwd_cycle(2)), 4);
    }

    #[test]
    fn invert_flips_sign() {
        let mut q = Quadrature::new(false, false, 4, true);
        assert_eq!(feed(&mut q, fwd_cycle(1)), -1);
    }

    #[test]
    fn repeated_samples_are_ignored() {
        let mut q = Quadrature::new(false, false, 4, false);
        let seq: Vec<_> = fwd_cycle(1).into_iter().flat_map(|s| [s, s, s]).collect();
        assert_eq!(feed(&mut q, seq), 1);
    }

    #[test]
    fn jitter_on_one_edge_does_not_step() {
        let mut q = Quadrature::new(false, false, 4, false);
        // 00 -> 01 -> 00 -> 01 -> 00: contact bounce on B only
        let seq = [(false, true), (false, false), (false, true), (false, false)];
        assert_eq!(feed(&mut q, seq), 0);
    }

    #[test]
    fn invalid_transition_is_counted_and_ignored() {
        let mut q = Quadrature::new(false, false, 4, false);
        assert_eq!(q.update(true, true), 0); // 00 -> 11
        assert_eq!(q.invalid_transitions(), 1);
        // continue from 11 forward: 11 -> 10 -> 00 -> 01 -> 11 is one detent
        let seq = [(true, false), (false, false), (false, true), (true, true)];
        assert_eq!(feed(&mut q, seq), 1);
    }

    #[test]
    fn half_turn_then_back_gives_nothing() {
        let mut q = Quadrature::new(false, false, 4, false);
        let seq = [(false, true), (true, true), (false, true), (false, false)];
        assert_eq!(feed(&mut q, seq), 0);
    }
}
