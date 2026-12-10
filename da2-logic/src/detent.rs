//! Detent-aware scroll-wheel decoder.
//!
//! The wheel's encoder makes `per_detent` quadrature transitions per detent
//! (2 or 4) and the wheel rests in one encoder state (4 per detent) or one
//! pair of states (2 per detent: 00/11 or 01/10), set by [`WheelConfig`].
//! Positions where the wheel rests are "cores"; the positions between them
//! are passed on the way to the next detent.
//!
//! On the DeathAdder V2 test wheel (2 per detent, 24 detents, captures in
//! `tests/data/`) a few detents per turn sit half a transition early, right
//! on the switch point between a core and the position before it:
//!
//! * approached from one side the wheel stops one transition short of the
//!   core, so stepping on arrival at a core misses the step until the wheel
//!   is pushed a little further;
//! * approached from the other side the contacts chatter between the two
//!   states for tens of milliseconds.
//!
//! The decoder therefore:
//!
//! 1. **Debounces** the contacts: a new state is accepted once it has been
//!    stable for `debounce` samples. Genuine states last ≥ 1 ms even in fast
//!    flicks; most bounce lasts one 250 µs sample.
//! 2. **Tracks position** around the `detents × per_detent` transitions of a
//!    turn.
//! 3. **Steps on arrival** at a detent: a core, or a position between cores
//!    learnt to belong to the core on one side (a shifted detent). Positions
//!    not learnt are neutral, so bounce or chatter between a detent and a
//!    neutral position never steps.
//! 4. **Learns shifted detents** from where the wheel comes to rest (sits
//!    still for `rest_samples`). When it rests between cores and its
//!    previous or next rest is at one of the two neighbouring cores (but not
//!    both), that position is a separate detent from the core, so it belongs
//!    with the other one. A nudge off a detent and back (rest at the same
//!    core before and after) teaches nothing.
//!
//! Learning restarts at power-up, when the configuration changes and after
//! an invalid (double-bit) transition, which leaves the position uncertain.
//! Until a shifted detent has been learnt, or with `detents = 0` (learning
//! off, for a wheel whose detent count is unknown), it behaves like a plain
//! arrival decoder.

/// Largest supported `detents × per_detent`.
pub const MAX_POSITIONS: usize = 240;
/// Ring size used when learning is off (any multiple of 4).
const UNLEARNT_POSITIONS: u8 = 240;
/// A learnt pairing saturates at this score (votes against it subtract).
const MAX_SCORE: i8 = 3;
/// Encoded size of a [`WheelConfig`].
pub const CONFIG_LEN: usize = 4;

/// Scroll-wheel encoder geometry and direction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WheelConfig {
    /// Quadrature transitions per detent: 2 or 4.
    pub per_detent: u8,
    /// Detents per revolution; 0 turns learning off.
    pub detents: u8,
    /// A state the wheel rests in, as `A << 1 | B`. With 2 per detent the
    /// state with both contacts flipped is a rest state too.
    pub rest_state: u8,
    /// Reverse the scroll direction.
    pub invert: bool,
}

impl Default for WheelConfig {
    /// The DeathAdder V2 test wheel.
    fn default() -> Self {
        Self {
            per_detent: 2,
            detents: 24,
            rest_state: 0b00,
            invert: true,
        }
    }
}

impl WheelConfig {
    pub fn is_valid(&self) -> bool {
        matches!(self.per_detent, 2 | 4)
            && self.detents as usize * self.per_detent as usize <= MAX_POSITIONS
            && self.rest_state <= 3
    }

    /// `[per_detent, detents, rest_state, invert]`.
    pub fn encode(&self) -> [u8; CONFIG_LEN] {
        [
            self.per_detent,
            self.detents,
            self.rest_state,
            self.invert as u8,
        ]
    }

    pub fn decode(b: &[u8]) -> Option<Self> {
        if b.len() != CONFIG_LEN || b[3] > 1 {
            return None;
        }
        let c = Self {
            per_detent: b[0],
            detents: b[1],
            rest_state: b[2],
            invert: b[3] == 1,
        };
        c.is_valid().then_some(c)
    }

    fn positions(&self) -> u8 {
        match self.detents {
            0 => UNLEARNT_POSITIONS,
            d => d * self.per_detent,
        }
    }
}

