//! Device-wide input timing: USB report rate and button debounce.

use crate::buttons::NUM_INPUTS;
use crate::debounce::Mode;

/// Encoded size of [`InputConfig`].
pub const CONFIG_LEN: usize = 4;
/// Supported report intervals (ms): 1000, 500, 250 and 125 Hz.
pub const POLL_INTERVALS: [u8; 4] = [1, 2, 4, 8];
/// Largest debounce time (ms).
pub const MAX_DEBOUNCE_MS: u8 = 30;
/// Inputs with optical switches (left, right): no bounce, so they report
/// immediately and only get a lockout.
pub const OPTICAL_INPUTS: [usize; 2] = [0, 1];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InputConfig {
    /// Minimum time between mouse reports (ms): one of [`POLL_INTERVALS`].
    pub poll_ms: u8,
    /// Optical buttons: ignore changes for this long after one (ms).
    pub optical_lockout_ms: u8,
    /// Mechanical buttons: a press must be stable this long (ms, ≥ 1).
    pub press_ms: u8,
    /// Mechanical buttons: a release must be stable this long (ms, ≥ 1).
    pub release_ms: u8,
}

impl Default for InputConfig {
    /// 1000 Hz; debounce as measured on the test mouse (`hardware.md`).
    fn default() -> Self {
        Self {
            poll_ms: 1,
            optical_lockout_ms: 1,
            press_ms: 3,
            release_ms: 5,
        }
    }
}

impl InputConfig {
    /// `[poll_ms, optical_lockout_ms, press_ms, release_ms]`.
    pub fn encode(&self) -> [u8; CONFIG_LEN] {
        [
            self.poll_ms,
            self.optical_lockout_ms,
            self.press_ms,
            self.release_ms,
        ]
    }

    pub fn decode(b: &[u8]) -> Option<Self> {
        if b.len() != CONFIG_LEN {
            return None;
        }
        let c = Self {
            poll_ms: b[0],
            optical_lockout_ms: b[1],
            press_ms: b[2],
            release_ms: b[3],
        };
        let debounce = 1..=MAX_DEBOUNCE_MS;
        (POLL_INTERVALS.contains(&c.poll_ms)
            && c.optical_lockout_ms <= MAX_DEBOUNCE_MS
            && debounce.contains(&c.press_ms)
            && debounce.contains(&c.release_ms))
        .then_some(c)
    }

    /// Debounce mode per input.
    pub fn debounce_modes(&self) -> [Mode; NUM_INPUTS] {
        let mut m = [Mode::Stable {
            press_ms: self.press_ms,
            release_ms: self.release_ms,
        }; NUM_INPUTS];
        for i in OPTICAL_INPUTS {
            m[i] = Mode::Immediate {
                lockout_ms: self.optical_lockout_ms,
            };
        }
        m
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_and_validation() {
        let c = InputConfig::default();
        assert_eq!(c.encode(), [1, 1, 3, 5]);
        assert_eq!(InputConfig::decode(&c.encode()), Some(c));
        assert_eq!(InputConfig::decode(&[8, 0, 1, 30]).unwrap().poll_ms, 8);
        assert_eq!(InputConfig::decode(&[3, 1, 3, 5]), None); // 333 Hz
        assert_eq!(InputConfig::decode(&[1, 1, 0, 5]), None);
        assert_eq!(InputConfig::decode(&[1, 31, 3, 5]), None);
        assert_eq!(InputConfig::decode(&[1, 1, 3]), None);
    }

    #[test]
    fn modes_match_the_previous_fixed_table() {
        let m = InputConfig::default().debounce_modes();
        assert_eq!(m[0], Mode::Immediate { lockout_ms: 1 });
        assert_eq!(m[1], Mode::Immediate { lockout_ms: 1 });
        for mode in &m[2..] {
            assert_eq!(
                *mode,
                Mode::Stable {
                    press_ms: 3,
                    release_ms: 5
                }
            );
        }
    }
}
