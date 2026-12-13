//! SYSCON peripheral clock gates and resets (UM11071 ch. 6/7).

use crate::pac;

/// Peripherals with an AHB clock gate and reset in AHBCLKCTRLn / PRESETCTRLn.
/// The bit positions are the same in both register pairs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Periph {
    InputMux,
    Iocon,
    Gpio0,
    Gpio1,
    Pint,
    Flexcomm3,
    Flexcomm4,
    Usb0,
    Ctimer0,
    Wwdt,
}

impl Periph {
    /// (register index, bit). Values from the SDK `fsl_clock.h` gate table.
    const fn reg_bit(self) -> (usize, u32) {
        match self {
            Periph::InputMux => (0, 11),
            Periph::Iocon => (0, 13),
            Periph::Gpio0 => (0, 14),
            Periph::Gpio1 => (0, 15),
            Periph::Pint => (0, 18),
            Periph::Flexcomm3 => (1, 14),
            Periph::Flexcomm4 => (1, 15),
            Periph::Usb0 => (1, 25),
            Periph::Ctimer0 => (1, 26),
            Periph::Wwdt => (0, 22),
        }
    }
}

fn syscon() -> &'static pac::syscon::RegisterBlock {
    // SAFETY: the SET/CLR registers used here are write-1-to-act, so
    // concurrent use cannot corrupt other bits.
    unsafe { &*pac::Syscon::ptr() }
}

pub fn enable_clock(p: Periph) {
    let (r, b) = p.reg_bit();
    syscon()
        .ahbclkctrlset(r)
        .write(|w| unsafe { w.bits(1 << b) });
}

pub fn disable_clock(p: Periph) {
    let (r, b) = p.reg_bit();
    syscon()
        .ahbclkctrlclr(r)
        .write(|w| unsafe { w.bits(1 << b) });
}

/// Pulse the peripheral reset.
pub fn reset(p: Periph) {
    let (r, b) = p.reg_bit();
    syscon()
        .presetctrlset(r)
        .write(|w| unsafe { w.bits(1 << b) });
    syscon()
        .presetctrlclr(r)
        .write(|w| unsafe { w.bits(1 << b) });
}

/// Enable the clock and pulse the reset.
pub fn enable_and_reset(p: Periph) {
    enable_clock(p);
    reset(p);
}

/// Flexcomm function clock source (FXCOMCLKSEL, UM11071 §6.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum FlexcommClock {
    Fro12M = 0,
    FroHf = 1,
    None = 7,
}

pub fn set_flexcomm_clock(fc: usize, src: FlexcommClock) {
    syscon()
        .fxcomclksel(fc)
        .write(|w| unsafe { w.bits(src as u32) });
}

/// Brown-out reset at level 3, 2.3 V (BODCTRL: BODRSTLEV = 3, BODRSTENA).
const BODCTRL_RESET_2V3: u32 = 0b11 | (1 << 2);
/// PDRUNCFG0 bit 7, PDEN_BOD_RST (powered at reset; cleared to be sure).
const PDEN_BOD_RST: u32 = 1 << 7;

/// Resets the chip if VDD falls below 2.3 V, so a flash erase or program
/// never runs on a sagging supply (e.g. while the cable is pulled). USB
/// needs VDD of at least 3.0 V, so a working mouse never trips it.
pub fn enable_brownout_reset() {
    let s = syscon();
    // SAFETY: PDRUNCFGCLR0 is write-1-to-clear; BODCTRL is only written
    // here, with its documented fields (UM11071).
    s.pdruncfgclr0().write(|w| unsafe { w.bits(PDEN_BOD_RST) });
    s.bodctrl().write(|w| unsafe { w.bits(BODCTRL_RESET_2V3) });
}
