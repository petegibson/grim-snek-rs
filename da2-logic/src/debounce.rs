//! Per-button debouncing, sampled at a fixed rate (1 kHz in the firmware).
//!
//! Two strategies, selectable per input:
//!
//! * [`Mode::Immediate`] — for the optical left/right switches, which do not
//!   bounce. A change of the raw level is reported on the very sample it is
//!   seen; afterwards further changes are ignored for `lockout_ms` samples as a
//!   cheap guard against noise.
//! * [`Mode::Stable`] — for mechanical switches. A change is reported only once
//!   the raw level has been stable in its new state for `press_ms`
//!   (for press) or `release_ms` (for release) consecutive samples.
//! * [`Mode::Eager`] — mechanical switches without the delay: a change is
//!   reported on the first sample, then further changes are ignored for
//!   `press_ms` after a press or `release_ms` after a release, while the
//!   contacts bounce. Faster than [`Mode::Stable`], but a single noise spike
//!   counts as a click.
//!
//! All inputs are given here as "pressed" booleans; the active-low inversion is
//! done by the caller.

/// Debounce strategy for one input. Times are in samples (= ms at 1 kHz).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// Report immediately, then ignore changes for `lockout_ms` samples.
    Immediate { lockout_ms: u8 },
    /// Report after the new level has been stable for the given time.
    Stable { press_ms: u8, release_ms: u8 },
    /// Report immediately, then ignore changes for `press_ms` after a press
    /// or `release_ms` after a release.
    Eager { press_ms: u8, release_ms: u8 },
}

/// Debounce state for one input.
#[derive(Clone, Copy, Debug)]
pub struct Debouncer {
    mode: Mode,
    /// Debounced (reported) state.
    state: bool,
    /// Samples counted toward a change (Stable) or remaining lockout (Immediate).
    count: u8,
}

impl Debouncer {
    pub const fn new(mode: Mode) -> Self {
        Self {
            mode,
            state: false,
            count: 0,
        }
    }

    /// Current debounced state.
    pub fn is_pressed(&self) -> bool {
        self.state
    }

    /// Feed one raw sample (`true` = pressed). Returns `Some(new_state)` if the
    /// debounced state changed on this sample.
    pub fn update(&mut self, raw: bool) -> Option<bool> {
        match self.mode {
            Mode::Immediate { .. } | Mode::Eager { .. } => {
                if self.count > 0 {
                    self.count -= 1;
                    return None;
                }
                if raw != self.state {
                    self.state = raw;
                    self.count = match self.mode {
                        Mode::Immediate { lockout_ms } => lockout_ms,
                        Mode::Eager { press_ms, .. } if raw => press_ms,
                        Mode::Eager { release_ms, .. } => release_ms,
                        Mode::Stable { .. } => 0,
                    };
                    Some(raw)
                } else {
                    None
                }
            }
            Mode::Stable {
                press_ms,
                release_ms,
            } => {
                if raw == self.state {
                    self.count = 0;
                    return None;
                }
                let needed = if raw { press_ms } else { release_ms };
                self.count = self.count.saturating_add(1);
                if self.count >= needed.max(1) {
                    self.state = raw;
                    self.count = 0;
                    Some(raw)
                } else {
                    None
                }
            }
        }
    }
}

/// A fixed-size bank of debouncers, with bit `i` of the sample word feeding
/// debouncer `i`.
#[derive(Clone, Debug)]
pub struct DebounceBank<const N: usize> {
    inputs: [Debouncer; N],
}

impl<const N: usize> DebounceBank<N> {
    pub const fn new(modes: [Mode; N]) -> Self {
        let mut inputs = [Debouncer::new(Mode::Immediate { lockout_ms: 0 }); N];
        let mut i = 0;
        while i < N {
            inputs[i] = Debouncer::new(modes[i]);
            i += 1;
        }
        Self { inputs }
    }

    /// Feed one sample (bit i = input i pressed). Returns the debounced
    /// state word and a mask of the bits that changed on this sample.
    pub fn update(&mut self, raw: u16) -> (u16, u16) {
        let mut state = 0u16;
        let mut changed = 0u16;
        for (i, d) in self.inputs.iter_mut().enumerate() {
            if d.update(raw & (1 << i) != 0).is_some() {
                changed |= 1 << i;
            }
            if d.is_pressed() {
                state |= 1 << i;
            }
        }
        (state, changed)
    }