/// Raw direction of a transition: +1 / -1, 0 for none or both bits.
/// "+" Gray order: 00 → 01 → 11 → 10 → 00.
const TABLE: [[i8; 4]; 4] = [
    //        to: 00  01  10  11
    /* 00 */ [0, 1, -1, 0],
    /* 01 */ [-1, 0, 0, 1],
    /* 10 */ [1, 0, 0, -1],
    /* 11 */ [0, -1, 1, 0],
];

/// Gray index of a state (00=0, 01=1, 11=2, 10=3): position mod 4.
const GRAY: [u8; 4] = [0, 1, 3, 2];

fn state(a: bool, b: bool) -> u8 {
    ((a as u8) << 1) | b as u8
}

#[derive(Clone, Debug)]
pub struct DetentDecoder {
    cfg: WheelConfig,
    /// Ring size: transitions per revolution.
    n: u8,
    /// Gray index of the rest state, mod `per_detent`.
    phase: u8,
    /// Last raw sample and how many samples it has been stable.
    raw: u8,
    raw_count: u8,
    debounce: u8,
    /// Accepted (debounced) state and position.
    state: u8,
    pos: u8,
    /// Direction of the last accepted move.
    dir: i8,
    /// Core position of the detent last stepped to; None until known.
    committed: Option<u8>,
    idle: u16,
    rest_samples: u16,
    /// The last two rest positions, most recent first.
    rests: [Option<u8>; 2],
    /// Per position between cores: > 0 belongs with the next core, < 0 with
    /// the previous one, 0 neutral.
    score: [i8; MAX_POSITIONS],
    invalid: u32,
}

impl DetentDecoder {
    /// `debounce`: samples a new state must be stable to be accepted.
    /// `rest_samples`: samples without movement that count as resting.
    /// An invalid `cfg` falls back to the default.
    pub fn new(a: bool, b: bool, cfg: WheelConfig, debounce: u8, rest_samples: u16) -> Self {
        let cfg = if cfg.is_valid() {
            cfg
        } else {
            WheelConfig::default()
        };
        let s = state(a, b);
        let mut d = Self {
            cfg,
            n: cfg.positions(),
            phase: GRAY[cfg.rest_state as usize] % cfg.per_detent,
            raw: s,
            raw_count: u8::MAX,
            debounce: debounce.max(1),
            state: s,
            pos: GRAY[s as usize],
            dir: 0,
            committed: None,
            idle: 0,
            rest_samples: rest_samples.max(1),
            rests: [None; 2],
            score: [0; MAX_POSITIONS],
            invalid: 0,
        };
        if d.offset(d.pos) == 0 {
            d.committed = Some(d.pos);
        }
        d
    }

    pub fn config(&self) -> WheelConfig {
        self.cfg
    }

    /// `p + d` around the ring.
    fn add(&self, p: u8, d: i8) -> u8 {
        (p as i16 + d as i16).rem_euclid(self.n as i16) as u8
    }

    /// Signed distance `to - from` around the ring.
    fn diff(&self, to: u8, from: u8) -> i16 {
        let n = self.n as i16;
        (to as i16 - from as i16 + n / 2).rem_euclid(n) - n / 2
    }

    /// Transitions past the previous core (0 at a core).
    fn offset(&self, p: u8) -> u8 {
        (p as i16 - self.phase as i16).rem_euclid(self.cfg.per_detent as i16) as u8
    }

    /// The cores either side of a position between cores.
    fn cores(&self, p: u8) -> (u8, u8) {
        let k = self.offset(p) as i8;
        (self.add(p, -k), self.add(p, self.cfg.per_detent as i8 - k))
    }

    /// Detent that position `p` belongs to (its core), if any.
    fn detent_of(&self, p: u8) -> Option<u8> {
        if self.offset(p) == 0 {
            return Some(p);
        }
        let (lower, upper) = self.cores(p);
        match self.score[p as usize] {
            0 => None,
            s if s > 0 => Some(upper),
            _ => Some(lower),
        }
    }

    /// Steps to the detent at the current position, if it is a new one.
    fn arrive(&mut self) -> i8 {
        let Some(e) = self.detent_of(self.pos) else {
            return 0;
        };
        let steps = match self.committed {
            Some(c) => (self.diff(e, c) / self.cfg.per_detent as i16) as i8,
            None => 0,
        };
        self.committed = Some(e);
        if self.cfg.invert {
            -steps
        } else {
            steps
        }
    }

