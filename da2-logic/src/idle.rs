//! LED idle timeout: the LEDs fade out (or down to the idle brightness)
//! after a period without activity and come back on the next deliberate use
//! of the mouse.
//!
//! Activity is:
//! * any button change, wheel step or LED/profile write from the host:
//!   wakes immediately ([`Idle::activity`]);
//! * sensor motion, but only once it adds up to a real movement
//!   ([`Idle::motion`]): the net displacement since the first motion of a
//!   [`MOTION_WINDOW_MS`] window must reach the configured wake distance.
//!   Vibration from footsteps or a bumped desk gives a few counts back and
//!   forth (which cancel) or a small one-off shift, and neither wakes the
//!   LEDs nor keeps them awake.
//!
//! Macro playback is not activity, so its LEDs fade too.
//!
//! Only the LEDs are affected: pointer motion and buttons always go to the
//! host.

/// Encoded size of [`IdleConfig`].
pub const CONFIG_LEN: usize = 4;
/// Motion must reach the wake distance within this long of its first count.
pub const MOTION_WINDOW_MS: u32 = 1000;
/// Fade from full to the idle brightness once the timeout has passed (ms).
pub const FADE_MS: u32 = 2000;

/// Device-wide idle settings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IdleConfig {
    /// Seconds without activity before the LEDs fade; 0 = never (default).
    pub timeout_s: u16,
    /// Net sensor movement that counts as activity, in mm (0 = any motion).
    pub wake_mm: u8,
    /// Brightness while idle, scaling the normal LED output: 0 = off,
    /// 255 = unchanged; default 10 (a faint glow).
    pub brightness: u8,
}

impl Default for IdleConfig {
    fn default() -> Self {
        Self {
            timeout_s: 0,
            wake_mm: 5,
            brightness: 10,
        }
    }
}

impl IdleConfig {
    /// `[timeout_s (u16 LE), wake_mm, brightness]`.
    pub fn encode(&self) -> [u8; CONFIG_LEN] {
        let t = self.timeout_s.to_le_bytes();
        [t[0], t[1], self.wake_mm, self.brightness]
    }

    pub fn decode(b: &[u8]) -> Option<Self> {
        if b.len() != CONFIG_LEN {
            return None;
        }
        Some(Self {
            timeout_s: u16::from_le_bytes([b[0], b[1]]),
            wake_mm: b[2],
            brightness: b[3],
        })
    }

    /// The wake distance in sensor counts at `cpi`.
    pub fn wake_counts(&self, cpi: u16) -> u32 {
        // counts = mm × CPI / 25.4
        u32::from(self.wake_mm) * u32::from(cpi) * 10 / 254
    }
}

/// Tracks activity; [`level`](Idle::level) gives the LED brightness factor.
#[derive(Clone, Copy, Debug)]
pub struct Idle {
    last_active: u32,
    /// Fully faded: stays dark (without relying on the ms clock, which
    /// wraps after 49 days) until the next activity.
    asleep: bool,
    /// Current motion window: start time and net displacement.
    window: Option<(u32, i32, i32)>,
}

impl Idle {
    pub fn new(now: u32) -> Self {
        Self {
            last_active: now,
            asleep: false,
            window: None,
        }
    }

    /// Deliberate input: buttons, wheel, host LED writes.
    /// The fade has ended at the idle brightness.
    pub fn asleep(&self) -> bool {
        self.asleep
    }

    pub fn activity(&mut self, now: u32) {
        self.last_active = now;
        self.asleep = false;
    }

    /// Sensor motion `(dx, dy)`; counts as activity once the net movement
    /// within a window reaches `threshold` counts
    /// ([`IdleConfig::wake_counts`]). True if it did.
    pub fn motion(&mut self, now: u32, dx: i16, dy: i16, threshold: u32) -> bool {
        if dx == 0 && dy == 0 {
            return false;
        }
        let (start, x, y) = match self.window {
            Some((start, x, y)) if now.wrapping_sub(start) < MOTION_WINDOW_MS => (start, x, y),
            _ => (now, 0, 0),
        };
        let (x, y) = (x + i32::from(dx), y + i32::from(dy));
        // Euclidean distance; i64 so large thresholds cannot overflow.
        let d2 = i64::from(x).pow(2) + i64::from(y).pow(2);
        if d2 >= i64::from(threshold).pow(2) {
            self.activity(now);
            self.window = None;
            true
        } else {
            self.window = Some((start, x, y));
            false
        }
    }

    /// LED brightness factor at `now` (65535 = full): full while active,
    /// fading to the idle brightness over [`FADE_MS`] after `timeout_s`
    /// seconds without activity. The fade is even in the square root of
    /// the light (gamma 2), so it does not rush through the dim end.
    pub fn level(&mut self, now: u32, cfg: &IdleConfig) -> u16 {
        const FULL: u16 = u16::MAX;
        if cfg.timeout_s == 0 {
            self.asleep = false;
            return FULL;
        }
        let low = u16::from(cfg.brightness) * 257;
        if self.asleep {
            return low;
        }
        let timeout = u32::from(cfg.timeout_s) * 1000;
        let idle = now.wrapping_sub(self.last_active);
        if idle < timeout {
            FULL
        } else if idle - timeout < FADE_MS {
            // s = sqrt(level × 65535), from full down to the idle level.
            let hi = u64::from(FULL);
            let lo = u64::from(isqrt(u32::from(low) * u32::from(FULL)));
            let s = hi - (hi - lo) * u64::from(idle - timeout) / u64::from(FADE_MS);
            (s * s / hi) as u16
        } else {
            self.asleep = true;
            low
        }
    }
}

