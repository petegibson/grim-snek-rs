//! Click macro: record timed HID button changes, then loop them.
//!
//! Driven once per millisecond tick from the main loop. Times are in ms
//! (wrapping `u32`). While recording, the live clicks still go to the host;
//! the recording is the HID button mask over time, measured from the moment
//! recording started. The loop length is the whole time the record button
//! was held, so pauses before the first and after the last click are kept.

/// Maximum number of recorded button changes.
pub const MAX_EVENTS: usize = 256;
/// Shortest loop. Guards against a zero-length loop spinning.
pub const MIN_LOOP_MS: u32 = 20;
/// Longest recording; later changes are ignored.
pub const MAX_LOOP_MS: u32 = 10 * 60 * 1000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// Nothing recorded, or recording cleared.
    Empty,
    Recording,
    Playing,
    /// A recording exists but is not playing.
    Paused,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Event {
    at_ms: u32,
    mask: u8,
}

pub struct Macro {
    events: [Event; MAX_EVENTS],
    len: usize,
    loop_ms: u32,
    state: State,
    /// Recording or playback start time.
    start: u32,
    /// Last mask seen while recording.
    last_mask: u8,
}

impl Default for Macro {
    fn default() -> Self {
        Self::new()
    }
}

impl Macro {
    pub const fn new() -> Self {
        Self {
            events: [Event { at_ms: 0, mask: 0 }; MAX_EVENTS],
            len: 0,
            loop_ms: 0,
            state: State::Empty,
            start: 0,
            last_mask: 0,
        }
    }

    pub fn state(&self) -> State {
        self.state
    }

    /// Starts a new recording (discarding any previous one). `mask` is the
    /// HID button mask held right now.
    pub fn start_recording(&mut self, now: u32, mask: u8) {
        self.len = 0;
        self.state = State::Recording;
        self.start = now;
        self.last_mask = 0;
        self.record(now, mask);
    }

    /// Feeds the live HID button mask while recording.
    pub fn record(&mut self, now: u32, mask: u8) {
        if self.state != State::Recording || mask == self.last_mask {
            return;
        }
        let at_ms = now.wrapping_sub(self.start);
        if self.len < MAX_EVENTS && at_ms <= MAX_LOOP_MS {
            self.events[self.len] = Event { at_ms, mask };
            self.len += 1;
            self.last_mask = mask;
        }
    }

    /// Ends the recording. Starts looping if any click was recorded;
    /// otherwise (a tap) clears everything.
    pub fn finish_recording(&mut self, now: u32) {
        if self.state != State::Recording {
            return;
        }
        let clicked = self.events[..self.len].iter().any(|e| e.mask != 0);
        if !clicked {
            self.clear();
            return;
        }
        let held = now.wrapping_sub(self.start).min(MAX_LOOP_MS);
        let last = self.events[self.len - 1].at_ms;
        self.loop_ms = held.max(last + 1).max(MIN_LOOP_MS);
        self.state = State::Playing;
        self.start = now;
    }

    /// Pause / resume. Resuming restarts the loop from the beginning.
    pub fn toggle(&mut self, now: u32) {
        match self.state {
            State::Playing => self.state = State::Paused,
            State::Paused => {
                self.state = State::Playing;
                self.start = now;
            }
            State::Empty | State::Recording => {}
        }
    }

    /// Stops playback or recording but keeps a finished recording.
    pub fn pause(&mut self) {
        match self.state {
            State::Playing => self.state = State::Paused,
            State::Recording => self.clear(),
            _ => {}
        }
    }

    pub fn clear(&mut self) {
        self.len = 0;
        self.state = State::Empty;
    }

    /// HID buttons the playback holds at `now` (0 unless playing).
    pub fn output(&self, now: u32) -> u8 {
        if self.state != State::Playing {
            return 0;
        }
        let t = now.wrapping_sub(self.start) % self.loop_ms;
        self.events[..self.len]
            .iter()
            .take_while(|e| e.at_ms <= t)
            .last()
            .map_or(0, |e| e.mask)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn play(m: &Macro, from: u32, to: u32) -> Vec<(u32, u8)> {
        let mut out = vec![];
        let mut last = 0;
        for t in from..to {
            let v = m.output(t);
            if v != last {
                out.push((t - from, v));
                last = v;
            }
        }
        out
    }

    #[test]
    fn records_and_loops_with_timing() {
        let mut m = Macro::new();
        m.start_recording(1000, 0);
        m.record(1100, 1); // left down at +100
        m.record(1150, 0); // up at +150
        m.record(1400, 1); // down at +400
        m.record(1420, 0);
        m.finish_recording(1500); // loop length 500
        assert_eq!(m.state(), State::Playing);
        let seq = play(&m, 2000, 3000);
        assert_eq!(
            seq,
            [
                (100, 1),
                (150, 0),
                (400, 1),
                (420, 0),
                (600, 1),
                (650, 0),
                (900, 1),
                (920, 0)
            ]
        );
    }

    #[test]
    fn button_held_at_loop_end_is_released_at_wrap() {
        let mut m = Macro::new();
        m.start_recording(0, 0);
        m.record(10, 2);
        m.finish_recording(50); // right still held
        assert_eq!(m.output(60), 2);
        assert_eq!(m.output(100), 0); // wrapped to t=0
        assert_eq!(m.output(110), 2);
    }

    #[test]
    fn tap_without_clicks_clears() {
        let mut m = Macro::new();
        m.start_recording(0, 0);
        m.record(10, 1);
        m.record(20, 0);
        m.finish_recording(100);
        assert_eq!(m.state(), State::Playing);
        m.start_recording(200, 0);
        m.finish_recording(250);
        assert_eq!(m.state(), State::Empty);
        assert_eq!(m.output(300), 0);
    }

    #[test]
    fn toggle_pauses_and_restarts() {
        let mut m = Macro::new();
        m.start_recording(0, 0);
        m.record(0, 1);
        m.record(5, 0);
        m.finish_recording(40);
        m.toggle(50);
        assert_eq!(m.state(), State::Paused);
        assert_eq!(m.output(50), 0);
        m.toggle(1000);
        assert_eq!(m.output(1000), 1);
        assert_eq!(m.output(1005), 0);
    }

    #[test]
    fn short_loop_and_wrapping_clock() {
        let mut m = Macro::new();
        let t0 = u32::MAX - 5;
        m.start_recording(t0, 1); // pressed at start
        m.record(t0.wrapping_add(3), 0);
        m.finish_recording(t0.wrapping_add(4));
        assert_eq!(m.state(), State::Playing);
        let s = t0.wrapping_add(4);
        assert_eq!(m.output(s), 1);
        assert_eq!(m.output(s.wrapping_add(3)), 0);
        assert_eq!(m.output(s.wrapping_add(MIN_LOOP_MS)), 1);
    }

    #[test]
    fn pause_during_recording_discards_it() {
        let mut m = Macro::new();
        m.start_recording(0, 0);
        m.record(1, 1);
        m.pause();
        assert_eq!(m.state(), State::Empty);
    }
}
