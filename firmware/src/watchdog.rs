//! Windowed watchdog (WWDT): resets the mouse if the main loop stops
//! running (a hung I2C or SPI transfer, a USB lock-up), instead of leaving
//! it dead until it is unplugged.
//!
//! Clocked from the watchdog oscillator: its reset setting is 1.0 MHz / 2,
//! and the WWDT divides by 4 again, so the timer counts at 125 kHz
//! (±40 %: the oscillator is not trimmed). [`TIMEOUT_MS`] is long enough
//! for the slowest blocking step (the sensor's ~100 ms power-up) even with
//! the oscillator 40 % fast. Once started it cannot be stopped; any reset,
//! including the one into the DFU bootloader, turns it off again.

use lpc51u68_hal::{pac, syscon};

/// Nominal timeout (ms): between 0.7 and 1.7 s in practice.
pub const TIMEOUT_MS: u32 = 1000;
const WDT_HZ: u32 = 500_000 / 4;
const PDEN_WDT_OSC: u32 = 1 << 20;
const WDEN: u32 = 1 << 0;
const WDRESET: u32 = 1 << 1;

fn wwdt() -> &'static pac::wwdt::RegisterBlock {
    // SAFETY: only this module touches the WWDT, from the main loop.
    unsafe { &*pac::Wwdt::ptr() }
}

/// Powers the watchdog oscillator and starts the watchdog.
pub fn start(sys: &pac::Syscon) {
    // SAFETY: PDRUNCFGCLR0 is write-1-to-clear; only the oscillator's bit.
    sys.pdruncfgclr0().write(|w| unsafe { w.bits(PDEN_WDT_OSC) });
    syscon::enable_clock(syscon::Periph::Wwdt);
    let w = wwdt();
    // SAFETY: 24-bit count; mode bits from UM11071 (enable, reset on timeout).
    w.tc().write(|r| unsafe { r.count().bits(WDT_HZ / 1000 * TIMEOUT_MS) });
    w.mod_().write(|r| unsafe { r.bits(WDEN | WDRESET) });
    feed(); // the first feed starts it
}

/// Restarts the timeout.
#[inline]
pub fn feed() {
    let w = wwdt();
    // SAFETY: the feed sequence; no interrupts can split it.
    w.feed().write(|r| unsafe { r.feed().bits(0xAA) });
    w.feed().write(|r| unsafe { r.feed().bits(0x55) });
}

/// Why the chip last reset (SYSRSTSTAT, `da2_logic::ctl::reset` bits), and
/// clears it so the next reset reports only its own cause.
pub fn take_reset_cause(sys: &pac::Syscon) -> u8 {
    let bits = sys.sysrststat().read().bits() & 0x1F;
    // SAFETY: write-1-to-clear status bits.
    sys.sysrststat().write(|w| unsafe { w.bits(bits) });
    bits as u8
}
