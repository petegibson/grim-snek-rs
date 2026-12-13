//! What the three LEDs show, from highest to lowest priority:
//!
//! 1. host suspended: off;
//! 2. profile switch: all LEDs blink the new profile's colour three times
//!    (unless turned off in [`Indicators`]);
//! 3. DPI change: the wheel shows the stage for [`Indicators::dpi_ms`], blue
//!    for the lowest stage fading to white for the highest (other LEDs
//!    unchanged; can be turned off);
//! 4. macro: all LEDs pulse red while recording, faint green while playing;
//! 5. host control (`crate::ctl`), until released or timed out;
//! 6. the profile's lighting ([`ProfileLighting`]): its colour, or one colour
//!    per LED, with an effect, at the profile's brightness.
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
use crate::macro_rec::State as MacroState;

pub const NUM_ZONES: usize = 3;
pub const LOGO_ZONE: usize = 1;
pub const WHEEL_ZONE: usize = 2;
const SENSOR_WARN_PERIOD_MS: u32 = 1000;
/// Default for [`Indicators::dpi_ms`].
pub const DPI_FLASH_MS: u16 = 1500;
/// Encoded size of [`Indicators`].
pub const INDICATORS_LEN: usize = 4;
/// Encoded size of [`ProfileLighting`].
pub const PROFILE_LIGHTING_LEN: usize = 13;
/// Shortest period for a profile's effect (no strobing).
pub const MIN_EFFECT_PERIOD_MS: u16 = 100;
/// Bit per [`Effect`] code, for the host capabilities report.
pub const EFFECTS_MASK: u8 = 0b1_1111;
const PROFILE_BLINK_MS: u32 = 120;
const PROFILE_BLINKS: u32 = 3;
const RECORD_PERIOD_MS: u32 = 800;
const RECORD_PEAK: u8 = 200;
const PLAY_PERIOD_MS: u32 = 2000;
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
    /// Cycles through the colour wheel once per period (zone colours are
    /// ignored).
    Spectrum = 3,
    /// Fades through the three zone colours in turn (bottom, logo, wheel
    /// colour) once per period.
    Fade = 4,
}

