//! What the three LEDs show, from highest to lowest priority:
//!
//! 1. host suspended: off;
//! 2. profile switch: all LEDs blink the new profile's colour three times;
//! 3. DPI change: the wheel shows the stage for [`DPI_FLASH_MS`], blue for the
//!    lowest stage fading to white for the highest (other LEDs unchanged);
//! 4. macro: all LEDs pulse red while recording, faint green while playing;
//! 5. host control (`crate::ctl`), until released or timed out;
//! 6. the profile's colour at its brightness.
//!
//! Everything above 1 is then scaled by the idle level (`crate::idle`):
//! after the idle timeout the LEDs fade down to the idle brightness.
//!
//! While the sensor has no power-up script (`crate::sensor_page`), the logo
//! blinks red once a second instead of 3–6, so the missing `just sensor-init`
//! step is obvious.
//!
//! Output order matches `is31fl3206::DEFAULT_ZONES`: bottom, logo, wheel.

use crate::dpi::Rgb;
use crate::is31fl3206::scale;
use crate::macro_rec::State as MacroState;

pub const NUM_ZONES: usize = 3;
pub const LOGO_ZONE: usize = 1;
pub const WHEEL_ZONE: usize = 2;
const SENSOR_WARN_PERIOD_MS: u32 = 1000;
pub const DPI_FLASH_MS: u32 = 1500;
const PROFILE_BLINK_MS: u32 = 120;
const PROFILE_BLINKS: u32 = 3;
const RECORD_PERIOD_MS: u32 = 800;
const RECORD_PEAK: u8 = 200;
const PLAY_PERIOD_MS: u32 = 2000;
const PLAY_LOW: u8 = 2;
const PLAY_PEAK: u8 = 24;
/// Minimum brightness for the DPI and profile flashes so they stay visible
/// on a dim profile.
const FLASH_MIN_BRIGHTNESS: u8 = 96;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effect {
    Solid = 0,
    /// On for the first half of each period.
    Blink = 1,
    /// Fades up and down once per period.
    Breathe = 2,
}

impl Effect {
    pub fn from_code(c: u8) -> Option<Self> {
        Some(match c {
            0 => Effect::Solid,
            1 => Effect::Blink,
            2 => Effect::Breathe,
            _ => return None,
        })
    }
}

/// Colours requested by the host.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HostLed {
    pub zones: [Rgb; NUM_ZONES],
    pub brightness: u8,
    pub effect: Effect,
    pub period_ms: u16,
    /// Hand control back to the firmware after this many seconds without a
    /// new request; 0 = never.
    pub timeout_s: u8,
}

/// Everything the profile/macro side contributes to a frame.
#[derive(Clone, Copy, Debug)]
pub struct Frame {
    pub colour: Rgb,
    pub brightness: u8,
    pub macro_state: MacroState,
    pub suspended: bool,
    /// The sensor is not running for lack of its power-up script.
    pub sensor_missing: bool,
    /// Idle fade factor (`crate::idle::Idle::level`), 255 = awake.
    pub idle_level: u8,
}

#[derive(Default)]
pub struct Lighting {
    host: Option<(HostLed, u32)>,
    dpi: Option<(Rgb, u32)>,
    profile: Option<u32>,
}

/// Wheel colour for DPI stage `stage` of `count`: blue → white.
pub fn dpi_colour(stage: u8, count: u8) -> Rgb {
    let t = if count > 1 {
        (u32::from(stage.min(count - 1)) * 255 / u32::from(count - 1)) as u8
    } else {
        0
    };
    Rgb::new(t, t, 255)
}

/// Triangle wave 0..=255 over `period` ms.
fn triangle(now: u32, period: u32) -> u8 {
    let period = period.max(2);
    let half = period / 2;
    let p = now % period;
    let v = if p < half { p } else { period - p };
    (v.min(half) * 255 / half) as u8
}

fn scaled(c: Rgb, b: u8) -> Rgb {
    Rgb::new(scale(c.r, b), scale(c.g, b), scale(c.b, b))
}

impl Lighting {
    pub fn new() -> Self {
        Self::default()
    }

