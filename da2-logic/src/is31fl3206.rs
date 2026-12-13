//! Lumissil IS31FL3206 12-channel LED driver (I2C), per `docs/leds.md` and the
//! public IS31FL3206 datasheet.
//!
//! Register writes use the chip's address auto-increment: one I2C write of
//! `[start_reg, data...]` fills consecutive registers.

use crate::dpi::Rgb;
use embedded_hal::delay::DelayNs;
use embedded_hal::digital::OutputPin;
use embedded_hal::i2c::I2c;

/// 7-bit address with AD tied to GND.
pub const ADDR: u8 = 0x6C;
pub const NUM_CHANNELS: usize = 12;

pub mod reg {
    pub const SHUTDOWN: u8 = 0x00;
    /// PWM OUT1..OUT12 = 0x04..=0x0F.
    pub const PWM_BASE: u8 = 0x04;
    pub const UPDATE: u8 = 0x13;
    /// LED control OUT1..OUT12 = 0x17..=0x22.
    pub const LED_CTRL_BASE: u8 = 0x17;
    pub const GLOBAL_CTRL: u8 = 0x26;
    pub const OUTPUT_FREQ: u8 = 0x27;
    pub const RESET: u8 = 0x2F;
}

/// LED control value for used channels: full IMAX scaling (`leds.md`).
/// VERIFY: open-questions #11 — IMAX depends on the ISET resistor; brightness
/// is additionally limited by [`DEFAULT_BRIGHTNESS`] until that is known.
pub const LED_CTRL_ON: u8 = 0x10;
/// Global PWM scale (0..=255) applied to every colour.
pub const DEFAULT_BRIGHTNESS: u8 = 64;

/// SDB low / high hold times (`leds.md` bring-up step 1).
pub const T_SDB_LOW_MS: u32 = 10;
pub const T_SDB_HIGH_MS: u32 = 10;

/// Which OUTn (1-based, 1..=12) drives each colour of one RGB LED (zone).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChannelMap {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

/// Underside LED D32 (profile indicator). Verified on hardware (`leds.md`).
pub const BOTTOM: ChannelMap = ChannelMap { r: 1, g: 2, b: 3 };
/// Logo on the palm rest. Verified on hardware.
pub const LOGO: ChannelMap = ChannelMap { r: 4, g: 5, b: 6 };
/// Scroll wheel. Verified on hardware. OUT10..OUT12 are unconnected.
pub const WHEEL: ChannelMap = ChannelMap { r: 7, g: 8, b: 9 };

/// All three LEDs; every zone shows the same colour.
pub const DEFAULT_ZONES: &[ChannelMap] = &[BOTTOM, LOGO, WHEEL];

#[derive(Debug, PartialEq, Eq)]
pub enum Error<E> {
    I2c(E),
    Pin,
    /// Channel map refers to an OUTn outside 1..=12.
    BadMap,
}

const FRAME_MAX: usize = 2 * (1 + NUM_CHANNELS) + 2;

/// Register writes for one LED frame ([`Is31fl3206::encode_outputs`]), each
/// its own I2C write to [`ADDR`].
pub struct Frame {
    buf: [u8; FRAME_MAX],
    ends: [usize; 3],
    n: usize,
}

impl Frame {
    fn push(&mut self, reg: u8, data: &[u8]) {
        let start = if self.n == 0 { 0 } else { self.ends[self.n - 1] };
        self.buf[start] = reg;
        self.buf[start + 1..start + 1 + data.len()].copy_from_slice(data);
        self.ends[self.n] = start + 1 + data.len();
        self.n += 1;
    }

    pub fn messages(&self) -> impl Iterator<Item = &[u8]> {
        (0..self.n).map(|i| {
            let start = if i == 0 { 0 } else { self.ends[i - 1] };
            &self.buf[start..self.ends[i]]
        })
    }
}

pub struct Is31fl3206<I2C, P, D> {
    i2c: I2C,
    sdb: P,
    delay: D,
    zones: &'static [ChannelMap],
    brightness: u8,
    /// LED control registers as last written (`None`: not since `new`).
    ctrl: Option<[u8; NUM_CHANNELS]>,
}

impl<I2C: I2c, P: OutputPin, D: DelayNs> Is31fl3206<I2C, P, D> {
    pub fn new(i2c: I2C, sdb: P, delay: D, zones: &'static [ChannelMap]) -> Self {
        Self {
            i2c,
            sdb,
            delay,
            zones,
            brightness: DEFAULT_BRIGHTNESS,
            ctrl: None,
        }
    }

    pub fn release(self) -> (I2C, P, D) {
        (self.i2c, self.sdb, self.delay)
    }

    pub fn set_brightness(&mut self, b: u8) {
        self.brightness = b;
    }

