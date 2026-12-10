//! The flash page holding the sensor's power-up register script.
//!
//! The script is `(register, value)` byte pairs written to the sensor in
//! order (`crate::paw3399`). It is the user's own data, read from their
//! mouse's stock firmware (`just backup`, `just sensor-init`), so it is never
//! built into the firmware. The host uploads it through control report
//! `0x40` (`crate::ctl`) and the firmware stores it in this page format at
//! `grim_boot::SENSOR_PAGE`:
//!
//! | Offset | Size | Field |
//! |---|---|---|
//! | 0 | 4 | magic `GSSI` |
//! | 4 | 1 | format version (1) |
//! | 5 | 1 | pair count `n`, 1..=[`MAX_PAIRS`] |
//! | 6 | 2 | reserved (0) |
//! | 8 | 2n | the pairs |
//! | 8 + 2n | 4 | CRC-32 (IEEE) of bytes `0 .. 8 + 2n`, little-endian |
//!
//! The rest of the page is 0xFF. An erased or damaged page reads as "no
//! script": the firmware then runs without the sensor.

use crate::settings::crc32;

pub const PAGE_LEN: usize = 256;
const MAGIC: &[u8; 4] = b"GSSI";
const VERSION: u8 = 1;
const HEADER_LEN: usize = 8;
/// Largest script, in bytes (pairs × 2).
pub const MAX_BYTES: usize = 240;
pub const MAX_PAIRS: usize = MAX_BYTES / 2;

const _: () = assert!(HEADER_LEN + MAX_BYTES + 4 <= PAGE_LEN);

/// Encodes `script` (whole pairs, 1..=[`MAX_PAIRS`]) as a page.
pub fn encode(script: &[u8]) -> Option<[u8; PAGE_LEN]> {
    if script.is_empty() || script.len() > MAX_BYTES || !script.len().is_multiple_of(2) {
        return None;
    }
    let mut page = [0xFFu8; PAGE_LEN];
    page[..4].copy_from_slice(MAGIC);
    page[4] = VERSION;
    page[5] = (script.len() / 2) as u8;
    page[6..8].copy_from_slice(&[0, 0]);
    let end = HEADER_LEN + script.len();
    page[HEADER_LEN..end].copy_from_slice(script);
    let crc = crc32(&page[..end]);
    page[end..end + 4].copy_from_slice(&crc.to_le_bytes());
    Some(page)
}

/// The script stored in `page`, if the page is intact.
pub fn decode(page: &[u8]) -> Option<&[u8]> {
    if page.len() < HEADER_LEN || &page[..4] != MAGIC || page[4] != VERSION {
        return None;
    }
    let n = page[5] as usize;
    if n == 0 || n > MAX_PAIRS {
        return None;
    }
    let end = HEADER_LEN + 2 * n;
    let crc = u32::from_le_bytes(page.get(end..end + 4)?.try_into().ok()?);
    (crc == crc32(&page[..end])).then(|| &page[HEADER_LEN..end])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        let script = [0x7F, 0x00, 0x10, 0x20, 0x7F, 0x05];
        let page = encode(&script).unwrap();
        assert_eq!(decode(&page), Some(&script[..]));
        assert_eq!(page[5], 3);
        assert!(page[8 + 6 + 4..].iter().all(|&b| b == 0xFF));
        let max = [0x11; MAX_BYTES];
        assert_eq!(decode(&encode(&max).unwrap()), Some(&max[..]));
    }

    #[test]
    fn rejects_bad_scripts() {
        assert!(encode(&[]).is_none());
        assert!(encode(&[1, 2, 3]).is_none());
        assert!(encode(&[0; MAX_BYTES + 2]).is_none());
    }

    #[test]
    fn erased_or_damaged_pages_have_no_script() {
        assert_eq!(decode(&[0xFF; PAGE_LEN]), None);
        let mut page = encode(&[1, 2, 3, 4]).unwrap();
        page[9] ^= 1;
        assert_eq!(decode(&page), None);
        let mut page = encode(&[1, 2, 3, 4]).unwrap();
        page[4] = 2; // unknown version
        assert_eq!(decode(&page), None);
        assert_eq!(decode(&page[..4]), None);
    }
}