/// Integer square root.
pub fn isqrt(n: u32) -> u32 {
    let (mut lo, mut hi) = (0u32, 65536u32);
    while hi - lo > 1 {
        let mid = (lo + hi) / 2;
        if u64::from(mid) * u64::from(mid) <= u64::from(n) {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    lo
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg(timeout_s: u16) -> IdleConfig {
        IdleConfig {
            timeout_s,
            wake_mm: 5,
            brightness: 0,
        }
    }

    #[test]
    fn config_round_trips_and_defaults_to_no_timeout() {
        let c = IdleConfig::default();
        assert_eq!((c.timeout_s, c.wake_mm, c.brightness), (0, 5, 10));
        assert_eq!(IdleConfig::decode(&c.encode()), Some(c));
        assert_eq!(c.encode(), [0, 0, 5, 10]);
        assert_eq!(IdleConfig::decode(&[0, 0, 0]), None);
        // 5 mm at 1600 CPI ≈ 315 counts.
        assert_eq!(c.wake_counts(1600), 314);
    }

    #[test]
    fn fades_after_timeout_and_buttons_wake_immediately() {
        let mut i = Idle::new(0);
        assert_eq!(i.level(9_999, &cfg(10)), 65535);
        assert_eq!(i.level(10_000, &cfg(10)), 65535);
        // Half way in square-root terms: a quarter of the light.
        assert_eq!(i.level(10_000 + FADE_MS / 2, &cfg(10)), 16384);
        assert_eq!(i.level(10_000 + FADE_MS, &cfg(10)), 0);
        // Stays dark even after the clock wraps.
        assert_eq!(i.level(5, &cfg(10)), 0);
        i.activity(20_000);
        assert_eq!(i.level(20_000, &cfg(10)), 65535);
    }

    #[test]
    fn fade_steps_are_small_at_the_dim_end() {
        let mut i = Idle::new(0);
        let c = IdleConfig {
            timeout_s: 1,
            wake_mm: 5,
            brightness: 2,
        };
        let mut prev = i.level(1000, &c);
        for ms in (1002..1000 + FADE_MS).step_by(2) {
            let l = i.level(ms, &c);
            assert!(l <= prev);
            // Near the end, at most 3% less light per 2 ms.
            if l < 10 * 257 {
                assert!(u32::from(prev - l) * 100 <= u32::from(prev) * 3, "{ms}: {prev} -> {l}");
            }
            prev = l;
        }
    }

    #[test]
    fn fades_down_to_the_idle_brightness() {
        let mut i = Idle::new(0);
        let c = IdleConfig {
            timeout_s: 10,
            wake_mm: 5,
            brightness: 55,
        };
        let mid = i.level(10_000 + FADE_MS / 2, &c);
        assert!((35_000..35_300).contains(&mid), "{mid}");
        assert_eq!(i.level(10_000 + FADE_MS, &c), 55 * 257);
        assert_eq!(i.level(99_000, &c), 55 * 257);
    }

    #[test]
    fn zero_timeout_never_fades() {
        let mut i = Idle::new(0);
        assert_eq!(i.level(u32::MAX / 2, &cfg(0)), 65535);
    }

    #[test]
    fn vibration_does_not_wake() {
        let mut i = Idle::new(0);
        assert_eq!(i.level(20_000, &cfg(10)), 0);
        let threshold = IdleConfig::default().wake_counts(1600);
        // Jitter back and forth for a minute, plus small one-off shifts.
        for t in 0..60_000u32 {
            let d = if t % 2 == 0 { 3 } else { -3 };
            i.motion(20_000 + t, d, -d, threshold);
        }
        i.motion(90_000, 40, 0, threshold);
        i.motion(91_500, 40, 0, threshold); // new window: does not add up
        assert_eq!(i.level(92_000, &cfg(10)), 0);
    }

    #[test]
    fn slow_creep_does_not_wake_but_a_real_move_does() {
        let mut i = Idle::new(0);
        assert_eq!(i.level(20_000, &cfg(10)), 0);
        // 1 count every 10 ms never adds up to 314 within a second.
        for t in (0..60_000u32).step_by(10) {
            i.motion(20_000 + t, 1, 1, 314);
        }
        assert_eq!(i.level(80_000, &cfg(10)), 0);
        // A deliberate 6 mm move over 100 ms.
        for t in 0..100u32 {
            i.motion(100_000 + t, 4, 0, 314);
        }
        assert_eq!(i.level(100_100, &cfg(10)), 65535);
    }

    #[test]
    fn small_motion_does_not_keep_the_leds_awake() {
        let mut i = Idle::new(0);
        for t in (0..20_000u32).step_by(500) {
            i.motion(t, 2, 0, 314);
        }
        assert_eq!(i.level(20_000, &cfg(10)), 0);
    }

    #[test]
    fn zero_wake_distance_wakes_on_any_motion() {
        let mut i = Idle::new(0);
        assert_eq!(i.level(20_000, &cfg(10)), 0);
        i.motion(20_001, 0, 1, 0);
        assert_eq!(i.level(20_001, &cfg(10)), 65535);
    }
}