    /// Host takes control (`Some`) or releases it (`None`).
    pub fn set_host(&mut self, now: u32, led: Option<HostLed>) {
        self.host = led.map(|l| (l, now));
    }

    pub fn host(&self) -> Option<HostLed> {
        self.host.map(|(l, _)| l)
    }

    pub fn flash_dpi(&mut self, now: u32, stage: u8, count: u8) {
        self.dpi = Some((dpi_colour(stage, count), now));
    }

    pub fn flash_profile(&mut self, now: u32) {
        self.profile = Some(now);
        self.dpi = None;
    }

    /// Computes the LED colours (final PWM values) for `now`.
    pub fn render(&mut self, now: u32, f: &Frame) -> [Rgb; NUM_ZONES] {
        const OFF: Rgb = Rgb::new(0, 0, 0);
        // Expire timed states.
        if let Some((l, at)) = self.host {
            if l.timeout_s != 0 && now.wrapping_sub(at) >= u32::from(l.timeout_s) * 1000 {
                self.host = None;
            }
        }
        if self
            .dpi
            .is_some_and(|(_, at)| now.wrapping_sub(at) >= DPI_FLASH_MS)
        {
            self.dpi = None;
        }
        if self
            .profile
            .is_some_and(|at| now.wrapping_sub(at) >= 2 * PROFILE_BLINK_MS * PROFILE_BLINKS)
        {
            self.profile = None;
        }

        if f.suspended {
            return [OFF; NUM_ZONES];
        }
        let flash_b = f.brightness.max(FLASH_MIN_BRIGHTNESS);
        if let Some(at) = self.profile {
            let on = (now.wrapping_sub(at) / PROFILE_BLINK_MS).is_multiple_of(2);
            let c = if on { scaled(f.colour, flash_b) } else { OFF };
            return [c; NUM_ZONES];
        }

        let mut out = match f.macro_state {
            MacroState::Recording => {
                [Rgb::new(scale(triangle(now, RECORD_PERIOD_MS), RECORD_PEAK), 0, 0); NUM_ZONES]
            }
            MacroState::Playing => {
                let span = PLAY_PEAK - PLAY_LOW;
                let g = PLAY_LOW + scale(triangle(now, PLAY_PERIOD_MS), span);
                [Rgb::new(0, g, 0); NUM_ZONES]
            }
            MacroState::Empty | MacroState::Paused => match self.host {
                Some((l, at)) => {
                    let period = u32::from(l.period_ms).max(2);
                    let level = match l.effect {
                        Effect::Solid => 255,
                        Effect::Blink if now.wrapping_sub(at) % period < period / 2 => 255,
                        Effect::Blink => 0,
                        Effect::Breathe => triangle(now.wrapping_sub(at), period),
                    };
                    let b = scale(l.brightness, level);
                    l.zones.map(|c| scaled(c, b))
                }
                None => [scaled(f.colour, f.brightness); NUM_ZONES],
            },
        };
        if f.sensor_missing {
            let on = now % SENSOR_WARN_PERIOD_MS < SENSOR_WARN_PERIOD_MS / 2;
            out[LOGO_ZONE] = if on {
                scaled(Rgb::new(255, 0, 0), flash_b)
            } else {
                OFF
            };
        }
        if let Some((c, _)) = self.dpi {
            out[WHEEL_ZONE] = scaled(c, flash_b);
        }
        if f.idle_level != 255 {
            out = out.map(|c| scaled(c, f.idle_level));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame() -> Frame {
        Frame {
            colour: Rgb::new(0, 255, 0),
            brightness: 255,
            macro_state: MacroState::Empty,
            suspended: false,
            sensor_missing: false,
            idle_level: 255,
        }
    }

    #[test]
    fn dpi_gradient_blue_to_white() {
        assert_eq!(dpi_colour(0, 4), Rgb::new(0, 0, 255));
        assert_eq!(dpi_colour(3, 4), Rgb::new(255, 255, 255));
        assert_eq!(dpi_colour(1, 3), Rgb::new(127, 127, 255));
        assert_eq!(dpi_colour(0, 1), Rgb::new(0, 0, 255));
    }

    #[test]
    fn base_colour_then_dpi_flash_on_wheel_only() {
        let mut l = Lighting::new();
        let f = frame();
        assert_eq!(l.render(0, &f), [Rgb::new(0, 255, 0); 3]);
        l.flash_dpi(100, 3, 4);
        let out = l.render(200, &f);
        assert_eq!(out[0], Rgb::new(0, 255, 0));
        assert_eq!(out[WHEEL_ZONE], Rgb::new(255, 255, 255));
        assert_eq!(
            l.render(100 + DPI_FLASH_MS, &f)[WHEEL_ZONE],
            Rgb::new(0, 255, 0)
        );
    }

    #[test]
    fn profile_flash_blinks_then_ends() {
        let mut l = Lighting::new();
        let f = frame();
        l.flash_profile(0);
        assert_eq!(l.render(10, &f)[1], Rgb::new(0, 255, 0));
        assert_eq!(l.render(130, &f)[1], Rgb::new(0, 0, 0));
        assert_eq!(l.render(250, &f)[1], Rgb::new(0, 255, 0));
        assert_eq!(l.render(10_000, &f)[1], Rgb::new(0, 255, 0));
    }

    #[test]
    fn macro_states_pulse() {
        let mut l = Lighting::new();
        let mut f = frame();
        f.macro_state = MacroState::Recording;
        let peak = l.render(RECORD_PERIOD_MS / 2, &f)[0];
        assert_eq!(peak, Rgb::new(RECORD_PEAK, 0, 0));
        assert_eq!(l.render(0, &f)[0], Rgb::new(0, 0, 0));
        f.macro_state = MacroState::Playing;
        let g = l.render(PLAY_PERIOD_MS / 2, &f)[2];
        assert_eq!(g, Rgb::new(0, PLAY_PEAK, 0));
        assert_eq!(l.render(0, &f)[2], Rgb::new(0, PLAY_LOW, 0));
    }

    #[test]
    fn host_control_effects_and_timeout() {
        let mut l = Lighting::new();
        let f = frame();
        let red = Rgb::new(255, 0, 0);
        l.set_host(
            1000,
            Some(HostLed {
                zones: [red; 3],
                brightness: 128,
                effect: Effect::Blink,
                period_ms: 200,
                timeout_s: 2,
            }),
        );
        assert_eq!(l.render(1050, &f)[0], Rgb::new(128, 0, 0));
        assert_eq!(l.render(1150, &f)[0], Rgb::new(0, 0, 0));
        // Timed out: back to the profile colour.
        assert_eq!(l.render(3000, &f)[0], Rgb::new(0, 255, 0));
        assert_eq!(l.host(), None);
    }

    #[test]
    fn idle_level_scales_the_output() {
        let mut l = Lighting::new();
        let mut f = frame();
        f.idle_level = 0;
        assert_eq!(l.render(0, &f), [Rgb::new(0, 0, 0); 3]);
        f.idle_level = 128;
        assert_eq!(l.render(0, &f), [Rgb::new(0, scale(255, 128), 0); 3]);
    }

    #[test]
    fn suspend_turns_everything_off() {
        let mut l = Lighting::new();
        let mut f = frame();
        f.suspended = true;
        f.macro_state = MacroState::Recording;
        assert_eq!(l.render(400, &f), [Rgb::new(0, 0, 0); 3]);
    }

    #[test]
    fn missing_sensor_blinks_the_logo_red() {
        let mut l = Lighting::new();
        let mut f = frame();
        f.sensor_missing = true;
        let on = l.render(100, &f);
        assert_eq!(on[LOGO_ZONE].r, scale(255, FLASH_MIN_BRIGHTNESS.max(f.brightness)));
        assert_eq!((on[LOGO_ZONE].g, on[LOGO_ZONE].b), (0, 0));
        assert_eq!(on[0], l.render(100, &frame())[0]);
        assert_eq!(l.render(600, &f)[LOGO_ZONE], Rgb::new(0, 0, 0));
    }
}
