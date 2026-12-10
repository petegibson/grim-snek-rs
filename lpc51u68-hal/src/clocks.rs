//! Clock setup: main clock from the 96 MHz FRO, crystal-less USB.
//!
//! The sequence is a Rust port of the MCUXpresso SDK functions
//! `POWER_SetVoltageForFreq()` (fsl_power.c), `CLOCK_SetupFROClocking()` and
//! `CLOCK_EnableUsbfs0Clock()` (fsl_clock.c) from NXP.LPC51U68_DFP 25.06.00,
//! Copyright 2016-2019 NXP, BSD-3-Clause.

use crate::pac;

/// fro_hf / main clock / AHB clock after [`init_fro_96mhz`].
pub const MAIN_CLOCK_HZ: u32 = 96_000_000;
/// fro_12m, always available.
pub const FRO_12M_HZ: u32 = 12_000_000;

/// PDRUNCFG0 bits (UM11071 §6.5.48 / SDK fsl_power.c).
const PD_LP_VD1: u32 = 1 << 2;
const PD_FRO: u32 = 1 << 4;
const PD_USB0_PHY: u32 = 1 << 21;
const PD_LP_VD2: u32 = 1 << 27;
const PD_LP_VD3: u32 = 1 << 28;
const PD_LP_VD8: u32 = 1 << 29;

/// Undocumented-in-UM power controller used by the SDK to set core
/// regulator levels (fsl_power.c: `POWER_BASE`, `VDCTRL[5]` at offset 0).
const POWER_VDCTRL: *mut u32 = 0x4002_0000 as *mut u32;
const VD1: usize = 0;
const VD2: usize = 1;
const VD3: usize = 2;
const VD8: usize = 3;
const VD9: usize = 4;
const V1200: u32 = 0xB;
const V1250: u32 = 0xC;

/// Factory FRO trim for 96 MHz, in the flash index sector (fsl_clock.c
/// `INDEX_SECTOR_TRIM96`).
const INDEX_SECTOR_TRIM96: *const u32 = 0x0100_0430 as *const u32;

/// FROCTRL fields (UM11071 Table 142).
const FROCTRL_TRIM_MASK: u32 = 0x3FFF;
const FROCTRL_SEL_96MHZ: u32 = 1 << 14;
const FROCTRL_FREQTRIM_MASK: u32 = 0xFF << 16;
const FROCTRL_USBCLKADJ: u32 = 1 << 24;
const FROCTRL_USBMODCHG: u32 = 1 << 25;
const FROCTRL_HSPDCLK: u32 = 1 << 30;
const FROCTRL_WRTRIM: u32 = 1 << 31;

fn syscon() -> &'static pac::syscon::RegisterBlock {
    // SAFETY: clock setup runs once, early, before anything else uses SYSCON.
    unsafe { &*pac::Syscon::ptr() }
}

fn set_vd_level(domain: usize, level: u32) {
    // SAFETY: SDK-documented register, see module docs.
    unsafe { core::ptr::write_volatile(POWER_VDCTRL.add(domain), level & 0xF) };
}

/// Switch the main clock to fro_hf = 96 MHz (SDK `BOARD_BootClockFROHF96M`
/// order: run from FRO 12 MHz, raise voltage and flash wait states, retrim
/// the FRO to 96 MHz, then switch).
///
/// VERIFY: open-questions #13 — the core regulator writes come from the SDK,
/// not from UM11071; confirm the chip runs stably at 96 MHz.
pub fn init_fro_96mhz() {
    let sys = syscon();

    // Power the FRO and run from fro_12m while reconfiguring.
    sys.pdruncfgclr0().write(|w| unsafe { w.bits(PD_FRO) });
    sys.mainclksela().write(|w| unsafe { w.bits(0) });
    sys.mainclkselb().write(|w| unsafe { w.bits(0) });

    // POWER_SetVoltageForFreq(96 MHz)
    sys.pdruncfgclr0()
        .write(|w| unsafe { w.bits(PD_LP_VD1 | PD_LP_VD2 | PD_LP_VD3 | PD_LP_VD8) });
    set_vd_level(VD2, V1200);
    set_vd_level(VD3, V1200);
    set_vd_level(VD9, V1200);
    set_vd_level(VD1, V1250);
    set_vd_level(VD3, V1250);
    set_vd_level(VD8, V1250);
    // FLASHTIM = 5 -> 6 system clocks per flash access (<= 100 MHz).
    sys.flashcfg()
        .modify(|r, w| unsafe { w.bits((r.bits() & !(0xF << 12)) | (5 << 12)) });

    // CLOCK_SetupFROClocking(96 MHz): load factory trim, select 96 MHz.
    let usb_adj = sys.froctrl().read().bits() & FROCTRL_USBCLKADJ;
    // SAFETY: fixed ROM/index-sector address documented by the SDK.
    let trim = unsafe { core::ptr::read_volatile(INDEX_SECTOR_TRIM96) };
    sys.froctrl().write(|w| unsafe {
        w.bits(
            (trim & (FROCTRL_TRIM_MASK | FROCTRL_FREQTRIM_MASK))
                | FROCTRL_SEL_96MHZ
                | FROCTRL_WRTRIM
                | usb_adj
                | FROCTRL_HSPDCLK,
        )
    });

    // main_clk = fro_hf (MAINCLKSELA = 3, MAINCLKSELB = 0), AHB divider 1.
    sys.mainclksela().write(|w| unsafe { w.bits(3) });
    sys.mainclkselb().write(|w| unsafe { w.bits(0) });
    sys.ahbclkdiv().write(|w| unsafe { w.bits(0) });
}

/// Enable the USB0 full-speed device clock from fro_hf / 2 = 48 MHz and turn
/// on FRO auto-trim from USB SOF (FROCTRL.USBCLKADJ, UM11071 Table 142).
///
/// Must be called after [`init_fro_96mhz`]. Port of
/// `CLOCK_EnableUsbfs0Clock(kCLOCK_UsbSrcFro, 96 MHz)` plus PHY power-up.
pub fn enable_usb_clock() {
    let sys = syscon();
    crate::syscon::disable_clock(crate::syscon::Periph::Usb0);

    sys.pdruncfgclr0().write(|w| unsafe { w.bits(PD_USB0_PHY) });
    // USBCLKDIV = 1 -> divide by 2.
    sys.usbclkdiv().write(|w| unsafe { w.bits(1) });
    // Keep SEL/trim (WRTRIM = 0 means they are not written), clear bit 15 and
    // bits 29:26 as the SDK does, enable HSPDCLK and USB clock adjust.
    sys.froctrl().modify(|r, w| unsafe {
        w.bits(
            (r.bits() & !((1 << 15) | (0xF << 26) | FROCTRL_WRTRIM))
                | FROCTRL_HSPDCLK
                | FROCTRL_USBCLKADJ,
        )
    });
    // USBCLKSEL = 0: fro_hf.
    sys.usbclksel().write(|w| unsafe { w.bits(0) });

    crate::syscon::enable_and_reset(crate::syscon::Periph::Usb0);
}

/// True while the FRO is being retrimmed from USB SOF (FREQTRIM must not be
/// read while set). Diagnostic.
pub fn usb_trim_changing() -> bool {
    syscon().froctrl().read().bits() & FROCTRL_USBMODCHG != 0
}

/// Current FREQTRIM value (only meaningful when [`usb_trim_changing`] is
/// false). Diagnostic, e.g. to confirm SOF trimming works.
pub fn fro_freqtrim() -> u8 {
    ((syscon().froctrl().read().bits() & FROCTRL_FREQTRIM_MASK) >> 16) as u8
}