    fn write(&mut self, data: &[u8]) -> Result<(), Error<I2C::Error>> {
        self.i2c.write(ADDR, data).map_err(Error::I2c)
    }

    /// Per-channel values for every zone: `rgb` goes to each zone's red,
    /// green and blue outputs, unmapped outputs get 0.
    fn per_channel(&self, rgb: [u8; 3]) -> Result<[u8; NUM_CHANNELS], Error<I2C::Error>> {
        let mut out = [0u8; NUM_CHANNELS];
        for m in self.zones {
            for (n, v) in [m.r, m.g, m.b].into_iter().zip(rgb) {
                if !(1..=NUM_CHANNELS as u8).contains(&n) {
                    return Err(Error::BadMap);
                }
                out[(n - 1) as usize] = v;
            }
        }
        Ok(out)
    }

    /// Bring-up sequence from `leds.md`; leaves the LEDs dark.
    pub fn init(&mut self) -> Result<(), Error<I2C::Error>> {
        // LED control: enable only the mapped channels.
        let on = self.per_channel([LED_CTRL_ON; 3])?;
        self.sdb.set_low().map_err(|_| Error::Pin)?;
        self.delay.delay_ms(T_SDB_LOW_MS);
        self.sdb.set_high().map_err(|_| Error::Pin)?;
        self.delay.delay_ms(T_SDB_HIGH_MS);

        self.write(&[reg::RESET, 0x00])?;
        self.write(&[reg::SHUTDOWN, 0x01])?;

        self.ctrl = None;
        self.write_ctrl(on)?;

        self.set_colour(Rgb::new(0, 0, 0))
    }

    /// Writes the LED control registers if they differ from the last write.
    fn write_ctrl(&mut self, ctrl: [u8; NUM_CHANNELS]) -> Result<(), Error<I2C::Error>> {
        if self.ctrl == Some(ctrl) {
            return Ok(());
        }
        let mut b = [0u8; 1 + NUM_CHANNELS];
        b[0] = reg::LED_CTRL_BASE;
        b[1..].copy_from_slice(&ctrl);
        self.write(&b)?;
        self.ctrl = Some(ctrl);
        Ok(())
    }

    /// Back to full current on the mapped channels after [`Self::set_outputs`].
    fn full_current(&mut self) -> Result<(), Error<I2C::Error>> {
        if self.ctrl.is_some() {
            let on = self.per_channel([LED_CTRL_ON; 3])?;
            self.write_ctrl(on)?;
        }
        Ok(())
    }

    /// The register writes that set every output's PWM and current
    /// scaling (`crate::dither`), zone `i` from `out[i]`, and latch both
    /// together, for the caller to send (e.g. without blocking). The LED
    /// control registers are only included when they change; an output
    /// that is off keeps its scaling, so dithering to and from off does
    /// not touch them. If the frame is not sent, call
    /// [`Self::forget_ctrl`].
    pub fn encode_outputs(&mut self, out: &[[crate::led_levels::Out; 3]]) -> Result<Frame, Error<I2C::Error>> {
        self.per_channel([0; 3])?; // validates the map
        let mut ctrl = self.ctrl.unwrap_or([0; NUM_CHANNELS]);
        let mut pwm = [0u8; NUM_CHANNELS];
        for (i, m) in self.zones.iter().enumerate() {
            let o = out.get(i).copied().unwrap_or_default();
            for (n, o) in [m.r, m.g, m.b].into_iter().zip(o) {
                let n = n as usize - 1;
                pwm[n] = o.pwm;
                if o.pwm != 0 || ctrl[n] == 0 {
                    ctrl[n] = o.ctrl;
                }
            }
        }
        let mut f = Frame {
            buf: [0; FRAME_MAX],
            ends: [0; 3],
            n: 0,
        };
        if self.ctrl != Some(ctrl) {
            f.push(reg::LED_CTRL_BASE, &ctrl);
            self.ctrl = Some(ctrl);
        }
        f.push(reg::PWM_BASE, &pwm);
        f.push(reg::UPDATE, &[0x00]);
        Ok(f)
    }

    /// The last LED control write may not have arrived: rewrite next time.
    pub fn forget_ctrl(&mut self) {
        self.ctrl = None;
    }

    /// The bus, e.g. to send an [`Self::encode_outputs`] frame.
    pub fn i2c_mut(&mut self) -> &mut I2C {
        &mut self.i2c
    }

    /// [`Self::encode_outputs`], sent at once.
    pub fn set_outputs(&mut self, out: &[[crate::led_levels::Out; 3]]) -> Result<(), Error<I2C::Error>> {
        let f = self.encode_outputs(out)?;
        for m in f.messages() {
            if let Err(e) = self.write(m) {
                self.forget_ctrl();
                return Err(e);
            }
        }
        Ok(())
    }

