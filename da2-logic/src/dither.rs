//! Smooth low LED brightness on the IS31FL3206's 8-bit PWM (`leds.md`).
//!
//! At the low end one PWM step is a big jump (1 → 2 doubles the light). Two
//! things fill the gaps:
//!
//! 1. **Current scaling.** Each output's LED control register sets its
//!    current to 12, 11, 9 or 7 twelfths of IMAX, so PWM × scale gives
//!    levels between the PWM steps (2 × 7/12 = 1.17, 2 × 9/12 = 1.5, …).
//!    The PWM and LED control registers latch together on the update write.
//! 2. **Temporal dithering** between the two nearest such levels, a new
//!    frame every [`DITHER_MS`]. The duty is kept to eighths (quarters
//!    between off and the lowest level, where the swing is largest) so the
//!    pattern repeats at 62 Hz or faster, between levels at most ~30%
//!    apart; and nothing changes while the level is exactly reachable.

use crate::lighting::{Levels, NUM_ZONES};

/// LED control register values (current scaling) and their current in
/// twelfths of IMAX (IS31FL3206 datasheet, table 5).
pub const SCALES: [(u8, u32); 4] = [(0x10, 12), (0x11, 11), (0x12, 9), (0x13, 7)];
/// LED control value for full current (IMAX).
pub const FULL: u8 = 0x10;
/// Interval between dither frames (ms).
pub const DITHER_MS: u32 = 2;

/// One output's registers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Out {
    pub pwm: u8,
    /// LED control register: one of [`SCALES`].
    pub ctrl: u8,
}

impl Default for Out {
    fn default() -> Self {
        Out { pwm: 0, ctrl: FULL }
    }
}

/// Registers for red, green, blue of every zone.
pub type Outputs = [[Out; 3]; NUM_ZONES];

/// Light of PWM `p` at `k` twelfths of IMAX, in units where a 16-bit level
/// `l` is `l × 12` (so full PWM at IMAX, 255 × 12 × 257, is 65535 × 12).
const fn value(p: u32, k: u32) -> u32 {
    p * k * 257
}

/// The brightest output at or below `t` and the dimmest at or above, with
/// their values (`t` = level × 12). Ties go to the higher current.
fn bracket(t: u32) -> ((u32, Out), (u32, Out)) {
    let mut lo = (0, Out::default());
    let mut hi = (value(255, 12), Out { pwm: 255, ctrl: FULL });
    for (ctrl, k) in SCALES {
        let step = value(1, k);
        let p = (t / step).min(255);
        if value(p, k) > lo.0 {
            lo = (value(p, k), Out { pwm: p as u8, ctrl });
        }
        let p = t.div_ceil(step);
        if p <= 255 && value(p, k) < hi.0 {
            hi = (value(p, k), Out { pwm: p as u8, ctrl });
        }
    }
    (lo, hi)
}

#[derive(Default)]
pub struct Dither {
    acc: [[u32; 3]; NUM_ZONES],
}

impl Dither {
    pub fn new() -> Self {
        Self::default()
    }

    /// The registers for the next frame showing `levels`.
    pub fn frame(&mut self, levels: &Levels) -> Outputs {
        let mut out = [[Out::default(); 3]; NUM_ZONES];
        for z in 0..NUM_ZONES {
            for c in 0..3 {
                let t = u32::from(levels[z][c]) * 12;
                let ((lo, lo_out), (hi, hi_out)) = bracket(t);
                let acc = &mut self.acc[z][c];
                let steps = if lo == 0 { 4 } else { 8 };
                let n = if hi > lo {
                    ((t - lo) * steps + (hi - lo) / 2) / (hi - lo)
                } else {
                    0
                };
                out[z][c] = if n == 0 || n == steps {
                    *acc = 0;
                    if n == 0 { lo_out } else { hi_out }
                } else {
                    *acc = *acc % steps + n;
                    if *acc >= steps {
                        *acc -= steps;
                        hi_out
                    } else {
                        lo_out
                    }
                };
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn light(o: Out) -> u32 {
        let k = SCALES.iter().find(|s| s.0 == o.ctrl).unwrap().1;
        value(u32::from(o.pwm), k)
    }

    /// Mean light over `frames` frames of one channel at `level`.
    fn mean(level: u16, frames: u32) -> (f64, Vec<Out>) {
        let mut d = Dither::new();
        let mut seen = Vec::new();
        let mut sum = 0u64;
        for _ in 0..frames {
            let o = d.frame(&[[level, 0, 0]; NUM_ZONES])[0][0];
            sum += u64::from(light(o));
            if !seen.contains(&o) {
                seen.push(o);
            }
        }
        (sum as f64 / f64::from(frames) / 12.0, seen)
    }

    #[test]
    fn brackets() {
        // Exactly reachable: PWM 2 at IMAX.
        let t = value(2, 12);
        assert_eq!(bracket(t), ((t, Out { pwm: 2, ctrl: 0x10 }), (t, Out { pwm: 2, ctrl: 0x10 })));
        // Between PWM 1 and 2: 2 × 7/12 = 1.17 and 2 × 9/12 = 1.5 around 1.3.
        let ((lo, l), (hi, h)) = bracket(value(13, 12) / 10);
        assert_eq!((l, h), (Out { pwm: 2, ctrl: 0x13 }, Out { pwm: 2, ctrl: 0x12 }));
        assert!(lo < hi);
        // Below the lowest level: off and 1 × 7/12.
        let ((_, l), (_, h)) = bracket(value(1, 5));
        assert_eq!((l, h), (Out::default(), Out { pwm: 1, ctrl: 0x13 }));
        // Full scale.
        let full = value(255, 12);
        assert_eq!(bracket(full).0 .1, Out { pwm: 255, ctrl: FULL });
        assert_eq!(bracket(full).1 .1, Out { pwm: 255, ctrl: FULL });
        assert_eq!(bracket(0).0 .1, Out::default());
    }

    #[test]
    fn exact_levels_do_not_dither() {
        for level in [0u16, 257, 2 * 257, 255 * 257, 65535] {
            let (_, seen) = mean(level, 16);
            assert_eq!(seen.len(), 1, "level {level}: {seen:?}");
        }
    }

    #[test]
    fn mean_light_follows_the_level_closely_at_the_low_end() {
        // Levels from 0.2 to 6 PWM steps, in 1/20 steps.
        for tenth in 4..120u32 {
            let level = (tenth * 257 / 20) as u16;
            let want = f64::from(level);
            let (got, seen) = mean(level, 64);
            assert!(seen.len() <= 2, "level {level}: {seen:?}");
            // Within half a duty step of the gap it dithers across.
            let err = (got - want).abs() / 257.0;
            assert!(err < 0.08, "level {level} ({:.2} steps): mean {:.3} steps", want / 257.0, got / 257.0);
        }
    }

    #[test]
    fn pattern_repeats_fast() {
        // Any dithered level: the brighter output at least every 8 frames.
        for level in (1..3000u16).step_by(7) {
            let mut d = Dither::new();
            let frames: Vec<Out> = (0..32).map(|_| d.frame(&[[level, 0, 0]; NUM_ZONES])[0][0]).collect();
            let hi = frames.iter().map(|&o| light(o)).max().unwrap();
            let lo = frames.iter().map(|&o| light(o)).min().unwrap();
            if hi == lo {
                continue;
            }
            let gaps: Vec<usize> = frames.iter().enumerate().filter(|(_, &o)| light(o) == hi).map(|(i, _)| i).collect();
            assert!(gaps.windows(2).all(|w| w[1] - w[0] <= 8), "level {level}: {gaps:?}");
        }
    }
}
