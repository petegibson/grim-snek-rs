//! Flash image checks for the LPC51U68 boot ROM (UM11071 ch. 3/4).
//!
//! * **Vector checksum**: the ROM treats the image as valid only if the first
//!   eight 32-bit words (initial SP, reset vector, ... , word 7) sum to zero
//!   (mod 2^32). Word 7 (offset 0x1C) is a reserved Cortex-M vector and is
//!   patched post-link.
//! * **CRP word** at offset 0x2FC: certain patterns lock out SWD and/or ISP
//!   (UM11071 Table 6). Our image reserves this word as `0xFFFF_FFFF` via the
//!   linker script; [`check_crp`] refuses anything else.

/// Offset of the vector-table checksum word (word 7).
pub const CHECKSUM_OFFSET: usize = 0x1C;
/// Offset of the code read protection word.
pub const CRP_OFFSET: usize = 0x2FC;
/// Value our linker script places at [`CRP_OFFSET`].
pub const CRP_RESERVED_VALUE: u32 = 0xFFFF_FFFF;

/// Patterns that must never appear at [`CRP_OFFSET`].
pub const CRP_PATTERNS: [(u32, &str); 4] = [
    (0x1234_5678, "CRP1"),
    (0x8765_4321, "CRP2"),
    (0x4321_8765, "CRP3 (permanent lock-out)"),
    (0x4E69_7370, "NO_ISP"),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImageError {
    /// Image is shorter than the region being checked.
    TooShort { needed: usize, len: usize },
    /// A CRP / NO_ISP pattern is present at 0x2FC.
    CrpPattern { value: u32, name: &'static str },
    /// 0x2FC is not the reserved value (the linker reservation went wrong).
    CrpNotReserved { value: u32 },
    /// The vector checksum does not sum to zero.
    BadChecksum { sum: u32 },
}

impl core::fmt::Display for ImageError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::TooShort { needed, len } => {
                write!(f, "image is {len} bytes, need at least {needed}")
            }
            Self::CrpPattern { value, name } => write!(
                f,
                "flash word 0x2FC = {value:#010x} is the {name} pattern; refusing (would lock the chip)"
            ),
            Self::CrpNotReserved { value } => write!(
                f,
                "flash word 0x2FC = {value:#010x}, expected reserved {CRP_RESERVED_VALUE:#010x}"
            ),
            Self::BadChecksum { sum } => {
                write!(f, "vector checksum: words 0..7 sum to {sum:#010x}, expected 0")
            }
        }
    }
}

fn word(image: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes([
        image[offset],
        image[offset + 1],
        image[offset + 2],
        image[offset + 3],
    ])
}

/// Sum of words 0..=7 (should be 0 for a valid image).
pub fn vector_sum(image: &[u8]) -> Result<u32, ImageError> {
    if image.len() < 32 {
        return Err(ImageError::TooShort {
            needed: 32,
            len: image.len(),
        });
    }
    Ok((0..8).fold(0u32, |s, i| s.wrapping_add(word(image, 4 * i))))
}

/// Patch word 7 so that words 0..=7 sum to zero. Returns the value written.
pub fn patch_vector_checksum(image: &mut [u8]) -> Result<u32, ImageError> {
    if image.len() < 32 {
        return Err(ImageError::TooShort {
            needed: 32,
            len: image.len(),
        });
    }
    let partial = (0..7).fold(0u32, |s, i| s.wrapping_add(word(image, 4 * i)));
    let w7 = partial.wrapping_neg();
    image[CHECKSUM_OFFSET..CHECKSUM_OFFSET + 4].copy_from_slice(&w7.to_le_bytes());
    Ok(w7)
}

/// Check the CRP word: must exist, must not be a CRP/NO_ISP pattern, and
/// must be the reserved value.
pub fn check_crp(image: &[u8]) -> Result<(), ImageError> {
    if image.len() < CRP_OFFSET + 4 {
        return Err(ImageError::TooShort {
            needed: CRP_OFFSET + 4,
            len: image.len(),
        });
    }
    let value = word(image, CRP_OFFSET);
    if let Some(&(_, name)) = CRP_PATTERNS.iter().find(|(p, _)| *p == value) {
        return Err(ImageError::CrpPattern { value, name });
    }
    if value != CRP_RESERVED_VALUE {
        return Err(ImageError::CrpNotReserved { value });
    }
    Ok(())
}

