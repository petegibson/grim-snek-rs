//! Hardware-independent logic for the DeathAdder V2 open firmware.
//!
//! Everything in here is `no_std`, free of MCU register access and unit-tested
//! on the host (`cargo test -p da2-logic`). The firmware crate wires these
//! pieces to the real peripherals.
#![cfg_attr(not(test), no_std)]

pub mod buttons;
pub mod ctl;
pub mod debounce;
pub mod detent;
pub mod dpi;
pub mod hid;
pub mod health;
pub mod idle;
pub mod image;
pub mod input;
pub mod is31fl3206;
pub mod led_levels;
pub mod lighting;
pub mod macro_rec;
pub mod motion;
pub mod mouse;
pub mod orient;
pub mod paw3399;
pub mod quadrature;
pub mod sensor_page;
pub mod settings;
pub mod wheel_log;

#[cfg(test)]
pub(crate) mod mock;