    /// Changes the debounce modes, keeping the debounced states.
    pub fn set_modes(&mut self, modes: [Mode; N]) {
        for (d, m) in self.inputs.iter_mut().zip(modes) {
            d.mode = m;
            d.count = 0;
        }
    }

    /// Debounced state word.
    pub fn state(&self) -> u16 {
        self.inputs
            .iter()
            .enumerate()
            .fold(0, |acc, (i, d)| acc | ((d.is_pressed() as u16) << i))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(d: &mut Debouncer, samples: &[u8]) -> Vec<Option<bool>> {
        samples.iter().map(|&s| d.update(s != 0)).collect()
    }

    #[test]
    fn eager_reports_first_sample_and_rides_out_bounce() {
        let mut d = Debouncer::new(Mode::Eager { press_ms: 2, release_ms: 3 });
        // Press with bounce: reported at once, bounce ignored for 2 samples.
        assert_eq!(run(&mut d, &[1, 0, 1, 1]), [Some(true), None, None, None]);
        // Release with bounce: ignored for 3 samples.
        assert_eq!(
            run(&mut d, &[0, 1, 0, 1, 0, 0]),
            [Some(false), None, None, None, None, None]
        );
        assert!(!d.is_pressed());
    }

    #[test]
    fn immediate_reports_first_sample() {
        let mut d = Debouncer::new(Mode::Immediate { lockout_ms: 0 });
        assert_eq!(
            run(&mut d, &[1, 1, 0, 0]),
            [Some(true), None, Some(false), None]
        );
    }

    #[test]
    fn immediate_lockout_ignores_bounce() {
        let mut d = Debouncer::new(Mode::Immediate { lockout_ms: 2 });
        // press, bounce for 2 samples (ignored), stays pressed
        assert_eq!(run(&mut d, &[1, 0, 1, 1]), [Some(true), None, None, None]);
        assert!(d.is_pressed());
        // release after lockout expired is seen immediately
        assert_eq!(run(&mut d, &[0]), [Some(false)]);
    }

    #[test]
    fn immediate_lockout_catches_change_after_expiry() {
        let mut d = Debouncer::new(Mode::Immediate { lockout_ms: 2 });
        // A real release during lockout is picked up once lockout ends.
        assert_eq!(
            run(&mut d, &[1, 0, 0, 0]),
            [Some(true), None, None, Some(false)]
        );
    }

    #[test]
    fn stable_waits_for_press_time() {
        let mut d = Debouncer::new(Mode::Stable {
            press_ms: 3,
            release_ms: 5,
        });
        assert_eq!(run(&mut d, &[1, 1]), [None, None]);
        assert_eq!(run(&mut d, &[1]), [Some(true)]);
        assert_eq!(run(&mut d, &[0, 0, 0, 0]), [None; 4]);
        assert_eq!(run(&mut d, &[0]), [Some(false)]);
    }

    #[test]
    fn stable_bounce_restarts_count() {
        let mut d = Debouncer::new(Mode::Stable {
            press_ms: 3,
            release_ms: 3,
        });
        assert_eq!(run(&mut d, &[1, 1, 0, 1, 1]), [None; 5]);
        assert_eq!(run(&mut d, &[1]), [Some(true)]);
    }

    #[test]
    fn stable_zero_time_acts_on_first_sample() {
        let mut d = Debouncer::new(Mode::Stable {
            press_ms: 0,
            release_ms: 0,
        });
        assert_eq!(run(&mut d, &[1, 0]), [Some(true), Some(false)]);
    }

    #[test]
    fn bank_reports_state_and_changes() {
        let mut b = DebounceBank::new([
            Mode::Immediate { lockout_ms: 0 },
            Mode::Stable {
                press_ms: 2,
                release_ms: 2,
            },
        ]);
        assert_eq!(b.update(0b11), (0b01, 0b01));
        assert_eq!(b.update(0b11), (0b11, 0b10));
        assert_eq!(b.update(0b10), (0b10, 0b01));
        assert_eq!(b.state(), 0b10);
    }
}
