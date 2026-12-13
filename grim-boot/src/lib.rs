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
//! `0x3DF00..0x40000` is the **persistent area**: data an app keeps across
//! updates (here the sensor script and settings). The bootloader's DFU
//! erases sectors 1–6 whole and the last sector page by page ([`erase`]),
//! so an app update or a mass erase never touches it; a DFU download
//! addressed to it still replaces it (backup / restore). An app is free
//! to leave it unused.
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

/// Start of the persistent area (kept by app updates and mass erase).
pub const PERSIST_START: u32 = SENSOR_PAGE;
/// Flash sector size.
pub const SECTOR_LEN: u32 = 32 * 1024;
/// Start of the last sector, which DFU erases page by page.
pub const PAGED_START: u32 = FLASH_END - SECTOR_LEN;

const _: () = assert!(SENSOR_PAGE + PAGE_LEN == SETTINGS_START);
const _: () = assert!(APP_START.is_multiple_of(SECTOR_LEN) && PERSIST_START > PAGED_START);

/// The bootloader's DFU memory map (DfuSe), in erase blocks: six 32 KiB
/// sectors, then the last sector as 256-byte pages, app part and persistent
/// area. `tests::mem_map_matches_layout` checks it against the constants.
pub const DFU_MEM_MAP: &str = "@Application Flash/0x00008000/06*032Kg,95*256Bg,33*256Bg";

/// A flash erase: inclusive sector or page numbers (ROM IAP commands 52 / 59).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Erase {
    Sectors(u32, u32),
    Pages(u32, u32),
}

/// The erase for the DFU erase block starting at `address` (a sector before
/// the last sector, a page in it), or `None` if that is not a block start
/// the bootloader may erase.
pub fn erase(address: u32) -> Option<Erase> {
    if (APP_START..PAGED_START).contains(&address) && address.is_multiple_of(SECTOR_LEN) {
        let s = address / SECTOR_LEN;
        Some(Erase::Sectors(s, s))
    } else if (PAGED_START..FLASH_END).contains(&address) && address.is_multiple_of(PAGE_LEN) {
        let p = address / PAGE_LEN;
        Some(Erase::Pages(p, p))
    } else {
        None
    }
}

/// Time one erase takes, sector or page (ms; 101 measured on the mouse).
pub const ERASE_MS: u32 = 101;
/// Worst-case DFU mass erase time (ms): every block before the persistent
/// area erased one by one (6 sectors, 95 pages: about 10 s).
pub const MASS_ERASE_MAX_MS: u32 =
    ERASE_MS * ((PAGED_START - APP_START) / SECTOR_LEN + (PERSIST_START - PAGED_START) / PAGE_LEN);

/// A DFU mass erase: every erase block from [`APP_START`] up to the
/// persistent area that is not blank already (`blank(address, len)`),
/// as runs of consecutive blocks, one [`Erase`] per run. Each erase takes
/// ~100 ms whatever its size, and an app rarely reaches the paged last
/// sector, so skipping blank blocks makes a mass erase take well under a
/// second instead of ~10 s.
pub fn mass_erase<E>(
    blank: impl Fn(u32, u32) -> bool,
    mut run: impl FnMut(Erase) -> Result<(), E>,
) -> Result<(), E> {
    let mut pending: Option<Erase> = None;
    let mut a = APP_START;
    while a < PERSIST_START {
        let (len, kind): (u32, fn(u32, u32) -> Erase) = if a < PAGED_START {
            (SECTOR_LEN, Erase::Sectors)
        } else {
            (PAGE_LEN, Erase::Pages)
        };
        let n = a / len;
        if !blank(a, len) {
            pending = match pending {
                Some(Erase::Sectors(f, l)) if a < PAGED_START && l + 1 == n => Some(Erase::Sectors(f, n)),
                Some(Erase::Pages(f, l)) if a >= PAGED_START && l + 1 == n => Some(Erase::Pages(f, n)),
                Some(p) => {
                    run(p)?;
                    Some(kind(n, n))
                }
                None => Some(kind(n, n)),
            };
        }
        a += len;
    }
    pending.map_or(Ok(()), run)
}

/// USB `bcdDevice` for a version, as Cargo's `CARGO_PKG_VERSION_MAJOR`,
/// `_MINOR` and `_PATCH` give it: BCD `0xJJMN` (the USB convention, as in
/// `bcdUSB` 0x0110 = 1.1.0), so 0.2.0 is `0x0020` and lsusb shows `0.20`.
/// Minor and patch above 9 show as 9.
pub const fn bcd_version(major: &str, minor: &str, patch: &str) -> u16 {
    const fn num(s: &str) -> u16 {
        let b = s.as_bytes();
        let (mut i, mut v) = (0, 0u16);
        while i < b.len() {
            v = v * 10 + (b[i] - b'0') as u16;
            i += 1;
        }
        v
    }
    const fn digit(v: u16) -> u16 {
        if v > 9 {
            9
        } else {
            v
        }
    }
    let major = num(major) % 100;
    ((major / 10) << 12) | ((major % 10) << 8) | (digit(num(minor)) << 4) | digit(num(patch))
}

/// Marks the bootloader's build text in its flash, for the app to report.
pub const BOOT_INFO_MAGIC: &[u8; 8] = b"GRIMBOOT";
/// Encoded size of [`boot_info`]: magic, length byte, text.
pub const BOOT_INFO_LEN: usize = 56;
const BOOT_INFO_TEXT: usize = BOOT_INFO_LEN - BOOT_INFO_MAGIC.len() - 1;