    fn rest(&mut self) {
        let r = self.pos;
        if self.rests[0] == Some(r) {
            return;
        }
        if let [Some(o), Some(q)] = self.rests {
            if self.cfg.detents != 0 && self.offset(o) != 0 {
                let (lower, upper) = self.cores(o);
                let near = |x: u8| x == lower || x == upper;
                if near(q) != near(r) {
                    // `o` is a separate detent from that core: it belongs
                    // with the core on its other side.
                    let core = if near(q) { q } else { r };
                    let toward: i8 = if core == lower { 1 } else { -1 };
                    let s = &mut self.score[o as usize];
                    *s = (*s + toward).clamp(-MAX_SCORE, MAX_SCORE);
                }
            }
        }
        self.rests = [Some(r), self.rests[0]];
    }

    /// Feed one sample of pins A and B. Returns the wheel steps to send.
    pub fn update(&mut self, a: bool, b: bool) -> i8 {
        let s = state(a, b);
        if s != self.raw {
            self.raw = s;
            self.raw_count = 1;
        } else {
            self.raw_count = self.raw_count.saturating_add(1);
        }

        if self.raw == self.state || self.raw_count < self.debounce {
            if self.idle < self.rest_samples {
                self.idle += 1;
                if self.idle == self.rest_samples {
                    self.rest();
                }
            }
            return 0;
        }

        // Accept the debounced state.
        self.idle = 0;
        let dir = TABLE[self.state as usize][self.raw as usize];
        self.state = self.raw;
        if dir == 0 {
            // Both contacts changed: assume two transitions in the direction
            // of travel, but the position is no longer trustworthy.
            self.invalid = self.invalid.wrapping_add(1);
            self.pos = self.add(self.pos, if self.dir < 0 { -2 } else { 2 });
            self.score = [0; MAX_POSITIONS];
            self.rests = [None; 2];
            self.committed = None;
        } else {
            self.dir = dir;
            self.pos = self.add(self.pos, dir);
        }
        self.arrive()
    }

    /// True if the current position is a learnt shifted-detent position.
    pub fn at_learnt_position(&self) -> bool {
        self.offset(self.pos) != 0 && self.detent_of(self.pos).is_some()
    }

    /// Number of shifted-detent positions learnt so far.
    pub fn learnt(&self) -> usize {
        self.score.iter().filter(|&&s| s != 0).count()
    }

