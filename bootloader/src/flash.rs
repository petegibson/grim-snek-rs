use core::cell::Cell;

use grim_boot::{image, Erase, APP_START, DFU_MEM_MAP, FLASH_END, PAGE_LEN};
use lpc51u68_hal::{clocks, timer};
use usbd_dfu::{DFUManifestationError, DFUMemError, DFUMemIO};

const PAGE_SIZE: usize = 256;
const SECTOR_SIZE: u32 = grim_boot::SECTOR_LEN;
const CLOCK_KHZ: u32 = clocks::MAIN_CLOCK_HZ / 1000;
const PREPARE_SECTORS: u32 = 50;
const PROGRAM_FLASH: u32 = 51;
const ERASE_SECTORS: u32 = 52;
const ERASE_PAGES: u32 = 59;

#[repr(align(4))]
pub struct ApplicationFlash<'a> {
    page: [u8; PAGE_SIZE],
    pending_length: usize,
    restart_requested_at: &'a Cell<Option<u32>>,
}

impl<'a> ApplicationFlash<'a> {
    pub const fn new(restart_requested_at: &'a Cell<Option<u32>>) -> Self {
        Self {
            page: [0xff; PAGE_SIZE],
            pending_length: 0,
            restart_requested_at,
        }
    }

    /// Runs one erase from `grim_boot` (which only yields app sectors and
    /// pages of the last sector).
    fn run_erase(e: Erase) -> Result<(), DFUMemError> {
        let (command, first, last, sectors) = match e {
            Erase::Sectors(a, b) => (ERASE_SECTORS, a, b, (a, b)),
            Erase::Pages(a, b) => {
                let s = |p: u32| p * PAGE_LEN / SECTOR_SIZE;
                (ERASE_PAGES, a, b, (s(a), s(b)))
            }
        };
        if sectors.0 < APP_START / SECTOR_SIZE || first > last {
            return Err(DFUMemError::Address);
        }
        cortex_m::interrupt::free(|_| {
            if !crate::iap([PREPARE_SECTORS, sectors.0, sectors.1, 0, 0])
                || !crate::iap([command, first, last, CLOCK_KHZ, 0])
            {
                return Err(DFUMemError::Erase);
            }
            Ok(())
        })
    }
}

impl DFUMemIO for ApplicationFlash<'_> {
    const INITIAL_ADDRESS_POINTER: u32 = APP_START;
    const MEM_INFO_STRING: &'static str = DFU_MEM_MAP;
    const TRANSFER_SIZE: u16 = PAGE_SIZE as u16;
    const PROGRAM_TIME_MS: u32 = 10;
    const ERASE_TIME_MS: u32 = grim_boot::ERASE_MS + 20;
    // The host sleeps this long, then waits up to its own transfer timeout
    // (dfu-util: 5 s) for the status: together enough for the worst case.
    const FULL_ERASE_TIME_MS: u32 = grim_boot::MASS_ERASE_MAX_MS - 4000;
    const MANIFESTATION_TIME_MS: u32 = 100;
    const MANIFESTATION_TOLERANT: bool = false;

    fn read(&mut self, address: u32, length: usize) -> Result<&[u8], DFUMemError> {
        if !in_app(address, length) || length > PAGE_SIZE {
            return Err(DFUMemError::Address);
        }
        // SAFETY: the flash range has been checked, and self is borrowed
        // until the DFU class has finished using the returned bytes.
        Ok(unsafe { core::slice::from_raw_parts(address as *const u8, length) })
    }

    fn store_write_buffer(&mut self, source: &[u8]) -> Result<(), ()> {
        self.pending_length = 0;
        if source.is_empty() || source.len() > PAGE_SIZE {
            return Err(());
        }
        self.page.fill(0xff);
        self.page[..source.len()].copy_from_slice(source);
        self.pending_length = source.len();
        Ok(())
    }

    fn program(&mut self, address: u32, length: usize) -> Result<(), DFUMemError> {
        let expected = core::mem::take(&mut self.pending_length);
        if length == 0 || length != expected {
            return Err(DFUMemError::Write);
        }
        if !in_app(address, PAGE_SIZE) || !address.is_multiple_of(PAGE_SIZE as u32) {
            return Err(DFUMemError::Address);
        }

        // SAFETY: the entire page was checked above.
        let current = || unsafe { core::slice::from_raw_parts(address as *const u8, PAGE_SIZE) };
        if current() == self.page {
            return Ok(());
        }
        if current().iter().any(|&byte| byte != 0xff) {
            return Err(DFUMemError::CheckErased);
        }

        let sector = address / SECTOR_SIZE;
        let source = self.page.as_ptr() as u32;
        cortex_m::interrupt::free(|_| {
            if !crate::iap([PREPARE_SECTORS, sector, sector, 0, 0])
                || !crate::iap([PROGRAM_FLASH, address, source, PAGE_SIZE as u32, CLOCK_KHZ])
            {
                return Err(DFUMemError::Prog);
            }
            Ok(())
        })?;

        // Read back through the ROM compare command. The IAP call is opaque
        // to the compiler and avoids reusing the pre-program flash reads.
        if !crate::iap([56, address, source, PAGE_SIZE as u32, 0]) {
            return Err(DFUMemError::Verify);
        }
        Ok(())
    }

    /// One erase block of [`DFU_MEM_MAP`]: a sector, or a page in the last
    /// sector (including the persistent area, when addressed on purpose).
    fn erase(&mut self, address: u32) -> Result<(), DFUMemError> {
        Self::run_erase(grim_boot::erase(address).ok_or(DFUMemError::Address)?)
    }

    /// Everything but the persistent area (sensor script, settings),
    /// skipping blocks that are blank already.
    fn erase_all(&mut self) -> Result<(), DFUMemError> {
        let blank = |address: u32, len: u32| {
            // SAFETY: grim_boot only asks about app-region flash.
            unsafe { core::slice::from_raw_parts(address as *const u8, len as usize) }
                .iter()
                .all(|&b| b == 0xFF)
        };
        grim_boot::mass_erase(blank, Self::run_erase)
    }

    fn manifestation(&mut self) -> Result<(), DFUManifestationError> {
        if valid_app() {
            self.restart_requested_at.set(Some(timer::now_us()));
            Ok(())
        } else {
            Err(DFUManifestationError::Firmware)
        }
    }
}

fn in_app(address: u32, length: usize) -> bool {
    (APP_START..FLASH_END).contains(&address) && length <= (FLASH_END - address) as usize
}

pub fn valid_app() -> bool {
    // SAFETY: the whole slice lies in the statically allocated app region.
    let slot = unsafe {
        core::slice::from_raw_parts(APP_START as *const u8, (FLASH_END - APP_START) as usize)
    };
    image::valid(slot)
}
