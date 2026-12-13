//! Open firmware for the Razer DeathAdder V2 (NXP LPC51U68).
//!
//! The real firmware only builds for `thumbv6m-none-eabi`. On the host this
//! file compiles to an empty stub so workspace-wide `cargo build`/`cargo test`
//! keep working (the testable logic lives in the `da2-logic` crate).
#![cfg_attr(target_os = "none", no_std)]
#![cfg_attr(target_os = "none", no_main)]

#[cfg(target_os = "none")]
mod app;
#[cfg(target_os = "none")]
mod board;
#[cfg(target_os = "none")]
mod config;
#[cfg(target_os = "none")]
mod ctl_usb;
#[cfg(target_os = "none")]
mod dfu_runtime;
#[cfg(target_os = "none")]
mod flash_store;
#[cfg(target_os = "none")]
mod watchdog;

#[cfg(not(target_os = "none"))]
fn main() {
    eprintln!("da2-firmware only runs on the MCU: build with --target thumbv6m-none-eabi");
}
