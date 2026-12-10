//! One-shot DFU request shared between the application and bootloader.

use core::ptr::{read_volatile, write_volatile};

// Both linker layouts end the application stack at this address and reserve
// the rest of SRAM0. The ROM IAP scratch space is at the very top of SRAM0.
const MAILBOX: *mut u32 = 0x2000_ff00 as *mut u32;
const DFU_REQUEST: u32 = 0x4753_4446;

/// Records a DFU request and resets; the bootloader then stays in DFU.
pub fn reset_into_dfu() -> ! {
    // SAFETY: this region is reserved in both linker layouts.
    unsafe {
        write_volatile(MAILBOX.add(1), !DFU_REQUEST);
        write_volatile(MAILBOX, DFU_REQUEST);
    }
    cortex_m::asm::dsb();
    cortex_m::peripheral::SCB::sys_reset()
}

/// Takes (and clears) a pending request. Only a software reset counts.
pub fn take(software_reset: bool) -> bool {
    // SAFETY: this region is reserved in both linker layouts.
    unsafe {
        let requested = software_reset
            && read_volatile(MAILBOX) == DFU_REQUEST
            && read_volatile(MAILBOX.add(1)) == !DFU_REQUEST;
        write_volatile(MAILBOX, 0);
        write_volatile(MAILBOX.add(1), 0);
        requested
    }
}
