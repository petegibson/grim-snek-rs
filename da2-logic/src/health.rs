//! Failure detection and restart scheduling for a peripheral (sensor, LED
//! driver), so a glitch (static discharge, a power dip) heals itself
//! instead of leaving the part dead until the next plug-in.
//!
//! While the part is up, [`Health::due`] asks for a cheap check every
//! [`CHECK_MS`]; [`MISSES`] failed checks in a row, or a failed operation
//! ([`Health::failed`]), mark it down. While down it asks for a restart,
//! first after [`RETRY_MIN_MS`] and then backing off to [`RETRY_MAX_MS`],
//! because a restart blocks the main loop (the sensor's takes ~100 ms).

/// Interval between checks while up (ms).
pub const CHECK_MS: u32 = 500;
/// Failed checks in a row that mark the part down.
pub const MISSES: u8 = 2;
/// First restart delay after going down (ms); doubles per failed restart.
pub const RETRY_MIN_MS: u32 = 1000;
/// Longest restart delay (ms).
pub const RETRY_MAX_MS: u32 = 32_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// Check the part (e.g. read an ID register), then call [`Health::checked`].
    Check,
    /// Restart the part, then call [`Health::restarted`].
    Restart,
}

#[derive(Clone, Copy, Debug)]
pub struct Health {
    up: bool,
    misses: u8,
    since: u32,
    retry_ms: u32,
}

impl Health {
    /// After the first start attempt at `now`.
    pub fn new(up: bool, now: u32) -> Self {
        Self {
            up,
            misses: 0,
            since: now,
            retry_ms: RETRY_MIN_MS,
        }
    }

    pub fn is_up(&self) -> bool {
        self.up
    }

    /// What to do now, if anything.
    pub fn due(&self, now: u32) -> Option<Action> {
        let wait = if self.up { CHECK_MS } else { self.retry_ms };
        (now.wrapping_sub(self.since) >= wait).then_some(if self.up {
            Action::Check
        } else {
            Action::Restart
        })
    }

    /// Result of an [`Action::Check`]. True if this marked the part down.
    pub fn checked(&mut self, now: u32, good: bool) -> bool {
        self.since = now;
        if good {
            self.misses = 0;
            return false;
        }
        self.misses = self.misses.saturating_add(1);
        if self.up && self.misses >= MISSES {
            self.down(now);
            return true;
        }
        false
    }

    /// An operation on the part failed: mark it down. True if it was up.
    pub fn failed(&mut self, now: u32) -> bool {
        let was = self.up;
        if was {
            self.down(now);
        }
        was
    }

    /// Result of an [`Action::Restart`].
    pub fn restarted(&mut self, now: u32, good: bool) {
        self.since = now;
        if good {
            self.up = true;
            self.misses = 0;
            self.retry_ms = RETRY_MIN_MS;
        } else {
            self.retry_ms = (self.retry_ms * 2).min(RETRY_MAX_MS);
        }
    }

    fn down(&mut self, now: u32) {
        self.up = false;
        self.misses = 0;
        self.since = now;
        self.retry_ms = RETRY_MIN_MS;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_while_up_and_goes_down_after_misses() {
        let mut h = Health::new(true, 0);
        assert_eq!(h.due(CHECK_MS - 1), None);
        assert_eq!(h.due(CHECK_MS), Some(Action::Check));
        assert!(!h.checked(500, false));
        assert!(h.is_up());
        // A good check in between resets the count.
        assert!(!h.checked(1000, true));
        assert!(!h.checked(1500, false));
        assert!(h.checked(2000, false));
        assert!(!h.is_up());
        assert_eq!(h.due(2000 + RETRY_MIN_MS - 1), None);
        assert_eq!(h.due(2000 + RETRY_MIN_MS), Some(Action::Restart));
    }

    #[test]
    fn restart_backs_off_then_recovers() {
        let mut h = Health::new(false, 0);
        let mut t = 0;
        let mut waits = vec![];
        for _ in 0..8 {
            let start = t;
            while h.due(t).is_none() {
                t += 1;
            }
            waits.push(t - start);
            h.restarted(t, false);
        }
        assert_eq!(waits, [1000, 2000, 4000, 8000, 16000, 32000, 32000, 32000]);
        h.restarted(t, true);
        assert!(h.is_up());
        assert_eq!(h.due(t + CHECK_MS), Some(Action::Check));
        // A failed operation restarts quickly again.
        assert!(h.failed(t + 10));
        assert!(!h.failed(t + 11));
        assert_eq!(h.due(t + 10 + RETRY_MIN_MS), Some(Action::Restart));
    }

    #[test]
    fn survives_clock_wrap() {
        let mut h = Health::new(true, u32::MAX - 100);
        assert_eq!(h.due(CHECK_MS - 101), Some(Action::Check));
        h.checked(5, true);
        assert_eq!(h.due(6), None);
    }
}