impl Effect {
    pub fn from_code(c: u8) -> Option<Self> {
        Some(match c {
            0 => Effect::Solid,
            1 => Effect::Blink,
            2 => Effect::Breathe,
            3 => Effect::Spectrum,
            4 => Effect::Fade,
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

/// Device-wide indicator settings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Indicators {
    /// Show the DPI stage on the wheel LED after a change.
    pub dpi: bool,
    /// How long the DPI stage shows (ms).
    pub dpi_ms: u16,
    /// Blink the new profile's colour after a profile switch.
    pub profile_blink: bool,
}

impl Default for Indicators {
    fn default() -> Self {
        Self {
            dpi: true,
            dpi_ms: DPI_FLASH_MS,
            profile_blink: true,
        }
    }
}

impl Indicators {
    /// `[dpi (0/1), dpi_ms (u16 LE), profile_blink (0/1)]`.
    pub fn encode(&self) -> [u8; INDICATORS_LEN] {
        let ms = self.dpi_ms.to_le_bytes();
        [self.dpi as u8, ms[0], ms[1], self.profile_blink as u8]
    }

    pub fn decode(b: &[u8]) -> Option<Self> {
        if b.len() != INDICATORS_LEN || b[0] > 1 || b[3] > 1 {
            return None;
        }
        Some(Self {
            dpi: b[0] == 1,
            dpi_ms: u16::from_le_bytes([b[1], b[2]]),
            profile_blink: b[3] == 1,
        })
    }
}

/// A profile's own lighting.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProfileLighting {
    /// Use `zones` instead of the profile colour on every LED.
    pub per_zone: bool,
    /// Bottom, logo, wheel.
    pub zones: [Rgb; NUM_ZONES],
    pub effect: Effect,
    /// Effect period (ms), ≥ [`MIN_EFFECT_PERIOD_MS`].
    pub period_ms: u16,
    /// How far each LED (bottom, logo, wheel) runs behind in the effect, in
    /// 256ths of a period: effects that move across the LEDs. Encoded with
    /// the profile extension (`settings::Profile::encode_ext`), not here.
    pub phase: [u8; NUM_ZONES],
}

impl ProfileLighting {
    /// The profile colour on every LED, no effect.
    pub const fn uniform(colour: Rgb) -> Self {
        Self {
            per_zone: false,
            zones: [colour; NUM_ZONES],
            effect: Effect::Solid,
            period_ms: 4000,
            phase: [0; NUM_ZONES],
        }
    }

    /// `[flags (bit 0 per_zone), 3 × RGB, effect, period_ms (u16 LE)]`
    /// (`phase` is not included).
    pub fn encode(&self) -> [u8; PROFILE_LIGHTING_LEN] {
        let mut b = [0u8; PROFILE_LIGHTING_LEN];
        b[0] = self.per_zone as u8;
        for (i, c) in self.zones.iter().enumerate() {
            b[1 + 3 * i..4 + 3 * i].copy_from_slice(&[c.r, c.g, c.b]);
        }
        b[10] = self.effect as u8;
        b[11..13].copy_from_slice(&self.period_ms.to_le_bytes());
        b
    }

    pub fn decode(b: &[u8]) -> Option<Self> {
        if b.len() != PROFILE_LIGHTING_LEN || b[0] > 1 {
            return None;
        }
        let mut zones = [Rgb::new(0, 0, 0); NUM_ZONES];
        for (i, z) in zones.iter_mut().enumerate() {
            *z = Rgb::new(b[1 + 3 * i], b[2 + 3 * i], b[3 + 3 * i]);
        }
        let period_ms = u16::from_le_bytes([b[11], b[12]]);
        if period_ms < MIN_EFFECT_PERIOD_MS {
            return None;
        }
        Some(Self {
            per_zone: b[0] == 1,
            zones,
            effect: Effect::from_code(b[10])?,
            period_ms,
            phase: [0; NUM_ZONES],
        })
    }
}

/// Everything the profile/macro side contributes to a frame.
#[derive(Clone, Copy, Debug)]
pub struct Frame {
    /// Profile colour (also blinked on a profile switch).
    pub colour: Rgb,
    pub brightness: u8,
    pub lighting: ProfileLighting,
    pub indicators: Indicators,
    pub macro_state: MacroState,
    pub suspended: bool,
    /// The sensor is not running for lack of its power-up script.
    pub sensor_missing: bool,
    /// Idle fade factor (`crate::idle::Idle::level`), 65535 = awake.
    pub idle_level: u16,
    /// The idle fade is under way (it stays above [`FLOOR_STEPS`] until it
    /// ends).
    pub idle_fading: bool,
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

/// Triangle wave 0..=65535 over `period` ms.
fn triangle(now: u32, period: u32) -> u16 {
    let period = period.max(2);
    let half = period / 2;
    let p = now % period;
    let v = if p < half { p } else { period - p };
    (u64::from(v.min(half)) * 65535 / u64::from(half)) as u16
}

/// A pulse over `period` ms, 0..=65535: the triangle wave squared (gamma
/// 2), so it lingers at the dim end instead of stepping through it.
fn pulse(now: u32, period: u32) -> u16 {
    let t = u32::from(triangle(now, period));
    (t * t / 65535) as u16
}

/// Current scaling, twelfths of IMAX, from lowest (IS31FL3206 table 5).
pub const SCALES_TWELFTHS: [u8; 4] = [7, 9, 11, 12];
/// An animation's peak gets at least this many PWM steps at the lowest
/// current, so it fades in fine steps: a dimmer animation is raised to
/// it (32 × 7/12 = 18.7 of 255).
pub const MIN_STEPS: u32 = 32;
/// Animations (breathe, pulses, the idle fade while it runs) dip no lower
/// than this many PWM steps at their current: below it each step is 25% or
/// more.
pub const FLOOR_STEPS: u32 = 4;

/// LED outputs ([`Lighting::render_levels`], for `crate::led_levels`):
/// red, green, blue per zone at 16 bits (65535 = full PWM at full
/// current), and each zone's current in twelfths of IMAX, chosen from its
/// animation's peak so it stays put while the animation runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Levels {
    pub rgb: [[u16; 3]; NUM_ZONES],
    pub twelfths: [u8; NUM_ZONES],
}

/// One LED before rounding: a colour, a gain (65535 = full), so
/// brightness, effects and the idle fade multiply without losing the
/// low end to 8-bit rounding at each step, and the gain the animation
/// peaks at (which picks the current).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Px {
    c: Rgb,
    g: u16,
    peak: u16,
}

const DARK: Px = Px {
    c: Rgb::new(0, 0, 0),
    g: 0,
    peak: 0,
};

/// `c` at brightness `b`.
const fn px(c: Rgb, b: u8) -> Px {
    let g = b as u16 * 257;
    Px { c, g, peak: g }
}

/// 16-bit level of PWM step count `steps` at `twelfths` of IMAX.
const fn steps_level(steps: u32, twelfths: u32) -> u32 {
    steps * twelfths * 257 / 12
}

impl Px {
    /// Further dimmed by `b` (65535 = unchanged); the peak stays.
    fn dim(self, b: u16) -> Px {
        Px {
            g: ((u32::from(self.g) * u32::from(b) + 32767) / 65535) as u16,
            ..self
        }
    }