    /// Number of invalid (double-bit) transitions seen; diagnostic only.
    pub fn invalid_transitions(&self) -> u32 {
        self.invalid
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// "+" Gray sequence: 00 → 01 → 11 → 10.
    const FWD: [u8; 4] = [0b00, 0b01, 0b11, 0b10];
    const DEB: u8 = 3;
    const REST: u16 = 20;

    fn ab(s: u8) -> (bool, bool) {
        (s & 2 != 0, s & 1 != 0)
    }

    const CFG: WheelConfig = WheelConfig {
        per_detent: 2,
        detents: 24,
        rest_state: 0b00,
        invert: false,
    };

    fn dec_cfg(start: u8, cfg: WheelConfig) -> DetentDecoder {
        let (a, b) = ab(start);
        DetentDecoder::new(a, b, cfg, DEB, REST)
    }

    fn dec(start: u8) -> DetentDecoder {
        dec_cfg(start, CFG)
    }

    /// Feeds states, each held for `hold` samples; returns the step total.
    fn feed(d: &mut DetentDecoder, states: &[u8], hold: usize) -> i32 {
        let mut total = 0;
        for &s in states {
            let (a, b) = ab(s);
            for _ in 0..hold {
                total += d.update(a, b) as i32;
            }
        }
        total
    }

    /// State at position `p` (mod 4).
    fn st(p: i32) -> u8 {
        FWD[p.rem_euclid(4) as usize]
    }

    /// Moves from position `from` to `to` (one sample-group per state),
    /// optionally resting at the end. Returns the step total.
    fn go(d: &mut DetentDecoder, from: i32, to: i32, rest: bool) -> i32 {
        let dir = (to - from).signum();
        let mut total = 0;
        let mut p = from;
        while p != to {
            p += dir;
            total += feed(d, &[st(p)], 8);
        }
        if rest {
            total += feed(d, &[st(to)], REST as usize + 5);
        }
        total
    }

    #[test]
    fn one_step_per_detent_both_directions() {
        let mut d = dec(0b00);
        let fwd: Vec<u8> = (1..=12).map(st).collect();
        assert_eq!(feed(&mut d, &fwd, 4), 6);
        let back: Vec<u8> = (0..12).rev().map(st).collect();
        assert_eq!(feed(&mut d, &back, 4), -6);
    }

    #[test]
    fn bounce_shorter_than_debounce_is_ignored() {
        let mut d = dec(0b00);
        // 00 → 01 → 00 blips of 1-2 samples, then 11 glitch of 1 sample.
        assert_eq!(feed(&mut d, &[0b01, 0b00, 0b01, 0b00, 0b11, 0b00], 2), 0);
        assert_eq!(d.invalid_transitions(), 0);
    }

    #[test]
    fn bounce_into_a_neutral_position_does_not_step() {
        let mut d = dec(0b00);
        assert_eq!(go(&mut d, 0, 2, false), 1);
        // Bounce back to 01 (neutral) and forward again.
        assert_eq!(feed(&mut d, &[0b01, 0b11, 0b01, 0b11], 4), 0);
    }

    /// Short detent at the 1|2 boundary (between position 1 and 2), with
    /// normal detents at 0 and 4. Down: rests at 1. Up: chatters 1/2.
    #[test]
    fn learns_a_shifted_detent() {
        let mut d = dec(0b00);
        // First pass: rest at 0, stop short at 1 (missed), rest; on to 4.
        assert_eq!(go(&mut d, 0, 0, true), 0);
        assert_eq!(go(&mut d, 0, 1, true), 0);
        assert_eq!(go(&mut d, 1, 4, true), 2);
        assert_eq!(d.learnt(), 1);
        // Back to 0 and forward again: now one step per bump.
        assert_eq!(go(&mut d, 4, 0, true), -2);
        assert_eq!(go(&mut d, 0, 1, true), 1);
        assert_eq!(go(&mut d, 1, 4, true), 1);
        // Upwards, chattering at the 1|2 boundary: still one step per bump.
        assert_eq!(go(&mut d, 4, 2, false), -1);
        assert_eq!(feed(&mut d, &[st(1), st(2), st(1), st(2), st(1)], 4), 0);
        assert_eq!(go(&mut d, 1, 0, true), -1);
    }

    #[test]
    fn nudge_and_return_teaches_nothing() {
        let mut d = dec(0b00);
        go(&mut d, 0, 0, true);
        go(&mut d, 0, 1, true);
        assert_eq!(go(&mut d, 1, 0, true), 0);
        assert_eq!(d.learnt(), 0);
    }

    #[test]
    fn learns_from_the_upwards_side() {
        // Normal detent at 0, short detent at the -3|-2 boundary below it.
        // Scrolling down (negative): arrive at -2, chatter, rest at -3; then
        // rest at the next normal detent (-4).
        let mut d = dec(0b00);
        go(&mut d, 0, 0, true);
        assert_eq!(go(&mut d, 0, -3, true), -1);
        assert_eq!(go(&mut d, -3, -4, true), -1);
        assert_eq!(d.learnt(), 1);
        assert!(!d.at_learnt_position());
        // Back up: -3 now belongs to the detent at -2.
        assert_eq!(go(&mut d, -4, -3, true), 1);
        assert!(d.at_learnt_position());
        assert_eq!(go(&mut d, -3, 0, true), 1);
    }

    #[test]
    fn invalid_transition_forgets_learning() {
        let mut d = dec(0b00);
        go(&mut d, 0, 0, true);
        go(&mut d, 0, 1, true);
        go(&mut d, 1, 4, true);
        assert_eq!(d.learnt(), 1);
        feed(&mut d, &[0b11], 4); // 00 → 11
        assert_eq!(d.invalid_transitions(), 1);
        assert_eq!(d.learnt(), 0);
    }

    #[test]
    fn wraps_around_the_ring() {
        let mut d = dec(0b00);
        let fwd: Vec<u8> = (1..=200).map(st).collect();
        assert_eq!(feed(&mut d, &fwd, 4), 100);
    }

    #[test]
    fn invert_flips_direction() {
        let cfg = WheelConfig {
            invert: true,
            ..CFG
        };
        let mut d = dec_cfg(0b00, cfg);
        assert_eq!(feed(&mut d, &[0b01, 0b11, 0b10, 0b00], 4), -2);
    }

    #[test]
    fn odd_rest_states() {
        // Rests at 01/10 (positions 1, 3, 5, ...).
        let cfg = WheelConfig {
            rest_state: 0b10,
            ..CFG
        };
        let mut d = dec_cfg(st(1), cfg);
        assert_eq!(go(&mut d, 1, 2, false), 0);
        assert_eq!(go(&mut d, 2, 3, false), 1);
        assert_eq!(go(&mut d, 3, 9, false), 3);
        assert_eq!(go(&mut d, 9, 1, false), -4);
    }

    fn four() -> WheelConfig {
        WheelConfig {
            per_detent: 4,
            detents: 12,
            rest_state: 0b00,
            invert: false,
        }
    }

    #[test]
    fn four_per_detent() {
        let mut d = dec_cfg(0b00, four());
        assert_eq!(go(&mut d, 0, 3, false), 0);
        assert_eq!(go(&mut d, 3, 4, false), 1);
        assert_eq!(go(&mut d, 4, 20, false), 4);
        assert_eq!(go(&mut d, 20, 1, false), -4); // cores 16, 12, 8, 4
                                                  // 11 as the rest state: cores at 2, 6, 10, ...
        let cfg = WheelConfig {
            rest_state: 0b11,
            ..four()
        };
        let mut d = dec_cfg(0b11, cfg);
        assert_eq!(go(&mut d, 2, 5, false), 0);
        assert_eq!(go(&mut d, 5, 6, false), 1);
    }

    #[test]
    fn four_per_detent_learns_a_detent_one_short() {
        // Cores at 0, 4, 8, 12; the detent at 8 rests at 7.
        let mut d = dec_cfg(0b00, four());
        go(&mut d, 0, 4, true);
        assert_eq!(go(&mut d, 4, 7, true), 0); // missed
        assert_eq!(go(&mut d, 7, 12, true), 2);
        assert_eq!(d.learnt(), 1);
        assert_eq!(go(&mut d, 12, 4, true), -2);
        assert_eq!(go(&mut d, 4, 7, true), 1);
        assert!(d.at_learnt_position());
        assert_eq!(go(&mut d, 7, 8, true), 0);
        assert_eq!(go(&mut d, 8, 12, true), 1);
    }

    #[test]
    fn learning_off_with_zero_detents() {
        let mut d = dec_cfg(0b00, WheelConfig { detents: 0, ..CFG });
        go(&mut d, 0, 0, true);
        assert_eq!(go(&mut d, 0, 1, true), 0);
        assert_eq!(go(&mut d, 1, 4, true), 2);
        assert_eq!(d.learnt(), 0);
        assert_eq!(go(&mut d, 4, 0, true), -2);
        assert_eq!(go(&mut d, 0, 1, true), 0);
        // Long runs still count correctly.
        assert_eq!(go(&mut d, 1, 601, false), 300);
    }

    #[test]
    fn config_validation_and_encoding() {
        let c = WheelConfig::default();
        assert!(c.is_valid());
        assert_eq!(WheelConfig::decode(&c.encode()), Some(c));
        assert_eq!(c.encode(), [2, 24, 0, 1]);
        for bad in [
            [3, 24, 0, 1],
            [2, 121, 0, 1],
            [4, 61, 0, 0],
            [2, 24, 4, 0],
            [2, 24, 0, 2],
        ] {
            assert_eq!(WheelConfig::decode(&bad), None, "{bad:?}");
        }
        assert!(WheelConfig::decode(&[4, 60, 3, 0]).is_some());
        assert!(WheelConfig::decode(&[2, 0, 0, 0]).is_some());
        // An invalid config given to the decoder falls back to the default.
        let d = dec_cfg(
            0b00,
            WheelConfig {
                per_detent: 3,
                ..CFG
            },
        );
        assert_eq!(d.config(), WheelConfig::default());
    }
}
