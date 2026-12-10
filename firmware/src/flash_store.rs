//! Flash pages the firmware writes itself, at the end of flash
//! (`grim_boot` has the layout): the sensor init page and the settings ring.
//! Written with the ROM IAP commands (UM11071 §4.6): prepare (50), copy RAM
//! to flash (51), erase page (59) and compare (56). The page formats live in
//! `da2_logic::sensor_page` and `da2_logic::settings`; the linker script
//! keeps code out of this region.

use da2_logic::sensor_page;
use da2_logic::settings::{self, Settings, PAGE_LEN, STORE_PAGES};
use grim_boot::{FLASH_END, SENSOR_PAGE, SETTINGS_START};
use lpc51u68_hal::clocks;

const SECTOR_LEN: u32 = 32 * 1024;
const IAP_ENTRY: usize = 0x0300_0205;
const CLOCK_KHZ: u32 = clocks::MAIN_CLOCK_HZ / 1000;
const PREPARE: u32 = 50;
const COPY: u32 = 51;
const COMPARE: u32 = 56;
const ERASE_PAGE: u32 = 59;

const _: () = assert!(SETTINGS_START + (STORE_PAGES * PAGE_LEN) as u32 == FLASH_END);
const _: () = assert!(sensor_page::PAGE_LEN == PAGE_LEN);

#[derive(Debug)]
pub struct WriteError;

pub struct FlashStore {
    /// Newest valid page: (index, seq).
    latest: Option<(usize, u32)>,
}

#[repr(align(4))]
struct PageBuf([u8; PAGE_LEN]);

fn flash_page(addr: u32) -> &'static [u8] {
    // SAFETY: the pages at the end of flash are memory-mapped and reserved
    // by the linker script.
    unsafe { core::slice::from_raw_parts(addr as *const u8, PAGE_LEN) }
}

fn page(i: usize) -> &'static [u8] {
    flash_page(SETTINGS_START + (i * PAGE_LEN) as u32)
}

fn iap(cmd: [u32; 5]) -> bool {
    let mut cmd = cmd;
    let mut result = [0u32; 5];
    // SAFETY: UM11071 §4.6 IAP entry point. The firmware uses no interrupts,
    // so nothing touches flash while the ROM erases or programs it. The top
    // 32 bytes of SRAM0 that the ROM uses are reserved in memory.x.
    unsafe {
        let entry: unsafe extern "C" fn(*mut u32, *mut u32) = core::mem::transmute(IAP_ENTRY);
        entry(cmd.as_mut_ptr(), result.as_mut_ptr());
    }
    result[0] == 0
}

/// Erases the page at `addr` and, with `data`, programs and verifies it.
fn write_page(addr: u32, data: Option<&[u8; PAGE_LEN]>) -> Result<(), WriteError> {
    let sector = addr / SECTOR_LEN;
    let page_no = addr / PAGE_LEN as u32;
    let buf = data.map(|d| PageBuf(*d));
    let ok = cortex_m::interrupt::free(|_| {
        let erased = iap([PREPARE, sector, sector, 0, 0])
            && iap([ERASE_PAGE, page_no, page_no, CLOCK_KHZ, 0]);
        match &buf {
            None => erased,
            Some(b) => {
                let src = b.0.as_ptr() as u32;
                erased
                    && iap([PREPARE, sector, sector, 0, 0])
                    && iap([COPY, addr, src, PAGE_LEN as u32, CLOCK_KHZ])
                    && iap([COMPARE, addr, src, PAGE_LEN as u32, 0])
            }
        }
    });
    if ok {
        Ok(())
    } else {
        Err(WriteError)
    }
}

/// The stored sensor power-up script, if the page is intact.
pub fn sensor_script() -> Option<&'static [u8]> {
    sensor_page::decode(flash_page(SENSOR_PAGE))
}

/// Stores `script` in the sensor init page (`None` erases it).
pub fn store_sensor_script(script: Option<&[u8]>) -> Result<(), WriteError> {
    match script {
        Some(s) => {
            let page = sensor_page::encode(s).ok_or(WriteError)?;
            write_page(SENSOR_PAGE, Some(&page))?;
            if sensor_script() == Some(s) {
                Ok(())
            } else {
                Err(WriteError)
            }
        }
        None => write_page(SENSOR_PAGE, None),
    }
}

impl FlashStore {
    /// Scans the ring and returns the store plus the saved settings (if any).
    pub fn open() -> (Self, Option<Settings>) {
        match settings::latest((0..STORE_PAGES).map(page)) {
            Some((i, seq, s)) => (
                Self {
                    latest: Some((i, seq)),
                },
                Some(s),
            ),
            None => (Self { latest: None }, None),
        }
    }

    /// Re-reads the newest saved settings.
    pub fn load(&self) -> Option<Settings> {
        self.latest
            .and_then(|(i, _)| settings::decode_page(page(i)))
            .map(|(_, s)| s)
    }

    /// Writes `s` to the next page of the ring.
    pub fn save(&mut self, s: &Settings) -> Result<(), WriteError> {
        let (slot, seq) = settings::next_slot(self.latest);
        let data = settings::encode_page(seq, s);
        write_page(SETTINGS_START + (slot * PAGE_LEN) as u32, Some(&data))?;
        self.latest = Some((slot, seq));
        Ok(())
    }
}