    fn brightest(self) -> u32 {
        u32::from(self.c.r.max(self.c.g).max(self.c.b))
    }

    /// Current for this LED: the lowest that still fits the peak of its
    /// brightest channel in the 8-bit PWM (most PWM steps).
    fn twelfths(self) -> u8 {
        let peak = self.brightest() * u32::from(self.peak) / 255;
        SCALES_TWELFTHS
            .into_iter()
            .find(|&k| peak <= steps_level(255, u32::from(k)))
            .unwrap_or(12)
    }

    /// For an animation: the peak raised, if needed, so the brightest
    /// channel has [`MIN_STEPS`] PWM steps at the lowest current (gain
    /// and peak scaled together, so the colour stays).
    fn min_steps(self) -> Px {
        let m = self.brightest();
        if m == 0 || self.peak == 0 {
            return self;
        }
        let want = (steps_level(MIN_STEPS, u32::from(SCALES_TWELFTHS[0])) * 255).div_ceil(m);
        if u32::from(self.peak) >= want {
            return self;
        }
        let want = want.min(65535);
        Px {
            c: self.c,
            g: (u32::from(self.g) * want / u32::from(self.peak)) as u16,
            peak: want as u16,
        }
    }

    /// For an animation: no dimmer than [`FLOOR_STEPS`] PWM steps at its
    /// current on the brightest channel (never above the peak).
    fn floored(self) -> Px {
        let m = self.brightest();
        if m == 0 {
            return self;
        }
        let floor = (steps_level(FLOOR_STEPS, u32::from(self.twelfths())) * 255)
            .div_ceil(m)
            .min(u32::from(self.peak)) as u16;
        Px {
            g: self.g.max(floor),
            ..self
        }
    }

