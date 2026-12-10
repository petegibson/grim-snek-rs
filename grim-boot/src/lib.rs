//! Shared between the Grim Snek bootloader, the mouse firmware and `xtask`:
//! the flash layout, the app image header, and the one-shot DFU request
//! mailbox. `no_std`; the image logic is host-tested.
//!
//! Flash layout (LPC51U68, 256 KiB, 32 KiB sectors, 256-byte pages):
//!
//! | Range               | Contents |
//! |---------------------|----------|
//! | `0x00000..0x08000`  | bootloader (sector 0) |
//! | `0x08000..0x08100`  | app header: magic, length, CRC-32 |
//! | `0x08100..0x3DF00`  | app (vector table first) |
//! | `0x3DF00..0x3E000`  | sensor init page (`da2_logic::sensor_page`) |
//! | `0x3E000..0x40000`  | settings ring (`da2_logic::settings`) |
//!
//! The bootloader's DFU erases whole 32 KiB sectors, so writing the last
//! sector over DFU would also erase the sensor init and settings pages; the
//! firmware writes those pages itself with page erase.
#![cfg_attr(not(test), no_std)]

#[cfg(target_os = "none")]
pub mod boot_request;
pub mod image;

/// Start of the app package (header page).
pub const APP_START: u32 = 0x8000;
/// App vector table (the app is linked here).
pub const VECTOR_START: u32 = 0x8100;
/// The firmware's sensor init page.
pub const SENSOR_PAGE: u32 = 0x3_DF00;
/// End of the app: the app must not reach the sensor init page.
pub const APP_END: u32 = SENSOR_PAGE;
/// Start of the firmware's settings ring.
pub const SETTINGS_START: u32 = 0x3_E000;
/// End of flash.
pub const FLASH_END: u32 = 0x4_0000;
/// Flash page size.
pub const PAGE_LEN: u32 = 256;

const _: () = assert!(SENSOR_PAGE + PAGE_LEN == SETTINGS_START);
