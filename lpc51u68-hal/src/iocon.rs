//! IOCON pin configuration (UM11071 ch. 9).
//!
//! Values follow the notation in `docs/hardware.md`: FUNC bits 2:0, MODE bits
//! 4:3, DIGIMODE bit 7, FILTEROFF bit 8. I2C ("type I") pins use bit 5 as
//! I2CSLEW, bit 9 as I2CDRIVE, bit 10 as I2CFILTER instead.

use crate::pac;

pub const fn func(n: u32) -> u32 {
    n & 0x7
}
/// MODE = pull-up.
pub const PULL_UP: u32 = 0x2 << 3;
/// MODE = inactive (no pull).
pub const NO_PULL: u32 = 0x0 << 3;
pub const DIGITAL: u32 = 1 << 7;
/// Disable the 10 ns input glitch filter.
pub const FILTER_OFF: u32 = 1 << 8;
/// Type-I pins: I2CSLEW = 0 (I2C mode), I2CDRIVE = 0 (4 mA, fine for
/// 400 kHz), I2CFILTER = 0 (50 ns glitch filter on).
pub const I2C_MODE: u32 = 0;

/// GPIO input with pull-up, digital, filter off (= the reset value 0x190).
pub const GPIO_IN_PULLUP: u32 = func(0) | PULL_UP | DIGITAL | FILTER_OFF;
/// GPIO output (pull-up kept as at reset, harmless when driving).
pub const GPIO_OUT: u32 = func(0) | PULL_UP | DIGITAL | FILTER_OFF;

/// Write the IOCON register of `P<port>_<pin>`.
///
/// IOCON register for PIOm_n lives at `IOCON + m * 0x80 + n * 4`.
pub fn configure(port: u8, pin: u8, value: u32) {
    debug_assert!(port <= 1 && pin < 32);
    let addr = pac::Iocon::ptr() as usize + port as usize * 0x80 + pin as usize * 4;
    // SAFETY: address is a valid IOCON register; each pin has its own word.
    unsafe { core::ptr::write_volatile(addr as *mut u32, value) };
}

/// Read back an IOCON register (diagnostics).
pub fn read(port: u8, pin: u8) -> u32 {
    let addr = pac::Iocon::ptr() as usize + port as usize * 0x80 + pin as usize * 4;
    // SAFETY: as above.
    unsafe { core::ptr::read_volatile(addr as *const u32) }
}
