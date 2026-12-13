//! LEDs in DFU mode, so it is visible without `lsusb`: all zones breathe
//! blue when DFU was asked for (button chord, `dfu-util`, no valid app) and
//! red when the app kept failing to start (crash-loop fallback).
//!
//! Best effort: if the LED driver does not answer, DFU works regardless.

use da2_logic::dpi::Rgb;
use da2_logic::is31fl3206::{self, Is31fl3206};
use lpc51u68_hal::gpio::Pin;
use lpc51u68_hal::i2c::I2cMaster;
use lpc51u68_hal::iocon::{self, func, DIGITAL, FILTER_OFF, GPIO_OUT, I2C_MODE};
use lpc51u68_hal::syscon::{self, Periph};
use lpc51u68_hal::{pac, timer};

/// Frame period (ms) and breathing period (ms).
const FRAME_MS: u32 = 20;
const PERIOD_MS: u32 = 2000;
/// Brightest level of the breathing (of 255): visible, not glaring.
const PEAK: u32 = 96;

pub struct DfuLeds {
    driver: Is31fl3206<I2cMaster, Pin, timer::Delay>,
    up: bool,
    colour: Rgb,
    next_frame: u32,
    level: Option<u8>,
}

fn output(port: u8, pin: u8, high: bool) -> Pin {
    iocon::configure(port, pin, GPIO_OUT);
    // SAFETY: each pin is created once, here; the app reconfigures them.
    unsafe { Pin::new(port, pin) }.into_output(high)
}

impl DfuLeds {
    /// Pins as the app sets them (`firmware/src/board.rs`).
    pub fn new(fc: pac::Flexcomm4, i2c: pac::I2c4, delay: timer::Delay, crash_loop: bool) -> Self {
        syscon::enable_clock(Periph::Gpio1);
        let _p1_5 = output(1, 5, true); // possibly the LED/sensor regulator enable
        let sdb = output(0, 20, false);
        for pin in [25, 26] {
            iocon::configure(0, pin, func(1) | DIGITAL | FILTER_OFF | I2C_MODE);
        }
        let mut driver = Is31fl3206::new(
            I2cMaster::flexcomm4_400khz(fc, i2c),
            sdb,
            delay,
            is31fl3206::DEFAULT_ZONES,
        );
        driver.set_brightness(255);
        let up = driver.init().is_ok();
        Self {
            driver,
            up,
            colour: if crash_loop { Rgb::new(255, 0, 0) } else { Rgb::new(0, 0, 255) },
            next_frame: timer::now_us(),
            level: None,
        }
    }

    /// Call from the polling loop; writes a frame every `FRAME_MS`.
    pub fn update(&mut self) {
        let now = timer::now_us();
        if !self.up || (now.wrapping_sub(self.next_frame) as i32) < 0 {
            return;
        }
        self.next_frame = now.wrapping_add(FRAME_MS * 1000);
        let t = now / 1000 % PERIOD_MS;
        let tri = if t < PERIOD_MS / 2 { t } else { PERIOD_MS - t };
        let level = (8 + tri * (PEAK - 8) * 2 / PERIOD_MS) as u8;
        if self.level == Some(level) {
            return;
        }
        self.level = Some(level);
        let s = |c: u8| (u32::from(c) * u32::from(level) / 255) as u8;
        let c = Rgb::new(s(self.colour.r), s(self.colour.g), s(self.colour.b));
        if self.driver.set_zone_colours(&[c; 3]).is_err() {
            self.up = false;
        }
    }
}
