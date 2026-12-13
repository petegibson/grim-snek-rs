//! LED driver registers for the lighting's 16-bit levels (`leds.md`).
//!
//! Each LED's current (12, 11, 9 or 7 twelfths of IMAX, the LED control
//! register) is chosen by `crate::lighting` from its animation's peak and
//! stays put while it animates; the 8-bit PWM does all the fading. PWM
//! and current are never mixed to make in-between levels: real LEDs do
//! not follow the nominal current ratios exactly, so such levels would
//! not be evenly spaced or even in order. Animations get at least
//! `lighting::MIN_STEPS` PWM steps so they fade finely.

use crate::lighting::{Levels, NUM_ZONES};

/// LED control register values (current scaling) and their current in
/// twelfths of IMAX (IS31FL3206 datasheet, table 5).
pub const SCALES: [(u8, u8); 4] = [(0x10, 12), (0x11, 11), (0x12, 9), (0x13, 7)];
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

/// The registers showing `levels`: PWM rounded at each zone's current.
pub fn outputs(levels: &Levels) -> Outputs {
    let mut out = [[Out::default(); 3]; NUM_ZONES];
    for (z, zone) in out.iter_mut().enumerate() {
        let k = levels.twelfths[z];
        let ctrl = SCALES.iter().find(|s| s.1 == k).map_or(FULL, |s| s.0);
        let k = u32::from(SCALES.iter().find(|s| s.0 == ctrl).map_or(12, |s| s.1));
        for (c, o) in zone.iter_mut().enumerate() {
            // level = pwm × k × 257 / 12
            let l = u32::from(levels.rgb[z][c]) * 12;
            let step = k * 257;
            let pwm = ((l + step / 2) / step).min(255) as u8;
            *o = Out { pwm, ctrl };
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one(level: u16, twelfths: u8) -> Out {
        outputs(&Levels {
            rgb: [[level, 0, 0]; NUM_ZONES],
            twelfths: [twelfths; NUM_ZONES],
        })[0][0]
    }

    #[test]
    fn pwm_at_the_zone_current() {
        assert_eq!(one(0, 12), Out { pwm: 0, ctrl: 0x10 });
        assert_eq!(one(65535, 12), Out { pwm: 255, ctrl: 0x10 });
        // 64 PWM-at-IMAX worth at 7/12: 64 × 12/7 = 109.7.
        assert_eq!(one(64 * 257, 7), Out { pwm: 110, ctrl: 0x13 });
        assert_eq!(one(64 * 257, 9), Out { pwm: 85, ctrl: 0x12 });
        assert_eq!(one(64 * 257, 11), Out { pwm: 70, ctrl: 0x11 });
        // Clamped at full PWM.
        assert_eq!(one(65535, 7), Out { pwm: 255, ctrl: 0x13 });
        // The other channels of the zone share its current.
        let o = outputs(&Levels {
            rgb: [[100, 2000, 0]; NUM_ZONES],
            twelfths: [9; NUM_ZONES],
        });
        assert!(o[0].iter().all(|o| o.ctrl == 0x12));
    }
}