    fn level(self) -> [u16; 3] {
        [self.c.r, self.c.g, self.c.b].map(|v| ((u32::from(v) * u32::from(self.g) + 127) / 255) as u16)
    }
}

/// A 16-bit level rounded to 8 bits.
fn to_u8(l: u16) -> u8 {
    ((u32::from(l) * 255 + 32767) / 65535) as u8
}

/// Fully saturated colour at hue `h` (0..1536 = one turn).
fn hue(h: u32) -> Rgb {
    let x = (h % 256) as u8;
    match (h % 1536) / 256 {
        0 => Rgb::new(255, x, 0),
        1 => Rgb::new(255 - x, 255, 0),
        2 => Rgb::new(0, 255, x),
        3 => Rgb::new(0, 255 - x, 255),
        4 => Rgb::new(x, 0, 255),
        _ => Rgb::new(255, 0, 255 - x),
    }
}

/// `a` to `b`, `f` of the way (0..=255).
fn mix(a: Rgb, b: Rgb, f: u32) -> Rgb {
    let m = |x: u8, y: u8| ((u32::from(x) * (256 - f) + u32::from(y) * f) / 256) as u8;
    Rgb::new(m(a.r, b.r), m(a.g, b.g), m(a.b, b.b))
}

/// `zones` with `effect` at time `t` into it, at `brightness`; LED `i`
/// runs `phase[i]` 256ths of a period behind.
fn animate(
    effect: Effect,
    period_ms: u16,
    t: u32,
    zones: [Rgb; NUM_ZONES],
    phase: [u8; NUM_ZONES],
    brightness: u8,
) -> [Px; NUM_ZONES] {
    let period = u32::from(period_ms).max(2);
    let mut out = [DARK; NUM_ZONES];
    for (i, o) in out.iter_mut().enumerate() {
        // Behind by phase: add the rest of the period instead of
        // subtracting, so `t` never underflows.
        let behind = u32::from(phase[i]) * period / 256;
        let p = (t % period + period - behind) % period;
        *o = match effect {
            Effect::Solid => px(zones[i], brightness),
            Effect::Blink if p < period / 2 => px(zones[i], brightness),
            Effect::Blink => DARK,
            Effect::Breathe => {
                px(zones[i], brightness).min_steps().dim(pulse(p, period)).floored()
            }
            Effect::Spectrum => px(hue(p * 1536 / period), brightness),
            Effect::Fade => {
                let x = p * NUM_ZONES as u32 * 256 / period;
                let seg = (x / 256) as usize;
                px(mix(zones[seg], zones[(seg + 1) % NUM_ZONES], x % 256), brightness)
            }
        };
    }
    out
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

    /// The LED colours (final PWM values, rounded to 8 bits) for `now`.
    pub fn render(&mut self, now: u32, f: &Frame) -> [Rgb; NUM_ZONES] {
        self.render_levels(now, f)
            .rgb
            .map(|[r, g, b]| Rgb::new(to_u8(r), to_u8(g), to_u8(b)))
    }

    /// The LED outputs for `now` at 16 bits.
    pub fn render_levels(&mut self, now: u32, f: &Frame) -> Levels {
        const OFF: Px = DARK;
        // Expire timed states.
        if let Some((l, at)) = self.host {
            if l.timeout_s != 0 && now.wrapping_sub(at) >= u32::from(l.timeout_s) * 1000 {
                self.host = None;
            }
        }
        if self.dpi.is_some_and(|(_, at)| {
            !f.indicators.dpi || now.wrapping_sub(at) >= u32::from(f.indicators.dpi_ms)
        }) {
            self.dpi = None;
        }
        if self
            .profile
            .is_some_and(|at| now.wrapping_sub(at) >= 2 * PROFILE_BLINK_MS * PROFILE_BLINKS)
        {
            self.profile = None;
        }

        if f.suspended {
            return Levels {
                rgb: [[0; 3]; NUM_ZONES],
                twelfths: [12; NUM_ZONES],
            };
        }
        let flash_b = f.brightness.max(FLASH_MIN_BRIGHTNESS);
        if let Some(at) = self.profile {
            let on = (now.wrapping_sub(at) / PROFILE_BLINK_MS).is_multiple_of(2);
            let c = if on { px(f.colour, flash_b) } else { OFF };
            return Levels {
                rgb: [c.level(); NUM_ZONES],
                twelfths: [c.twelfths(); NUM_ZONES],
            };
        }

        let mut out = match f.macro_state {
            MacroState::Recording => {
                let full = px(Rgb::new(255, 0, 0), RECORD_PEAK).min_steps();
                [full.dim(pulse(now, RECORD_PERIOD_MS)).floored(); NUM_ZONES]
            }
            MacroState::Playing => {
                let full = px(Rgb::new(0, 255, 0), PLAY_PEAK).min_steps();
                [full.dim(pulse(now, PLAY_PERIOD_MS)).floored(); NUM_ZONES]
            }
            MacroState::Empty | MacroState::Paused => match self.host {
                Some((l, at)) => animate(
                    l.effect,
                    l.period_ms,
                    now.wrapping_sub(at),
                    l.zones,
                    [0; NUM_ZONES],
                    l.brightness,
                ),
                None => {
                    let p = &f.lighting;
                    let zones = if p.per_zone {
                        p.zones
                    } else {
                        [f.colour; NUM_ZONES]
                    };
                    animate(p.effect, p.period_ms, now, zones, p.phase, f.brightness)
                }
            },
        };
        if f.sensor_missing {
            let on = now % SENSOR_WARN_PERIOD_MS < SENSOR_WARN_PERIOD_MS / 2;
            out[LOGO_ZONE] = if on {
                px(Rgb::new(255, 0, 0), flash_b)
            } else {
                OFF
            };
        }
        if let Some((c, _)) = self.dpi {
            out[WHEEL_ZONE] = px(c, flash_b);
        }
        if f.idle_level != u16::MAX {
            out = out.map(|c| {
                let d = c.dim(f.idle_level);
                if f.idle_fading {
                    d.floored()
                } else {
                    d
                }
            });
        }
        Levels {
            rgb: out.map(Px::level),
            twelfths: out.map(Px::twelfths),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::is31fl3206::scale;
    use super::*;

    fn frame() -> Frame {
        Frame {
            colour: Rgb::new(0, 255, 0),
            brightness: 255,
            lighting: ProfileLighting::uniform(Rgb::new(0, 255, 0)),
            indicators: Indicators::default(),
            macro_state: MacroState::Empty,
            suspended: false,
            sensor_missing: false,
            idle_level: u16::MAX,
            idle_fading: false,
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
            l.render(100 + u32::from(DPI_FLASH_MS), &f)[WHEEL_ZONE],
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
        // Bottoms out at the floor, 4 PWM steps (at 11/12 of IMAX: 3.7).
        assert_eq!(l.render(0, &f)[0], Rgb::new(4, 0, 0));
        f.macro_state = MacroState::Playing;
        let g = l.render(PLAY_PERIOD_MS / 2, &f)[2];
        assert_eq!(g, Rgb::new(0, PLAY_PEAK, 0));
        // Faint: 24/255 runs at 7/12 of IMAX, floor 4 steps = 2.3.
        assert_eq!(l.render(0, &f)[2], Rgb::new(0, 2, 0));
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
    fn profile_lighting_per_zone_and_effects() {
        let mut l = Lighting::new();
        let mut f = frame();
        let zones = [Rgb::new(255, 0, 0), Rgb::new(0, 255, 0), Rgb::new(0, 0, 255)];
        f.lighting = ProfileLighting {
            per_zone: true,
            zones,
            effect: Effect::Solid,
            period_ms: 1000,
            phase: [0; 3],
        };
        assert_eq!(l.render(0, &f), zones);
        f.lighting.effect = Effect::Breathe;
        let floor = [Rgb::new(4, 0, 0), Rgb::new(0, 4, 0), Rgb::new(0, 0, 4)];
        assert_eq!(l.render(0, &f), floor);
        assert_eq!(l.render(500, &f), zones);
        f.lighting.effect = Effect::Spectrum;
        assert_eq!(l.render(0, &f), [Rgb::new(255, 0, 0); 3]);
        assert_eq!(l.render(1000 / 3, &f)[0], Rgb::new(0, 255, 0));
        f.lighting.effect = Effect::Blink;
        assert_eq!(l.render(600, &f), [Rgb::new(0, 0, 0); 3]);
    }

    #[test]
    fn animations_keep_their_current_and_enough_pwm_steps() {
        let mut l = Lighting::new();
        let mut f = frame();
        let cyan = Rgb::new(0, 255, 255);
        f.colour = cyan;
        f.lighting = ProfileLighting::uniform(cyan);
        f.brightness = 64;
        f.lighting.effect = Effect::Breathe;
        f.lighting.period_ms = 2000;
        let floor = steps_level(FLOOR_STEPS, 7) as u16;
        for t in (0..2000).step_by(2) {
            let lv = l.render_levels(t, &f);
            // 64/255 fits in 7/12 of IMAX: the lowest current, all the way.
            assert_eq!(lv.twelfths, [7; 3], "{t}");
            assert!(lv.rgb[0][1] >= floor && lv.rgb[0][1] == lv.rgb[0][2], "{t}: {lv:?}");
        }
        assert_eq!(l.render_levels(1000, &f).rgb[0][1], 64 * 257);
        // A breathe dimmer than MIN_STEPS allows peaks at MIN_STEPS steps at 7/12.
        f.brightness = 2;
        assert_eq!(u32::from(l.render_levels(1000, &f).rgb[0][1]), steps_level(MIN_STEPS, 7));
        // Steady brightness 2 is shown as it is.
        f.lighting.effect = Effect::Solid;
        assert_eq!(l.render(0, &f)[0], Rgb::new(0, 2, 2));
        // Bright: full current.
        f.brightness = 255;
        assert_eq!(l.render_levels(0, &f).twelfths, [12; 3]);
        // The idle fade stops at the floor while fading, not after; the
        // current stays that of the awake brightness.
        f.brightness = 64;
        f.idle_level = 0;
        f.idle_fading = true;
        let lv = l.render_levels(0, &f);
        assert_eq!((lv.rgb[0][1], lv.twelfths[0]), (floor, 7));
        f.idle_fading = false;
        assert_eq!(l.render_levels(0, &f).rgb[0], [0; 3]);
    }

    #[test]
    fn effects_with_phase_offsets() {
        let mut l = Lighting::new();
        let mut f = frame();
        let (r, g, b) = (Rgb::new(255, 0, 0), Rgb::new(0, 255, 0), Rgb::new(0, 0, 255));
        let white = Rgb::new(255, 255, 255);
        f.lighting = ProfileLighting {
            per_zone: true,
            zones: [white; 3],
            effect: Effect::Blink,
            period_ms: 1000,
            phase: [0, 0, 128],
        };
        // Wheel half a period behind: the two top LEDs alternate.
        let off = Rgb::new(0, 0, 0);
        assert_eq!(l.render(100, &f), [white, white, off]);
        assert_eq!(l.render(600, &f), [off, off, white]);
        // Breathe: the wheel is at its dimmest when the others peak.
        f.lighting.effect = Effect::Breathe;
        let dim = Rgb::new(4, 4, 4);
        assert_eq!(l.render(500, &f), [white, white, dim]);
        assert_eq!(l.render(0, &f), [dim, dim, white]);
        // Spectrum spread over the LEDs (a third of a turn apart).
        f.lighting.effect = Effect::Spectrum;
        f.lighting.phase = [0, 85, 171];
        let o = l.render(0, &f);
        assert_eq!(o[0], r);
        assert!(o[1].b > 250 && o[1].r < 5 && o[2].g > 250, "{o:?}");
        // Fade: through bottom, logo, wheel colours, each LED in turn.
        f.lighting.effect = Effect::Fade;
        f.lighting.zones = [r, g, b];
        f.lighting.phase = [0; 3];
        f.lighting.period_ms = 1500;
        assert_eq!(l.render(0, &f), [r; 3]);
        assert_eq!(l.render(500, &f), [g; 3]);
        assert_eq!(l.render(1000, &f), [b; 3]);
        let half = l.render(250, &f)[0];
        assert!(half.r > 100 && half.g > 100 && half.b == 0, "{half:?}");
        f.lighting.phase = [0, 85, 171];
        assert_eq!(l.render(0, &f)[0], r);
        assert!(l.render(0, &f)[2].g > 250, "wheel two thirds behind shows the logo colour");
    }

    #[test]
    fn lighting_and_indicators_encoding() {
        let p = ProfileLighting {
            per_zone: true,
            zones: [Rgb::new(1, 2, 3), Rgb::new(4, 5, 6), Rgb::new(7, 8, 9)],
            effect: Effect::Spectrum,
            period_ms: 3000,
            phase: [0; 3],
        };
        assert_eq!(ProfileLighting::decode(&p.encode()), Some(p));
        let mut b = p.encode();
        b[11..13].copy_from_slice(&50u16.to_le_bytes());
        assert_eq!(ProfileLighting::decode(&b), None);
        b = p.encode();
        b[10] = 5;
        assert_eq!(ProfileLighting::decode(&b), None);
        let i = Indicators::default();
        assert_eq!(i.encode(), [1, 0xDC, 0x05, 1]);
        assert_eq!(Indicators::decode(&i.encode()), Some(i));
        assert_eq!(Indicators::decode(&[2, 0, 0, 1]), None);
    }

    #[test]
    fn dpi_indicator_can_be_turned_off_and_shortened() {
        let mut l = Lighting::new();
        let mut f = frame();
        f.indicators.dpi_ms = 300;
        l.flash_dpi(0, 3, 4);
        assert_eq!(l.render(299, &f)[WHEEL_ZONE], Rgb::new(255, 255, 255));
        assert_eq!(l.render(300, &f)[WHEEL_ZONE], Rgb::new(0, 255, 0));
        l.flash_dpi(400, 3, 4);
        f.indicators.dpi = false;
        assert_eq!(l.render(410, &f)[WHEEL_ZONE], Rgb::new(0, 255, 0));
    }

    #[test]
    fn idle_level_scales_the_output() {
        let mut l = Lighting::new();
        let mut f = frame();
        f.idle_level = 0;
        assert_eq!(l.render(0, &f), [Rgb::new(0, 0, 0); 3]);
        f.idle_level = 128 * 257;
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
