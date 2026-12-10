//! HID mouse report descriptor and report serialisation.
//!
//! Written from the USB HID 1.11 specification and HID Usage Tables
//! (Generic Desktop page 0x01, Button page 0x09). Report protocol layout
//! (7 bytes, no report ID):
//!
//! | byte | content                                   |
//! |------|-------------------------------------------|
//! | 0    | buttons 1..5 in bits 0..4, bits 5..7 pad  |
//! | 1-2  | X, i16 little-endian, relative            |
//! | 3-4  | Y, i16 little-endian, relative            |
//! | 5    | wheel, i8, relative                       |
//! | 6    | AC Pan (horizontal wheel), i8, relative — always 0 for now |
//!
//! Boot protocol (if the host selects it with SET_PROTOCOL(0)) is the standard
//! 3-byte `[buttons, x: i8, y: i8]`; see [`MouseReport::to_boot_bytes`].

/// Report descriptor for [`MouseReport`].
#[rustfmt::skip]
pub const MOUSE_REPORT_DESCRIPTOR: &[u8] = &[
    0x05, 0x01,        // Usage Page (Generic Desktop)
    0x09, 0x02,        // Usage (Mouse)
    0xA1, 0x01,        // Collection (Application)
    0x09, 0x01,        //   Usage (Pointer)
    0xA1, 0x00,        //   Collection (Physical)
    0x05, 0x09,        //     Usage Page (Button)
    0x19, 0x01,        //     Usage Minimum (1)
    0x29, 0x05,        //     Usage Maximum (5)
    0x15, 0x00,        //     Logical Minimum (0)
    0x25, 0x01,        //     Logical Maximum (1)
    0x95, 0x05,        //     Report Count (5)
    0x75, 0x01,        //     Report Size (1)
    0x81, 0x02,        //     Input (Data, Var, Abs)
    0x95, 0x01,        //     Report Count (1)
    0x75, 0x03,        //     Report Size (3)
    0x81, 0x03,        //     Input (Const) - padding
    0x05, 0x01,        //     Usage Page (Generic Desktop)
    0x09, 0x30,        //     Usage (X)
    0x09, 0x31,        //     Usage (Y)
    0x16, 0x01, 0x80,  //     Logical Minimum (-32767)
    0x26, 0xFF, 0x7F,  //     Logical Maximum (32767)
    0x75, 0x10,        //     Report Size (16)
    0x95, 0x02,        //     Report Count (2)
    0x81, 0x06,        //     Input (Data, Var, Rel)
    0x09, 0x38,        //     Usage (Wheel)
    0x15, 0x81,        //     Logical Minimum (-127)
    0x25, 0x7F,        //     Logical Maximum (127)
    0x75, 0x08,        //     Report Size (8)
    0x95, 0x01,        //     Report Count (1)
    0x81, 0x06,        //     Input (Data, Var, Rel)
    0x05, 0x0C,        //     Usage Page (Consumer)
    0x0A, 0x38, 0x02,  //     Usage (AC Pan)
    0x95, 0x01,        //     Report Count (1)
    0x81, 0x06,        //     Input (Data, Var, Rel)
    0xC0,              //   End Collection
    0xC0,              // End Collection
];

/// Length of the report-protocol report in bytes.
pub const REPORT_LEN: usize = 7;
/// Length of the boot-protocol report in bytes.
pub const BOOT_REPORT_LEN: usize = 3;

/// One mouse report.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MouseReport {
    pub buttons: u8,
    pub x: i16,
    pub y: i16,
    pub wheel: i8,
    pub pan: i8,
}

impl MouseReport {
    pub fn to_bytes(&self) -> [u8; REPORT_LEN] {
        let x = self.x.max(-32767).to_le_bytes();
        let y = self.y.max(-32767).to_le_bytes();
        [
            self.buttons & 0x1F,
            x[0],
            x[1],
            y[0],
            y[1],
            self.wheel.max(-127) as u8,
            self.pan.max(-127) as u8,
        ]
    }

    /// Boot-protocol report. X/Y are clamped to i8; callers that care about
    /// not losing motion should only take ±127 out of their accumulator (see
    /// [`crate::motion::MotionAccumulator::take`]).
    pub fn to_boot_bytes(&self) -> [u8; BOOT_REPORT_LEN] {
        [
            self.buttons & 0x07,
            self.x.clamp(-127, 127) as i8 as u8,
            self.y.clamp(-127, 127) as i8 as u8,
        ]
    }

    /// True if the report carries no motion (buttons may be held).
    pub fn is_idle_motion(&self) -> bool {
        self.x == 0 && self.y == 0 && self.wheel == 0 && self.pan == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Minimal HID descriptor walker: sums report bits of Input items.
    fn input_bits(desc: &[u8]) -> usize {
        let (mut i, mut size, mut count, mut total) = (0, 0usize, 0usize, 0usize);
        let mut depth = 0i32;
        while i < desc.len() {
            let prefix = desc[i];
            let len = match prefix & 3 {
                3 => 4,
                n => n as usize,
            };
            let mut val = 0usize;
            for k in 0..len {
                val |= (desc[i + 1 + k] as usize) << (8 * k);
            }
            match prefix & 0xFC {
                0x74 => size = val,
                0x94 => count = val,
                0x80 => total += size * count,
                0xA0 => depth += 1,
                0xC0 => depth -= 1,
                _ => {}
            }
            i += 1 + len;
        }
        assert_eq!(depth, 0, "unbalanced collections");
        total
    }

    #[test]
    fn descriptor_matches_report_length() {
        assert_eq!(input_bits(MOUSE_REPORT_DESCRIPTOR), REPORT_LEN * 8);
    }

    #[test]
    fn serialises_little_endian() {
        let r = MouseReport {
            buttons: 0b10101,
            x: -2,
            y: 0x1234,
            wheel: -1,
            pan: 0,
        };
        assert_eq!(r.to_bytes(), [0b10101, 0xFE, 0xFF, 0x34, 0x12, 0xFF, 0x00]);
    }

    #[test]
    fn minus_32768_is_clamped_to_logical_minimum() {
        let r = MouseReport {
            x: i16::MIN,
            ..Default::default()
        };
        assert_eq!(
            i16::from_le_bytes([r.to_bytes()[1], r.to_bytes()[2]]),
            -32767
        );
    }

    #[test]
    fn boot_report_clamps() {
        let r = MouseReport {
            buttons: 0xFF,
            x: 300,
            y: -300,
            wheel: 1,
            pan: 0,
        };
        assert_eq!(r.to_boot_bytes(), [0x07, 127, (-127i8) as u8]);
    }
}