    /// Sets every zone to the colour (scaled by the brightness) and latches it.
    pub fn set_colour(&mut self, c: Rgb) -> Result<(), Error<I2C::Error>> {
        self.full_current()?;
        let rgb = [c.r, c.g, c.b].map(|v| scale(v, self.brightness));
        let mut pwm = [0u8; 1 + NUM_CHANNELS];
        pwm[0] = reg::PWM_BASE;
        pwm[1..].copy_from_slice(&self.per_channel(rgb)?);
        self.write(&pwm)?;
        self.write(&[reg::UPDATE, 0x00])
    }

    /// Sets zone `i` to `colours[i]` (scaled by the brightness) and latches.
    /// Zones without a colour are turned off.
    /// Re-latches the current PWM values: a cheap check that the driver
    /// still acknowledges on the bus.
    pub fn ping(&mut self) -> Result<(), Error<I2C::Error>> {
        self.write(&[reg::UPDATE, 0x00])
    }

    pub fn set_zone_colours(&mut self, colours: &[Rgb]) -> Result<(), Error<I2C::Error>> {
        self.per_channel([0; 3])?; // validates the map
        self.full_current()?;
        let mut pwm = [0u8; 1 + NUM_CHANNELS];
        pwm[0] = reg::PWM_BASE;
        for (i, m) in self.zones.iter().enumerate() {
            let c = colours.get(i).copied().unwrap_or(Rgb::new(0, 0, 0));
            for (n, v) in [m.r, m.g, m.b].into_iter().zip([c.r, c.g, c.b]) {
                pwm[n as usize] = scale(v, self.brightness);
            }
        }
        self.write(&pwm)?;
        self.write(&[reg::UPDATE, 0x00])
    }

    /// Software shutdown plus hardware shutdown (SDB low).
    pub fn shutdown(&mut self) -> Result<(), Error<I2C::Error>> {
        self.write(&[reg::SHUTDOWN, 0x00])?;
        self.sdb.set_low().map_err(|_| Error::Pin)
    }
}