/// The bootloader's build record: [`BOOT_INFO_MAGIC`], the length of
/// `build` (cut to fit), then `build`, zero padded.
pub const fn boot_info(build: &str) -> [u8; BOOT_INFO_LEN] {
    let mut b = [0u8; BOOT_INFO_LEN];
    let mut i = 0;
    while i < BOOT_INFO_MAGIC.len() {
        b[i] = BOOT_INFO_MAGIC[i];
        i += 1;
    }
    let text = build.as_bytes();
    let n = if text.len() < BOOT_INFO_TEXT { text.len() } else { BOOT_INFO_TEXT };
    b[8] = n as u8;
    let mut j = 0;
    while j < n {
        b[9 + j] = text[j];
        j += 1;
    }
    b
}

/// Finds the bootloader's build text in its flash image (`None` for a
/// bootloader from before it had one).
pub fn find_boot_info(flash: &[u8]) -> Option<&str> {
    (0..flash.len().saturating_sub(BOOT_INFO_LEN))
        .step_by(4)
        .find(|&i| &flash[i..i + 8] == BOOT_INFO_MAGIC)
        .and_then(|i| {
            let n = usize::from(flash[i + 8]).min(BOOT_INFO_TEXT);
            core::str::from_utf8(&flash[i + 9..i + 9 + n]).ok()
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bcd_versions() {
        assert_eq!(bcd_version("0", "2", "0"), 0x0020);
        assert_eq!(bcd_version("1", "1", "0"), 0x0110);
        assert_eq!(bcd_version("12", "3", "4"), 0x1234);
        assert_eq!(bcd_version("1", "12", "0"), 0x0190);
    }

    #[test]
    fn boot_info_round_trip() {
        let mut flash = vec![0xFFu8; 4096];
        assert_eq!(find_boot_info(&flash), None);
        let info = boot_info("v0.2.0-3-g1a2b3c4-dirty");
        flash[1024..1024 + BOOT_INFO_LEN].copy_from_slice(&info);
        assert_eq!(find_boot_info(&flash), Some("v0.2.0-3-g1a2b3c4-dirty"));
        let long = "x".repeat(100);
        assert_eq!(boot_info(&long)[8] as usize, BOOT_INFO_TEXT);
    }

    /// (start, block size, count, attribute) per DfuSe segment.
    fn segments(map: &str) -> (u32, Vec<(u32, u32, char)>) {
        let mut parts = map.trim_start_matches('@').split('/');
        let _name = parts.next().unwrap();
        let start = u32::from_str_radix(parts.next().unwrap().trim_start_matches("0x"), 16).unwrap();
        let segs = parts
            .next()
            .unwrap()
            .split(',')
            .map(|s| {
                let (n, rest) = s.split_once('*').unwrap();
                let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
                let mut tail = rest[digits.len()..].chars();
                let unit = match tail.next().unwrap() {
                    'B' => 1,
                    'K' => 1024,
                    u => panic!("unit {u}"),
                };
                (n.parse().unwrap(), digits.parse::<u32>().unwrap() * unit, tail.next().unwrap())
            })
            .collect();
        (start, segs)
    }

    #[test]
    fn mem_map_matches_layout() {
        let (start, segs) = segments(DFU_MEM_MAP);
        assert_eq!(start, APP_START);
        let blocks: Vec<u32> = segs
            .iter()
            .flat_map(|&(n, size, attr)| {
                assert_eq!(attr, 'g'); // readable, erasable, writable
                (0..n).map(move |_| size)
            })
            .collect();
        let mut a = start;
        for size in blocks {
            assert!(erase(a).is_some(), "block at {a:#x}");
            a += size;
        }
        assert_eq!(a, FLASH_END);
        // The persistent area starts on a segment boundary.
        let app_blocks: u32 = segs.iter().take(2).map(|&(n, size, _)| n * size).sum();
        assert_eq!(APP_START + app_blocks, PERSIST_START);
    }

    #[test]
    fn erase_blocks_and_mass_erase_spare_the_persistent_area() {
        assert_eq!(erase(0x8000), Some(Erase::Sectors(1, 1)));
        assert_eq!(erase(0x30000), Some(Erase::Sectors(6, 6)));
        assert_eq!(erase(0x38000), Some(Erase::Pages(0x380, 0x380)));
        assert_eq!(erase(SETTINGS_START), Some(Erase::Pages(0x3E0, 0x3E0)));
        for bad in [0, 0x7F00, 0x8100, 0x38080, FLASH_END] {
            assert_eq!(erase(bad), None);
        }
        assert_eq!(0x3DE * PAGE_LEN + PAGE_LEN, PERSIST_START);
    }

    fn plan(used: &[(u32, u32)]) -> Vec<Erase> {
        let mut out = vec![];
        let blank = |a: u32, len: u32| !used.iter().any(|&(s, e)| s < a + len && a < e);
        mass_erase::<()>(blank, |e| {
            out.push(e);
            Ok(())
        })
        .unwrap();
        out
    }

    #[test]
    fn mass_erase_skips_blank_blocks_and_the_persistent_area() {
        // A 40 KiB app: sectors 1 and 2 only.
        assert_eq!(plan(&[(0x8000, 0x8000 + 40 * 1024)]), [Erase::Sectors(1, 2)]);
        // Everything used, persistent area included: all but the persistent area.
        assert_eq!(
            plan(&[(0x8000, FLASH_END)]),
            [Erase::Sectors(1, 6), Erase::Pages(0x380, 0x3DE)]
        );
        // Gaps split the runs.
        assert_eq!(
            plan(&[(0x8000, 0x8100), (0x20000, 0x20001), (0x38100, 0x38300)]),
            [Erase::Sectors(1, 1), Erase::Sectors(4, 4), Erase::Pages(0x381, 0x382)]
        );
        assert_eq!(plan(&[(PERSIST_START, FLASH_END)]), []);
        assert_eq!(MASS_ERASE_MAX_MS, 101 * (6 + 95));
    }
}
