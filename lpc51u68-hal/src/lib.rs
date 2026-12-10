//! Minimal hardware abstraction for the NXP LPC51U68, written for the
//! DeathAdder V2 firmware. Only the features the mouse needs are covered.
//!
//! References: NXP UM11071 (LPC51U68 user manual) and the NXP MCUXpresso SDK
//! drivers shipped in the `NXP.LPC51U68_DFP` 25.06.00 CMSIS pack
//! (`fsl_clock.c`, `fsl_power.c`, `PERI_USB.h`; BSD-3-Clause). Where code
//! follows an SDK sequence closely this is noted at the function.
#![no_std]

pub use lpc51u68_pac as pac;

pub mod clocks;
pub mod gpio;
pub mod i2c;
pub mod iocon;
pub mod spi;
pub mod syscon;
pub mod timer;
pub mod usb;