/// `v * brightness / 255`, rounded.
pub fn scale(v: u8, brightness: u8) -> u8 {
    ((v as u16 * brightness as u16 + 127) / 255) as u8
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mock::{MockDelay, MockI2c, MockPin, PinEvent};

    fn drv(map: ChannelMap) -> Is31fl3206<MockI2c, MockPin, MockDelay> {
        drv_zones(Box::leak(Box::new([map])))
    }

    fn drv_zones(zones: &'static [ChannelMap]) -> Is31fl3206<MockI2c, MockPin, MockDelay> {
        Is31fl3206::new(
            MockI2c::default(),
            MockPin::default(),
            MockDelay::default(),
            zones,
        )
    }

    #[test]
    fn zone_colours_go_to_their_own_channels() {
        let mut d = drv_zones(DEFAULT_ZONES);
        d.set_brightness(255);
        let c = [Rgb::new(1, 2, 3), Rgb::new(4, 5, 6)];
        d.set_zone_colours(&c).unwrap();
        let (i2c, _, _) = d.release();
        let mut pwm = vec![reg::PWM_BASE];
        pwm.extend([1, 2, 3, 4, 5, 6, 0, 0, 0, 0, 0, 0]);
        assert_eq!(i2c.writes[0].1, pwm);
        assert_eq!(i2c.writes[1].1, [reg::UPDATE, 0]);
    }

    #[test]
    fn default_zones_drive_all_three_leds() {
        let mut d = drv_zones(DEFAULT_ZONES);
        d.set_brightness(255);
        d.init().unwrap();
        d.set_colour(Rgb::new(10, 20, 30)).unwrap();
        let (i2c, _, _) = d.release();
        let w = &i2c.writes;
        let mut ctrl = vec![reg::LED_CTRL_BASE];
        ctrl.extend([LED_CTRL_ON; 9]);
        ctrl.extend([0u8; 3]);
        assert_eq!(w[2].1, ctrl);
        let mut pwm = vec![reg::PWM_BASE];
        pwm.extend([10, 20, 30, 10, 20, 30, 10, 20, 30, 0, 0, 0]);
        assert_eq!(w[w.len() - 2].1, pwm);
    }

    #[test]
    fn init_sequence() {
        let mut d = drv(ChannelMap { r: 4, g: 5, b: 12 });
        d.init().unwrap();
        let (i2c, pin, delay) = d.release();
        assert_eq!(pin.events, [PinEvent::Low, PinEvent::High]);
        assert!(delay.total_ns >= 20_000_000);

        let w = &i2c.writes;
        assert!(w.iter().all(|(a, _)| *a == ADDR));
        assert_eq!(w[0].1, [reg::RESET, 0x00]);
        assert_eq!(w[1].1, [reg::SHUTDOWN, 0x01]);
        let mut ctrl = vec![
            reg::LED_CTRL_BASE,
            0,
            0,
            0,
            0x10,
            0x10,
            0,
            0,
            0,
            0,
            0,
            0,
            0x10,
        ];
        assert_eq!(w[2].1, ctrl);
        ctrl.clear();
        let mut pwm = vec![reg::PWM_BASE];
        pwm.extend([0u8; 12]);
        assert_eq!(w[3].1, pwm);
        assert_eq!(w[4].1, [reg::UPDATE, 0x00]);
        assert_eq!(w.len(), 5);
    }

    #[test]
    fn colour_goes_to_mapped_channels_then_latches() {
        let mut d = drv(ChannelMap { r: 3, g: 1, b: 2 });
        d.set_brightness(255);
        d.set_colour(Rgb::new(10, 20, 30)).unwrap();
        let (i2c, _, _) = d.release();
        let mut pwm = vec![reg::PWM_BASE, 20, 30, 10];
        pwm.extend([0u8; 9]);
        assert_eq!(i2c.writes[0].1, pwm);
        assert_eq!(i2c.writes[1].1, [reg::UPDATE, 0]);
    }

    #[test]
    fn brightness_scales_pwm() {
        assert_eq!(scale(255, 255), 255);
        assert_eq!(scale(255, 64), 64);
        assert_eq!(scale(128, 128), 64);
        assert_eq!(scale(0, 255), 0);
        let mut d = drv(BOTTOM);
        d.set_colour(Rgb::new(255, 0, 0)).unwrap();
        assert_eq!(d.release().0.writes[0].1[1], DEFAULT_BRIGHTNESS);
    }

    #[test]
    fn outputs_set_pwm_and_scaling_and_rewrite_scaling_only_on_change() {
        use crate::led_levels::Out;
        let mut d = drv_zones(DEFAULT_ZONES);
        d.init().unwrap();
        let o = |pwm, ctrl| Out { pwm, ctrl };
        let mut out = [[Out::default(); 3]; 3];
        out[1] = [o(2, 0x13), o(0, 0x10), o(255, 0x10)];
        d.set_outputs(&out).unwrap();
        out[1][0] = o(3, 0x13); // PWM only
        d.set_outputs(&out).unwrap();
        out[1][0] = o(0, 0x10); // off: keeps its scaling
        d.set_outputs(&out).unwrap();
        d.set_colour(Rgb::new(1, 1, 1)).unwrap(); // back to full current
        let (i2c, _, _) = d.release();
        let w: Vec<_> = i2c.writes.into_iter().skip(5).map(|(_, b)| b).collect();
        let mut ctrl = vec![reg::LED_CTRL_BASE];
        ctrl.extend([0x10, 0x10, 0x10, 0x13, 0x10, 0x10, 0x10, 0x10, 0x10, 0, 0, 0]);
        assert_eq!(w[0], ctrl);
        let mut pwm = vec![reg::PWM_BASE];
        pwm.extend([0, 0, 0, 2, 0, 255, 0, 0, 0, 0, 0, 0]);
        assert_eq!(w[1], pwm);
        assert_eq!(w[2], [reg::UPDATE, 0]);
        assert_eq!(w[3][..5], [reg::PWM_BASE, 0, 0, 0, 3]);
        assert_eq!(w[5][..5], [reg::PWM_BASE, 0, 0, 0, 0]);
        assert_eq!(w[6], [reg::UPDATE, 0]);
        assert_eq!(w[7][..5], [reg::LED_CTRL_BASE, 0x10, 0x10, 0x10, 0x10]);
        assert_eq!(w.len(), 10);
    }

    #[test]
    fn bad_map_is_rejected_before_any_io() {
        let mut d = drv(ChannelMap { r: 0, g: 1, b: 13 });
        assert_eq!(d.init(), Err(Error::BadMap));
        let (i2c, pin, _) = d.release();
        assert!(i2c.writes.is_empty() && pin.events.is_empty());
    }

    #[test]
    fn i2c_error_propagates() {
        let mut d = drv(BOTTOM);
        d.i2c.fail = true;
        assert!(matches!(d.init(), Err(Error::I2c(_))));
    }

    #[test]
    fn shutdown_sequence() {
        let mut d = drv(BOTTOM);
        d.shutdown().unwrap();
        let (i2c, pin, _) = d.release();
        assert_eq!(i2c.writes[0].1, [reg::SHUTDOWN, 0x00]);
        assert_eq!(pin.events, [PinEvent::Low]);
    }
}
