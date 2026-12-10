//! Motion accumulation between USB reports.
//!
//! The sensor is polled every millisecond; if a USB report cannot be sent
//! (host busy, endpoint still full) the deltas must not be lost. They are
//! summed here and handed out in report-sized pieces, keeping any excess for
//! the next report.

#[derive(Clone, Copy, Debug, Default)]
pub struct MotionAccumulator {
    x: i32,
    y: i32,
    wheel: i32,
}

/// Saturation bound for the internal sums (prevents runaway if the host stops
/// polling for a long time).
const SUM_LIMIT: i32 = 1 << 20;

impl MotionAccumulator {
    pub const fn new() -> Self {
        Self {
            x: 0,
            y: 0,
            wheel: 0,
        }
    }

    pub fn add_motion(&mut self, dx: i16, dy: i16) {
        self.x = (self.x + dx as i32).clamp(-SUM_LIMIT, SUM_LIMIT);
        self.y = (self.y + dy as i32).clamp(-SUM_LIMIT, SUM_LIMIT);
    }

    pub fn add_wheel(&mut self, steps: i8) {
        self.wheel = (self.wheel + steps as i32).clamp(-SUM_LIMIT, SUM_LIMIT);
    }

    pub fn is_empty(&self) -> bool {
        self.x == 0 && self.y == 0 && self.wheel == 0
    }

    /// Peek at what [`take`](Self::take) would return, without removing it.
    pub fn peek(&self, xy_limit: i16, wheel_limit: i8) -> (i16, i16, i8) {
        let xl = xy_limit.unsigned_abs() as i32;
        let wl = wheel_limit.unsigned_abs() as i32;
        (
            self.x.clamp(-xl, xl) as i16,
            self.y.clamp(-xl, xl) as i16,
            self.wheel.clamp(-wl, wl) as i8,
        )
    }

    /// Remove and return up to `±xy_limit` / `±wheel_limit` of motion.
    pub fn take(&mut self, xy_limit: i16, wheel_limit: i8) -> (i16, i16, i8) {
        let (x, y, w) = self.peek(xy_limit, wheel_limit);
        self.commit(x, y, w);
        (x, y, w)
    }

    /// Remove an amount previously returned by [`peek`](Self::peek) (use after
    /// the report was actually accepted by the USB stack).
    pub fn commit(&mut self, x: i16, y: i16, wheel: i8) {
        self.x -= x as i32;
        self.y -= y as i32;
        self.wheel -= wheel as i32;
    }

    pub fn clear(&mut self) {
        *self = Self::new();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums_and_takes() {
        let mut m = MotionAccumulator::new();
        m.add_motion(3, -4);
        m.add_motion(2, 1);
        m.add_wheel(1);
        assert_eq!(m.take(i16::MAX, 127), (5, -3, 1));
        assert!(m.is_empty());
    }

    #[test]
    fn excess_is_kept_for_next_report() {
        let mut m = MotionAccumulator::new();
        m.add_motion(30000, -30000);
        m.add_motion(30000, -30000);
        assert_eq!(m.take(32767, 127), (32767, -32767, 0));
        assert_eq!(m.take(32767, 127), (27233, -27233, 0));
        assert!(m.is_empty());
    }

    #[test]
    fn boot_sized_takes() {
        let mut m = MotionAccumulator::new();
        m.add_motion(300, 0);
        assert_eq!(m.take(127, 127).0, 127);
        assert_eq!(m.take(127, 127).0, 127);
        assert_eq!(m.take(127, 127).0, 46);
    }

    #[test]
    fn peek_then_commit() {
        let mut m = MotionAccumulator::new();
        m.add_motion(10, 10);
        let (x, y, w) = m.peek(i16::MAX, 127);
        assert!(!m.is_empty());
        m.commit(x, y, w);
        assert!(m.is_empty());
    }

    #[test]
    fn saturates() {
        let mut m = MotionAccumulator::new();
        for _ in 0..100 {
            m.add_motion(i16::MAX, i16::MIN);
        }
        let (x, y, _) = m.peek(i16::MAX, 127);
        assert_eq!((x, y), (i16::MAX, -i16::MAX));
    }
}
