//! App package format: a 256-byte header page at [`APP_START`] holding the
//! magic `GRIMAPP1`, the app length and its CRC-32, followed by the app at
//! [`VECTOR_START`]. The bootloader checks it before starting the app;
//! `xtask pack` builds it.

use crate::{APP_END, APP_START, FLASH_END, VECTOR_START};

const MAGIC: &[u8; 8] = b"GRIMAPP1";
const RAM_START: u32 = 0x2000_0000;
const STACK_TOP: u32 = 0x2000_ffe0;
/// Header bytes used; the rest of the header page is 0xFF.
pub const HEADER_LEN: usize = 16;
/// Size of the header page.
pub const HEADER_PAGE: usize = (VECTOR_START - APP_START) as usize;

/// Checks the package length, application vectors and CRC before starting it.
pub fn valid(slot: &[u8]) -> bool {
    if slot.get(..8) != Some(MAGIC) {
        return false;
    }
    let Some(length) = word(slot, 8) else {
        return false;
    };
    if !(8..=FLASH_END - VECTOR_START).contains(&length) {
        return false;
    }
    let Some(app) = slot.get(HEADER_PAGE..HEADER_PAGE + length as usize) else {
        return false;
    };

    // Kept exactly as on the hardware-tested bootloader (not `vectors_ok`).
    let stack = word(app, 0).unwrap();
    let reset = word(app, 4).unwrap();
    (RAM_START + 8..=STACK_TOP).contains(&stack)
        && stack.is_multiple_of(8)
        && reset & 1 != 0
        && (VECTOR_START + 8..VECTOR_START + length).contains(&(reset & !1))
        && word(slot, 12) == Some(crc32(app))
}

fn vectors_ok(app: &[u8]) -> bool {
    let (Some(stack), Some(reset)) = (word(app, 0), word(app, 4)) else {
        return false;
    };
    (RAM_START + 8..=STACK_TOP).contains(&stack)
        && stack.is_multiple_of(8)
        && reset & 1 != 0
        && (VECTOR_START + 8..VECTOR_START + app.len() as u32).contains(&(reset & !1))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PackError {
    /// The app is shorter than its vectors or reaches past [`APP_END`].
    Length(usize),
    /// Bad initial stack pointer or reset vector.
    Vectors,
}

impl core::fmt::Display for PackError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            PackError::Length(n) => write!(
                f,
                "app is {n} bytes; it must be 8..={} bytes (0x{VECTOR_START:x}..0x{APP_END:x})",
                APP_END - VECTOR_START
            ),
            PackError::Vectors => f.write_str(
                "invalid stack pointer or reset vector (is the app linked at 0x8100?)",
            ),
        }
    }
}

/// The header for `app` (the flat image linked at [`VECTOR_START`]).
pub fn header(app: &[u8]) -> Result<[u8; HEADER_LEN], PackError> {
    if !(8..=(APP_END - VECTOR_START) as usize).contains(&app.len()) {
        return Err(PackError::Length(app.len()));
    }
    if !vectors_ok(app) {
        return Err(PackError::Vectors);
    }
    let mut h = [0u8; HEADER_LEN];
    h[..8].copy_from_slice(MAGIC);
    h[8..12].copy_from_slice(&(app.len() as u32).to_le_bytes());
    h[12..16].copy_from_slice(&crc32(app).to_le_bytes());
    Ok(h)
}

fn word(bytes: &[u8], offset: usize) -> Option<u32> {
    Some(u32::from_le_bytes(
        bytes.get(offset..offset + 4)?.try_into().ok()?,
    ))
}

/// Standard CRC-32 (IEEE, reflected).
pub fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = !0u32;
    for &byte in bytes {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            crc = (crc >> 1) ^ (0xedb8_8320 & 0u32.wrapping_sub(crc & 1));
        }
    }
    !crc
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standard_crc32() {
        assert_eq!(crc32(b"123456789"), 0xcbf4_3926);
    }

    #[test]
    fn rejects_bad_vectors_and_interrupted_updates() {
        let mut slot = [0xff; 512];
        slot[..8].copy_from_slice(MAGIC);
        slot[8..12].copy_from_slice(&256u32.to_le_bytes());
        slot[256..260].copy_from_slice(&STACK_TOP.to_le_bytes());
        slot[260..264].copy_from_slice(&(VECTOR_START + 9).to_le_bytes());
        slot[511] = 0xab;
        let crc = crc32(&slot[256..]);
        slot[12..16].copy_from_slice(&crc.to_le_bytes());
        assert!(valid(&slot));
        assert!(!valid(&slot[..511]));
        slot[511] = 0xff;
        assert!(!valid(&slot));
        slot[260..264].copy_from_slice(&0x301u32.to_le_bytes());
        let crc = crc32(&slot[256..]);
        slot[12..16].copy_from_slice(&crc.to_le_bytes());
        assert!(!valid(&slot));
    }

    fn app(len: usize) -> Vec<u8> {
        let mut a = vec![0xa5; len];
        a[..4].copy_from_slice(&STACK_TOP.to_le_bytes());
        a[4..8].copy_from_slice(&(VECTOR_START + 0x101).to_le_bytes());
        a
    }

    #[test]
    fn packed_images_pass_the_bootloader_check() {
        let a = app(1000);
        let mut slot = vec![0xff; HEADER_PAGE];
        slot[..HEADER_LEN].copy_from_slice(&header(&a).unwrap());
        slot.extend_from_slice(&a);
        assert!(valid(&slot));
    }

    #[test]
    fn packing_rejects_oversized_or_misplaced_apps() {
        let max = (APP_END - VECTOR_START) as usize;
        assert!(header(&app(max)).is_ok());
        assert_eq!(header(&app(max + 1)), Err(PackError::Length(max + 1)));
        let mut a = app(1000);
        a[4..8].copy_from_slice(&0x301u32.to_le_bytes()); // linked at 0
        assert_eq!(header(&a), Err(PackError::Vectors));
    }
}
