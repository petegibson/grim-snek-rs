//! Device-wide input timing: USB report rate and button debounce.

use crate::buttons::NUM_INPUTS;
use crate::debounce::Mode;

/// Encoded size of [`InputConfig`].
pub const CONFIG_LEN: usize = 5;
/// Encoded size before the flags byte (settings format 4, protocol 5).
pub const CONFIG_V1_LEN: usize = 4;
/// Flags bit 0: mechanical buttons use [`Mode::Eager`].
const MECH_EAGER: u8 = 1 << 0;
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
    /// Mechanical buttons report the first edge at once and use `press_ms` /
    /// `release_ms` as lockouts instead ([`Mode::Eager`]).
    pub mech_eager: bool,
}

impl Default for InputConfig {
    /// 1000 Hz; debounce as measured on the test mouse (`hardware.md`).
    fn default() -> Self {
        Self {
            poll_ms: 1,
            optical_lockout_ms: 1,
            press_ms: 3,
            release_ms: 5,
            mech_eager: false,
        }
    }
}

impl InputConfig {
    /// `[poll_ms, optical_lockout_ms, press_ms, release_ms, flags]`
    /// (flags bit 0: mechanical eager).
    pub fn encode(&self) -> [u8; CONFIG_LEN] {
        [
            self.poll_ms,
            self.optical_lockout_ms,
            self.press_ms,
            self.release_ms,
            self.mech_eager as u8 * MECH_EAGER,
        ]
    }

    /// Decodes [`CONFIG_LEN`] bytes, or the [`CONFIG_V1_LEN`] bytes of
    /// settings format 4 (no flags).
    pub fn decode(b: &[u8]) -> Option<Self> {
        let flags = match b.len() {
            CONFIG_LEN if b[4] & !MECH_EAGER == 0 => b[4],
            CONFIG_V1_LEN => 0,
            _ => return None,
        };
        let c = Self {
            poll_ms: b[0],
            optical_lockout_ms: b[1],
            press_ms: b[2],
            release_ms: b[3],
            mech_eager: flags & MECH_EAGER != 0,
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
        let (press_ms, release_ms) = (self.press_ms, self.release_ms);
        let mech = if self.mech_eager {
            Mode::Eager { press_ms, release_ms }
        } else {
            Mode::Stable { press_ms, release_ms }
        };
        let mut m = [mech; NUM_INPUTS];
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
        assert_eq!(c.encode(), [1, 1, 3, 5, 0]);
        assert_eq!(InputConfig::decode(&c.encode()), Some(c));
        assert_eq!(InputConfig::decode(&[8, 0, 1, 30, 0]).unwrap().poll_ms, 8);
        assert_eq!(InputConfig::decode(&[3, 1, 3, 5, 0]), None); // 333 Hz
        assert_eq!(InputConfig::decode(&[1, 1, 0, 5, 0]), None);
        assert_eq!(InputConfig::decode(&[1, 31, 3, 5, 0]), None);
        assert_eq!(InputConfig::decode(&[1, 1, 3, 5, 2]), None); // unknown flag
        assert_eq!(InputConfig::decode(&[1, 1, 3]), None);
        // Settings format 4: no flags byte.
        assert_eq!(InputConfig::decode(&[1, 1, 3, 5]), Some(c));
        let eager = InputConfig::decode(&[1, 1, 4, 6, 1]).unwrap();
        assert!(eager.mech_eager);
        assert_eq!(eager.debounce_modes()[2], Mode::Eager { press_ms: 4, release_ms: 6 });
        assert_eq!(eager.debounce_modes()[0], Mode::Immediate { lockout_ms: 1 });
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
