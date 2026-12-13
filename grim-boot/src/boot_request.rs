//! Shared between the application and bootloader in reserved RAM, which
//! survives every reset but power-on: the one-shot DFU request (words 0–1)
//! and the count of app starts that have not yet proved healthy
//! (words 2–3), for falling back to DFU after a crash loop.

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

/// Starts that may fail in a row before the bootloader stays in DFU.
pub const MAX_FAILED_STARTS: u32 = 3;

fn starts() -> Option<u32> {
    // SAFETY: this region is reserved in both linker layouts.
    unsafe {
        let n = read_volatile(MAILBOX.add(2));
        (read_volatile(MAILBOX.add(3)) == !n).then_some(n)
    }
}

fn set_starts(n: u32) {
    // SAFETY: as above.
    unsafe {
        write_volatile(MAILBOX.add(2), n);
        write_volatile(MAILBOX.add(3), !n);
    }
}

/// Bootloader, about to start the app: counts the start and returns the
/// number of starts since the app last reported healthy, this one included.
/// `fresh`: power-on or brown-out (RAM content is undefined), start at 1.
pub fn count_start(fresh: bool) -> u32 {
    let n = if fresh { 0 } else { starts().unwrap_or(0) }.saturating_add(1);
    set_starts(n);
    n
}

/// App: it has run long enough to count as healthy. Returns how many starts
/// before this one failed (0 with a bootloader that does not count).
pub fn report_healthy() -> u32 {
    let failed = starts().map_or(0, |n| n.saturating_sub(1));
    set_starts(0);
    failed
}

/// Bootloader, giving up on the app: the next reset tries it again.
pub fn forget_starts() {
    set_starts(0);
}
