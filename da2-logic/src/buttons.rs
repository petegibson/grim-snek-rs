//! Mapping from physical button inputs to functions.
//!
//! Inputs are numbered in the order of [`crate::buttons::INPUT_NAMES`] (the
//! firmware samples the pins in that order). The map is data so that each
//! profile can remap buttons (`crate::settings`).

/// What a button does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Function {
    /// HID button 1..=5 (left, right, middle, back, forward).
    Hid(u8),
    DpiUp,
    DpiDown,
    /// Cycle to the next profile.
    Profile,
    /// Hold for the profile's DPI-shift CPI ("sniper" button).
    DpiShift,
    /// Hold to record a click macro; release to start looping it. A tap
    /// without clicks stops playback and clears the recording.
    MacroRecord,
    /// Pause / resume playback of the recorded macro.
    MacroToggle,
    None,
}

impl Function {
    /// Byte encoding used in stored settings and the host protocol.
    pub const fn code(self) -> u8 {
        match self {
            Function::None => 0x00,
            Function::Hid(n) => n,
            Function::DpiUp => 0x10,
            Function::DpiDown => 0x11,
            Function::Profile => 0x12,
            Function::DpiShift => 0x13,
            Function::MacroRecord => 0x20,
            Function::MacroToggle => 0x21,
        }
    }

    /// Inverse of [`Function::code`]; `None` for unknown codes.
    pub const fn from_code(code: u8) -> Option<Self> {
        Some(match code {
            0x00 => Function::None,
            n @ 1..=5 => Function::Hid(n),
            0x10 => Function::DpiUp,
            0x11 => Function::DpiDown,
            0x12 => Function::Profile,
            0x13 => Function::DpiShift,
            0x20 => Function::MacroRecord,
            0x21 => Function::MacroToggle,
            _ => return None,
        })
    }
}

/// Input index of the underside profile button (P0_7). It always cycles
/// profiles so a remapped profile can never lock the user in.
pub const PROFILE_INPUT: usize = 7;
/// Input index of the rear side button (P0_5).
pub const SIDE_BACK_INPUT: usize = 3;
/// Input index of the front side button (P0_6).
pub const SIDE_FORWARD_INPUT: usize = 4;

/// Every function code, for the host capabilities report.
pub const FUNCTION_CODES: [u8; 12] = [
    0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x10, 0x11, 0x12, 0x13, 0x20, 0x21,
];

/// Number of button inputs.
pub const NUM_INPUTS: usize = 8;

/// Pin names, index = input number. Order matters: it defines the bit order of
/// the sampled word.
pub const INPUT_NAMES: [&str; NUM_INPUTS] = [
    "P0_29", "P0_30", "P0_8", "P0_5", "P0_6", "P0_19", "P0_18", "P0_7",
];

/// Default map.
///
/// All eight assignments were verified on hardware with a per-button LED test.
pub const DEFAULT_MAP: [Function; NUM_INPUTS] = [
    Function::Hid(1),  // P0_29 left (optical)
    Function::Hid(2),  // P0_30 right (optical)
    Function::Hid(3),  // P0_8 middle / wheel click
    Function::Hid(4),  // P0_5 side back (rear, nearest the user)
    Function::Hid(5),  // P0_6 side forward
    Function::DpiUp,   // P0_19
    Function::DpiDown, // P0_18
    Function::Profile, // P0_7
];

/// Actions resulting from newly pressed non-HID buttons.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Actions {
    pub dpi_up: bool,
    pub dpi_down: bool,
    pub profile: bool,
    pub macro_toggle: bool,
}

/// True while any input mapped to `f` is held.
pub fn held(map: &[Function; NUM_INPUTS], state: u16, f: Function) -> bool {
    map.iter()
        .enumerate()
        .any(|(i, m)| *m == f && state & (1 << i) != 0)
}

/// HID button byte (bit 0 = button 1) for the given debounced state word.
pub fn hid_buttons(map: &[Function; NUM_INPUTS], state: u16) -> u8 {
    let mut out = 0u8;
    for (i, f) in map.iter().enumerate() {
        if let Function::Hid(n @ 1..=8) = *f {
            if state & (1 << i) != 0 {
                out |= 1 << (n - 1);
            }
        }
    }
    out
}

/// Actions for buttons that were *pressed* on this sample.
pub fn actions(map: &[Function; NUM_INPUTS], state: u16, changed: u16) -> Actions {
    let pressed = state & changed;
    let mut a = Actions::default();
    for (i, f) in map.iter().enumerate() {
        if pressed & (1 << i) == 0 {
            continue;
        }
        match f {
            Function::DpiUp => a.dpi_up = true,
            Function::DpiDown => a.dpi_down = true,
            Function::Profile => a.profile = true,
            Function::MacroToggle => a.macro_toggle = true,
            _ => {}
        }
    }
    a
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hid_bits_follow_map() {
        assert_eq!(hid_buttons(&DEFAULT_MAP, 0), 0);
        assert_eq!(hid_buttons(&DEFAULT_MAP, 0b1), 0b1);
        assert_eq!(hid_buttons(&DEFAULT_MAP, 0b10), 0b10);
        assert_eq!(hid_buttons(&DEFAULT_MAP, 0b1_1111), 0b1_1111);
        // DPI/profile buttons never show up as HID buttons
        assert_eq!(hid_buttons(&DEFAULT_MAP, 0b1110_0000), 0);
    }

    #[test]
    fn actions_only_on_press_edge() {
        let a = actions(&DEFAULT_MAP, 0b0010_0000, 0b0010_0000);
        assert_eq!(
            a,
            Actions {
                dpi_up: true,
                ..Default::default()
            }
        );
        // held, not newly pressed
        assert_eq!(actions(&DEFAULT_MAP, 0b0010_0000, 0), Actions::default());
        // released
        assert_eq!(actions(&DEFAULT_MAP, 0, 0b0100_0000), Actions::default());
        let a = actions(&DEFAULT_MAP, 0b1100_0000, 0b1100_0000);
        assert!(a.dpi_down && a.profile && !a.dpi_up);
    }

    #[test]
    fn function_codes_round_trip() {
        for code in 0..=255u8 {
            if let Some(f) = Function::from_code(code) {
                assert_eq!(f.code(), code);
            }
        }
        assert_eq!(Function::from_code(6), None);
        assert_eq!(Function::from_code(0x22), None);
        for code in FUNCTION_CODES {
            assert_eq!(Function::from_code(code).unwrap().code(), code);
        }
        let known = (0..=255u8).filter(|&c| Function::from_code(c).is_some()).count();
        assert_eq!(known, FUNCTION_CODES.len());
    }

    #[test]
    fn held_reports_mapped_input() {
        let mut map = DEFAULT_MAP;
        map[SIDE_BACK_INPUT] = Function::MacroRecord;
        assert!(held(&map, 1 << SIDE_BACK_INPUT, Function::MacroRecord));
        assert!(!held(&map, 1 << SIDE_FORWARD_INPUT, Function::MacroRecord));
    }
}
