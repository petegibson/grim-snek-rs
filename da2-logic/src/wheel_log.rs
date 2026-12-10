//! Diagnostic log of scroll-wheel encoder transitions.
//!
//! Every change of the encoder pins (and every sample where the decoder sent
//! a step) is recorded with a microsecond timestamp, the raw A/B state,
//! whether the decoder's position is a learnt shifted detent, and the wheel
//! step the decoder emitted for that sample. The host drains it through control report 0x30 (`crate::ctl`,
//! `tools/da2ctl.py wheel-log`). When full, new events are dropped and
//! counted until the host reads.

pub const CAPACITY: usize = 512;
/// Events per host report.
pub const PER_REPORT: usize = 8;
/// Encoded size of one event.
pub const EVENT_LEN: usize = 6;
/// Report body: count, dropped (saturating), events.
pub const REPORT_LEN: usize = 2 + PER_REPORT * EVENT_LEN;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Event {
    pub t_us: u32,
    /// Bits 0..1: raw state (A << 1 | B). Bit 7: at a learnt shifted detent.
    pub flags: u8,
    pub step: i8,
}

pub struct WheelLog {
    buf: [Event; CAPACITY],
    head: usize,
    len: usize,
    dropped: u32,
}

impl Default for WheelLog {
    fn default() -> Self {
        Self::new()
    }
}

impl WheelLog {
    pub const fn new() -> Self {
        Self {
            buf: [Event {
                t_us: 0,
                flags: 0,
                step: 0,
            }; CAPACITY],
            head: 0,
            len: 0,
            dropped: 0,
        }
    }

    pub fn push(&mut self, t_us: u32, state: u8, learnt: bool, step: i8) {
        if self.len == CAPACITY {
            self.dropped = self.dropped.saturating_add(1);
            return;
        }
        let flags = (state & 3) | if learnt { 0x80 } else { 0 };
        self.buf[(self.head + self.len) % CAPACITY] = Event { t_us, flags, step };
        self.len += 1;
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Moves up to [`PER_REPORT`] events into `out` (report body layout).
    pub fn drain_report(&mut self, out: &mut [u8; REPORT_LEN]) {
        out.fill(0);
        let n = self.len.min(PER_REPORT);
        out[0] = n as u8;
        out[1] = self.dropped.min(255) as u8;
        self.dropped = 0;
        for i in 0..n {
            let e = self.buf[self.head];
            self.head = (self.head + 1) % CAPACITY;
            let o = 2 + i * EVENT_LEN;
            out[o..o + 4].copy_from_slice(&e.t_us.to_le_bytes());
            out[o + 4] = e.flags;
            out[o + 5] = e.step as u8;
        }
        self.len -= n;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drains_in_order_in_chunks() {
        let mut l = WheelLog::new();
        for i in 0..10u32 {
            l.push(1000 + i, (i % 4) as u8, i == 3, if i == 5 { -1 } else { 0 });
        }
        let mut r = [0u8; REPORT_LEN];
        l.drain_report(&mut r);
        assert_eq!((r[0], r[1]), (8, 0));
        assert_eq!(&r[2..6], &1000u32.to_le_bytes());
        assert_eq!(r[2 + 3 * EVENT_LEN + 4], 0x83);
        assert_eq!(r[2 + 5 * EVENT_LEN + 5] as i8, -1);
        l.drain_report(&mut r);
        assert_eq!(r[0], 2);
        assert_eq!(&r[2..6], &1008u32.to_le_bytes());
        l.drain_report(&mut r);
        assert_eq!(r[0], 0);
        assert!(l.is_empty());
    }

    #[test]
    fn overflow_counts_dropped_events() {
        let mut l = WheelLog::new();
        for i in 0..CAPACITY as u32 + 3 {
            l.push(i, 0, false, 0);
        }
        assert_eq!(l.len(), CAPACITY);
        let mut r = [0u8; REPORT_LEN];
        l.drain_report(&mut r);
        assert_eq!(r[1], 3);
        l.drain_report(&mut r);
        assert_eq!(r[1], 0);
    }
}