/// Full check of a finished image.
pub fn verify(image: &[u8]) -> Result<(), ImageError> {
    let sum = vector_sum(image)?;
    if sum != 0 {
        return Err(ImageError::BadChecksum { sum });
    }
    check_crp(image)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn image_with(words: &[u32], len: usize, crp: u32) -> Vec<u8> {
        let mut v = vec![0xFFu8; len];
        for (i, w) in words.iter().enumerate() {
            v[4 * i..4 * i + 4].copy_from_slice(&w.to_le_bytes());
        }
        if len >= CRP_OFFSET + 4 {
            v[CRP_OFFSET..CRP_OFFSET + 4].copy_from_slice(&crp.to_le_bytes());
        }
        v
    }

    #[test]
    fn checksum_makes_sum_zero() {
        let mut img = image_with(
            &[
                0x2001_0000,
                0x0000_0301,
                0x0000_0401,
                0x0000_0403,
                0,
                0,
                0,
                0xDEAD_BEEF,
            ],
            0x400,
            CRP_RESERVED_VALUE,
        );
        let w7 = patch_vector_checksum(&mut img).unwrap();
        assert_eq!(vector_sum(&img).unwrap(), 0);
        let expected = 0u32
            .wrapping_sub(0x2001_0000)
            .wrapping_sub(0x301)
            .wrapping_sub(0x401)
            .wrapping_sub(0x403);
        assert_eq!(w7, expected);
        assert_eq!(&img[0x1C..0x20], &expected.to_le_bytes());
        assert_eq!(verify(&img), Ok(()));
    }

    #[test]
    fn checksum_wraps() {
        let mut img = image_with(&[u32::MAX; 7], 0x300, CRP_RESERVED_VALUE);
        patch_vector_checksum(&mut img).unwrap();
        assert_eq!(vector_sum(&img).unwrap(), 0);
        assert_eq!(word(&img, 0x1C), 7);
    }

    #[test]
    fn patch_is_idempotent() {
        let mut img = image_with(&[1, 2, 3, 4, 5, 6, 7, 8], 0x300, CRP_RESERVED_VALUE);
        let a = patch_vector_checksum(&mut img).unwrap();
        let b = patch_vector_checksum(&mut img).unwrap();
        assert_eq!(a, b);
    }

    #[test]
    fn too_short_for_checksum() {
        let mut img = vec![0u8; 31];
        assert!(matches!(
            patch_vector_checksum(&mut img),
            Err(ImageError::TooShort { .. })
        ));
    }

    #[test]
    fn crp_patterns_rejected() {
        for (p, name) in CRP_PATTERNS {
            let img = image_with(&[], 0x300, p);
            assert_eq!(
                check_crp(&img),
                Err(ImageError::CrpPattern { value: p, name })
            );
        }
    }

    #[test]
    fn crp_must_be_reserved_value() {
        let img = image_with(&[], 0x300, 0x0000_0000);
        assert_eq!(
            check_crp(&img),
            Err(ImageError::CrpNotReserved { value: 0 })
        );
        let img = image_with(&[], 0x300, CRP_RESERVED_VALUE);
        assert_eq!(check_crp(&img), Ok(()));
    }

    #[test]
    fn crp_word_must_exist() {
        let img = vec![0xFF; 0x2FE];
        assert!(matches!(check_crp(&img), Err(ImageError::TooShort { .. })));
    }

    #[test]
    fn unpatched_image_fails_verify() {
        let img = image_with(&[1, 0, 0, 0, 0, 0, 0, 0], 0x300, CRP_RESERVED_VALUE);
        assert_eq!(verify(&img), Err(ImageError::BadChecksum { sum: 1 }));
    }
}
