//! LED levels the IS31FL3206 shows steadily (`leds.md`).
//!
//! The 8-bit PWM makes big steps at the low end (1 → 2 doubles the light).
//! Each output's LED control register also sets its current to 12, 11, 9
//! or 7 twelfths of IMAX, so PWM × scale gives levels between the PWM steps
//! (2 × 7/12 = 1.17, 2 × 9/12 = 1.5, …); PWM and LED control latch
//! together on the update write. Each 16-bit level is shown as the nearest
//! such level: no temporal dithering, so nothing flickers. From 4.5 PWM
//! steps up neighbouring levels are under 10% apart; animations stay above
//! that (`crate::lighting::MIN_ANIMATED`).

use crate::lighting::{Levels, NUM_ZONES};

/// LED control register values (current scaling) and their current in
/// twelfths of IMAX (IS31FL3206 datasheet, table 5).
pub const SCALES: [(u8, u32); 4] = [(0x10, 12), (0x11, 11), (0x12, 9), (0x13, 7)];
/// LED control value for full current (IMAX).
pub const FULL: u8 = 0x10;
/// Interval between LED updates (ms): animations move in small steps.
pub const UPDATE_MS: u32 = 2;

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

/// The registers showing `levels` as closely as the hardware can.
pub fn outputs(levels: &Levels) -> Outputs {
    levels.map(|zone| {
        zone.map(|l| {
            let t = u32::from(l) * 12;
            let ((lo, lo_out), (hi, hi_out)) = bracket(t);
            if hi - t < t - lo {
                hi_out
            } else {
                lo_out
            }
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn light(o: Out) -> u32 {
        let k = SCALES.iter().find(|s| s.0 == o.ctrl).unwrap().1;
        value(u32::from(o.pwm), k)
    }

    fn shown(level: u16) -> Out {
        outputs(&[[level, 0, 0]; NUM_ZONES])[0][0]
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
        let full = value(255, 12);
        assert_eq!(bracket(full).0 .1, Out { pwm: 255, ctrl: FULL });
        assert_eq!(bracket(full).1 .1, Out { pwm: 255, ctrl: FULL });
        assert_eq!(bracket(0).0 .1, Out::default());
    }

    #[test]
    fn nearest_level() {
        assert_eq!(shown(0), Out::default());
        assert_eq!(shown(2 * 257), Out { pwm: 2, ctrl: FULL });
        assert_eq!(shown(65535), Out { pwm: 255, ctrl: FULL });
        // 1.4 steps: 1.5 (2 × 9/12) is nearer than 1.17.
        assert_eq!(shown(1.4f32.mul_add(257.0, 0.0) as u16), Out { pwm: 2, ctrl: 0x12 });
    }

    #[test]
    fn error_is_small_from_the_animation_floor_up() {
        for level in (crate::lighting::MIN_ANIMATED as u16..=65535).step_by(13) {
            let got = light(shown(level)) as f64 / 12.0;
            let err = (got - f64::from(level)).abs() / f64::from(level);
            assert!(err < 0.05, "level {level}: shown {got:.0}");
        }
    }
}
