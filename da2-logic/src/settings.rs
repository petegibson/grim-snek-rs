//! Profiles and their persistent storage format.
//!
//! A profile bundles a DPI stage list, a button map and its lighting. Its
//! original 24-byte encoding ([`Profile::encode`]) and the later extension
//! ([`Profile::encode_ext`]: lighting effect and zones, DPI shift, Y CPI) are
//! used both in flash and in the host protocol (`crate::ctl`,
//! `docs/host-protocol.md`).
//!
//! Flash layout: a ring of [`STORE_PAGES`] 256-byte pages. Each save writes
//! the next page with an increasing sequence number; at boot the valid page
//! with the highest sequence number wins. A torn write fails its CRC and the
//! previous page is used instead.

use crate::buttons::{Function, DEFAULT_MAP, NUM_INPUTS, PROFILE_INPUT};
use crate::buttons::{SIDE_BACK_INPUT, SIDE_FORWARD_INPUT};
use crate::detent::{WheelConfig, CONFIG_LEN as WHEEL_LEN};
use crate::dpi::Rgb;
use crate::idle::{IdleConfig, CONFIG_LEN as IDLE_LEN};
use crate::input::{InputConfig, CONFIG_LEN as INPUT_LEN, CONFIG_V1_LEN as INPUT_V1_LEN};
use crate::lighting::{Indicators, ProfileLighting, INDICATORS_LEN, NUM_ZONES, PROFILE_LIGHTING_LEN};
use crate::orient::{SensorConfig, CONFIG_LEN as SENSOR_LEN};
use crate::paw3399::{CPI_MAX, CPI_MIN, CPI_STEP};

pub const NUM_PROFILES: usize = 3;
pub const MAX_STAGES: usize = 5;
/// Encoded size of one profile.
pub const PROFILE_LEN: usize = 24;
/// Encoded size of format version 1 settings: active profile + profiles.
const SETTINGS_V1_LEN: usize = 1 + NUM_PROFILES * PROFILE_LEN;
/// Encoded size of format version 2 settings: version 1 + wheel configuration.
const SETTINGS_V2_LEN: usize = SETTINGS_V1_LEN + WHEEL_LEN;
/// Encoded size of format version 3 settings: version 2 + LED idle.
const SETTINGS_V3_LEN: usize = SETTINGS_V2_LEN + IDLE_LEN;
/// Encoded size of a profile extension before the LED phases (protocol
/// < 8, settings format < 6).
pub const PROFILE_EXT_V1_LEN: usize = PROFILE_LIGHTING_LEN + 2 + 2 * MAX_STAGES;
/// Encoded size of one profile extension.
pub const PROFILE_EXT_LEN: usize = PROFILE_EXT_V1_LEN + NUM_ZONES;
/// Encoded size of format version 4 settings: version 3 + profile
/// extensions, indicators, sensor orientation and input timing.
const SETTINGS_V4_LEN: usize = SETTINGS_V3_LEN
    + NUM_PROFILES * PROFILE_EXT_V1_LEN
    + INDICATORS_LEN
    + SENSOR_LEN
    + INPUT_V1_LEN;
/// Encoded size of format version 5 settings: version 4 + the input flags byte.
const SETTINGS_V5_LEN: usize = SETTINGS_V4_LEN - INPUT_V1_LEN + INPUT_LEN;
/// Encoded size of [`Settings`]: version 5 with the LED phases in the
/// profile extensions.
pub const SETTINGS_LEN: usize = SETTINGS_V5_LEN + NUM_PROFILES * NUM_ZONES;

/// Flash page size (UM11071: 256-byte page erase / program).
pub const PAGE_LEN: usize = 256;
/// Pages in the storage ring.
pub const STORE_PAGES: usize = 32;
const MAGIC: &[u8; 4] = b"GSNK";
/// Version 2 added the wheel configuration, version 3 the LED idle
/// configuration, version 4 the profile extensions, indicators, sensor
/// orientation and input timing, version 5 the input flags, version 6 the
/// LED phases; older pages still load, with the defaults for what they lack.
const FORMAT_VERSION: u8 = 6;
/// magic + version + seq
const HEADER_LEN: usize = 4 + 1 + 4;
// Settings and their CRC fit in one page.
const _: () = assert!(HEADER_LEN + SETTINGS_LEN + 4 <= PAGE_LEN);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Profile {
    /// Base LED colour, also flashed when the profile is selected.
    pub colour: Rgb,
    /// LED brightness 0..=255 (scales `colour`).
    pub brightness: u8,
    /// Number of DPI stages in use, 1..=MAX_STAGES.
    pub stage_count: u8,
    /// Current DPI stage, < stage_count.
    pub stage: u8,
    pub cpi: [u16; MAX_STAGES],
    pub buttons: [Function; NUM_INPUTS],
    /// Effect and per-LED colours (extension).
    pub lighting: ProfileLighting,
    /// CPI while a DPI-shift button is held (extension).
    pub shift_cpi: u16,
    /// Y CPI per stage; 0 = same as `cpi` (extension).
    pub cpi_y: [u16; MAX_STAGES],
}

fn valid_cpi(c: u16) -> bool {
    (CPI_MIN..=CPI_MAX).contains(&c) && c.is_multiple_of(CPI_STEP)
}

impl Profile {
    pub fn current_cpi(&self) -> u16 {
        self.cpi[self.stage as usize]
    }

    /// X and Y CPI of the current stage.
    pub fn current_cpi_xy(&self) -> (u16, u16) {
        let x = self.current_cpi();
        match self.cpi_y[self.stage as usize] {
            0 => (x, x),
            y => (x, y),
        }
    }

    /// A profile with the given base settings and default extension.
    fn with_defaults(colour: Rgb, cpi: [u16; MAX_STAGES], buttons: [Function; NUM_INPUTS]) -> Self {
        Profile {
            colour,
            brightness: 64,
            stage_count: 4,
            stage: 1,
            cpi,
            buttons,
            lighting: ProfileLighting::uniform(colour),
            shift_cpi: 400,
            cpi_y: [0; MAX_STAGES],
        }
    }

    /// Next stage, stopping at the top. True if it changed.
    pub fn stage_up(&mut self) -> bool {
        if self.stage + 1 < self.stage_count {
            self.stage += 1;
            true
        } else {
            false
        }
    }

    /// Previous stage, stopping at the bottom. True if it changed.
    pub fn stage_down(&mut self) -> bool {
        if self.stage > 0 {
            self.stage -= 1;
            true
        } else {
            false
        }
    }

    /// True if any button records macros (this is the "macro profile").
    pub fn has_macro(&self) -> bool {
        self.buttons.contains(&Function::MacroRecord)
    }

    pub fn is_valid(&self) -> bool {
        let n = self.stage_count as usize;
        (1..=MAX_STAGES).contains(&n)
            && self.stage < self.stage_count
            && self.cpi[..n].iter().all(|&c| valid_cpi(c))
            && self.cpi_y[..n].iter().all(|&c| c == 0 || valid_cpi(c))
            && valid_cpi(self.shift_cpi)
            && self.buttons[PROFILE_INPUT] == Function::Profile
    }

    pub fn encode(&self) -> [u8; PROFILE_LEN] {
        let mut b = [0u8; PROFILE_LEN];
        b[0] = self.colour.r;
        b[1] = self.colour.g;
        b[2] = self.colour.b;
        b[3] = self.brightness;
        b[4] = self.stage_count;
        b[5] = self.stage;
        for (i, c) in self.cpi.iter().enumerate() {
            b[6 + 2 * i..8 + 2 * i].copy_from_slice(&c.to_le_bytes());
        }
        for (i, f) in self.buttons.iter().enumerate() {
            b[16 + i] = f.code();
        }
        b
    }

    /// `self` with the base settings from `b` ([`Profile::encode`]),
    /// keeping the extension; `None` if invalid.
    pub fn with_base(&self, b: &[u8]) -> Option<Self> {
        if b.len() != PROFILE_LEN {
            return None;
        }
        let mut cpi = [0u16; MAX_STAGES];
        for (i, c) in cpi.iter_mut().enumerate() {
            *c = u16::from_le_bytes([b[6 + 2 * i], b[7 + 2 * i]]);
        }
        let mut buttons = [Function::None; NUM_INPUTS];
        for (i, f) in buttons.iter_mut().enumerate() {
            *f = Function::from_code(b[16 + i])?;
        }
        let p = Profile {
            colour: Rgb::new(b[0], b[1], b[2]),
            brightness: b[3],
            stage_count: b[4],
            stage: b[5],
            cpi,
            buttons,
            ..*self
        };
        p.is_valid().then_some(p)
    }

    /// Extension: `[lighting (13), shift_cpi (u16), 5 × Y CPI (u16; 0 = as X),
    /// 3 × LED phase]`.
    pub fn encode_ext(&self) -> [u8; PROFILE_EXT_LEN] {
        let mut b = [0u8; PROFILE_EXT_LEN];
        b[..PROFILE_LIGHTING_LEN].copy_from_slice(&self.lighting.encode());
        let o = PROFILE_LIGHTING_LEN;
        b[o..o + 2].copy_from_slice(&self.shift_cpi.to_le_bytes());
        for (i, c) in self.cpi_y.iter().enumerate() {
            b[o + 2 + 2 * i..o + 4 + 2 * i].copy_from_slice(&c.to_le_bytes());
        }
        b[PROFILE_EXT_V1_LEN..].copy_from_slice(&self.lighting.phase);
        b
    }

    /// `self` with the extension from `b`; `None` if invalid. The shorter
    /// extension without the LED phases keeps the current ones.
    pub fn with_ext(&self, b: &[u8]) -> Option<Self> {
        if b.len() != PROFILE_EXT_LEN && b.len() != PROFILE_EXT_V1_LEN {
            return None;
        }
        let o = PROFILE_LIGHTING_LEN;
        let mut cpi_y = [0u16; MAX_STAGES];
        for (i, c) in cpi_y.iter_mut().enumerate() {
            *c = u16::from_le_bytes([b[o + 2 + 2 * i], b[o + 3 + 2 * i]]);
        }
        let mut lighting = ProfileLighting::decode(&b[..o])?;
        lighting.phase = match b.get(PROFILE_EXT_V1_LEN..) {
            Some(p) if !p.is_empty() => [p[0], p[1], p[2]],
            _ => self.lighting.phase,
        };
        let p = Profile {
            lighting,
            shift_cpi: u16::from_le_bytes([b[o], b[o + 1]]),
            cpi_y,
            ..*self
        };
        p.is_valid().then_some(p)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    pub active: u8,
    pub profiles: [Profile; NUM_PROFILES],
    /// Scroll-wheel encoder geometry; device-wide, not per profile.
    pub wheel: WheelConfig,
    /// LED idle timeout; device-wide.
    pub idle: IdleConfig,
    pub indicators: Indicators,
    /// Sensor orientation and rotation; device-wide.
    pub sensor: SensorConfig,
    /// Report rate and debounce; device-wide.
    pub input: InputConfig,
}

impl Default for Settings {
    fn default() -> Self {
        let mut macro_buttons = DEFAULT_MAP;
        macro_buttons[SIDE_BACK_INPUT] = Function::MacroRecord;
        macro_buttons[SIDE_FORWARD_INPUT] = Function::MacroToggle;
        Settings {
            active: 0,
            profiles: [
                // 1: desktop
                Profile::with_defaults(
                    Rgb::new(0, 255, 0),
                    [800, 1600, 3200, 6400, 6400],
                    DEFAULT_MAP,
                ),
                // 2: gaming (lower stages)
                Profile::with_defaults(
                    Rgb::new(255, 0, 0),
                    [400, 800, 1600, 3200, 3200],
                    DEFAULT_MAP,
                ),
                // 3: macro (rear side = record, front side = pause/resume)
                Profile::with_defaults(
                    Rgb::new(255, 96, 0),
                    [800, 1600, 3200, 6400, 6400],
                    macro_buttons,
                ),
            ],
            wheel: WheelConfig::default(),
            idle: IdleConfig::default(),
            indicators: Indicators::default(),
            sensor: SensorConfig::default(),
            input: InputConfig::default(),
        }
    }
}

impl Settings {
    pub fn profile(&self) -> &Profile {
        &self.profiles[self.active as usize]
    }

    pub fn profile_mut(&mut self) -> &mut Profile {
        &mut self.profiles[self.active as usize]
    }

    /// Selects the next profile (wrapping).
    pub fn next_profile(&mut self) {
        self.active = (self.active + 1) % NUM_PROFILES as u8;
    }

    pub fn encode(&self) -> [u8; SETTINGS_LEN] {
        let mut b = [0u8; SETTINGS_LEN];
        b[0] = self.active;
        for (i, p) in self.profiles.iter().enumerate() {
            b[1 + i * PROFILE_LEN..1 + (i + 1) * PROFILE_LEN].copy_from_slice(&p.encode());
        }
        b[SETTINGS_V1_LEN..SETTINGS_V2_LEN].copy_from_slice(&self.wheel.encode());
        b[SETTINGS_V2_LEN..SETTINGS_V3_LEN].copy_from_slice(&self.idle.encode());
        let mut o = SETTINGS_V3_LEN;
        for p in &self.profiles {
            b[o..o + PROFILE_EXT_LEN].copy_from_slice(&p.encode_ext());
            o += PROFILE_EXT_LEN;
        }
        b[o..o + INDICATORS_LEN].copy_from_slice(&self.indicators.encode());
        o += INDICATORS_LEN;
        b[o..o + SENSOR_LEN].copy_from_slice(&self.sensor.encode());
        o += SENSOR_LEN;
        b[o..o + INPUT_LEN].copy_from_slice(&self.input.encode());
        b
    }

    /// Decodes [`SETTINGS_LEN`] bytes, or the shorter encodings of format
    /// versions 1 to 5 (defaults for the missing parts).
    pub fn decode(b: &[u8]) -> Option<Self> {
        if !matches!(
            b.len(),
            SETTINGS_V1_LEN
                | SETTINGS_V2_LEN
                | SETTINGS_V3_LEN
                | SETTINGS_V4_LEN
                | SETTINGS_V5_LEN
                | SETTINGS_LEN
        ) {
            return None;
        }
        let wheel = match b.get(SETTINGS_V1_LEN..SETTINGS_V2_LEN) {
            Some(w) => WheelConfig::decode(w)?,
            None => WheelConfig::default(),
        };
        let idle = match b.get(SETTINGS_V2_LEN..SETTINGS_V3_LEN) {
            Some(i) => IdleConfig::decode(i)?,
            None => IdleConfig::default(),
        };
        if b[0] as usize >= NUM_PROFILES {
            return None;
        }
        let mut s = Settings::default();
        for (i, p) in s.profiles.iter_mut().enumerate() {
            let base = &b[1 + i * PROFILE_LEN..1 + (i + 1) * PROFILE_LEN];
            // Older formats: the default lighting follows the stored colour.
            let mut d = *p;
            d.lighting = ProfileLighting::uniform(Rgb::new(base[0], base[1], base[2]));
            *p = d.with_base(base)?;
        }
        if b.len() >= SETTINGS_V4_LEN {
            let ext_len = if b.len() == SETTINGS_LEN {
                PROFILE_EXT_LEN
            } else {
                PROFILE_EXT_V1_LEN
            };
            let mut o = SETTINGS_V3_LEN;
            for p in s.profiles.iter_mut() {
                *p = p.with_ext(&b[o..o + ext_len])?;
                o += ext_len;
            }
            s.indicators = Indicators::decode(&b[o..o + INDICATORS_LEN])?;
            o += INDICATORS_LEN;
            s.sensor = SensorConfig::decode(&b[o..o + SENSOR_LEN])?;
            o += SENSOR_LEN;
            s.input = InputConfig::decode(&b[o..])?;
        }
        Some(Settings {
            active: b[0],
            wheel,
            idle,
            ..s
        })
    }
}

/// Encodes one storage page.
pub fn encode_page(seq: u32, s: &Settings) -> [u8; PAGE_LEN] {
    let mut page = [0xffu8; PAGE_LEN];
    page[..4].copy_from_slice(MAGIC);
    page[4] = FORMAT_VERSION;
    page[5..9].copy_from_slice(&seq.to_le_bytes());
    let end = HEADER_LEN + SETTINGS_LEN;
    page[HEADER_LEN..end].copy_from_slice(&s.encode());
    let crc = crc32(&page[..end]);
    page[end..end + 4].copy_from_slice(&crc.to_le_bytes());
    page
}

/// Decodes one storage page: `(seq, settings)` if intact and valid.
pub fn decode_page(page: &[u8]) -> Option<(u32, Settings)> {
    let len = match page.get(4)? {
        1 => SETTINGS_V1_LEN,
        2 => SETTINGS_V2_LEN,
        3 => SETTINGS_V3_LEN,
        4 => SETTINGS_V4_LEN,
        5 => SETTINGS_V5_LEN,
        &FORMAT_VERSION => SETTINGS_LEN,
        _ => return None,
    };
    let end = HEADER_LEN + len;
    if page.len() < end + 4 || &page[..4] != MAGIC {
        return None;
    }
    let crc = u32::from_le_bytes(page[end..end + 4].try_into().ok()?);
    if crc != crc32(&page[..end]) {
        return None;
    }
    let seq = u32::from_le_bytes(page[5..9].try_into().ok()?);
    Some((seq, Settings::decode(&page[HEADER_LEN..end])?))
}

/// Newest valid page in the ring: `(page index, seq, settings)`.
pub fn latest<'a>(pages: impl Iterator<Item = &'a [u8]>) -> Option<(usize, u32, Settings)> {
    pages
        .enumerate()
        .filter_map(|(i, p)| decode_page(p).map(|(seq, s)| (i, seq, s)))
        .max_by_key(|&(_, seq, _)| seq)
}

/// Ring position for the next save, given the newest page (if any).
pub fn next_slot(latest: Option<(usize, u32)>) -> (usize, u32) {
    match latest {
        Some((i, seq)) => ((i + 1) % STORE_PAGES, seq.wrapping_add(1)),
        None => (0, 1),
    }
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
    fn defaults_are_valid_and_round_trip() {
        let s = Settings::default();
        assert!(s.profiles.iter().all(Profile::is_valid));
        assert_eq!(Settings::decode(&s.encode()), Some(s));
        assert!(!s.profiles[0].has_macro());
        assert!(s.profiles[2].has_macro());
    }

    #[test]
    fn invalid_profiles_are_rejected() {
        let p = Settings::default().profiles[0];
        let mut b = p.encode();
        b[4] = 0; // no stages
        assert_eq!(p.with_base(&b), None);
        let mut b = p.encode();
        b[5] = 4; // stage beyond count
        assert_eq!(p.with_base(&b), None);
        let mut b = p.encode();
        b[6..8].copy_from_slice(&825u16.to_le_bytes()); // not a multiple of 50
        assert_eq!(p.with_base(&b), None);
        let mut b = p.encode();
        b[16 + PROFILE_INPUT] = Function::Hid(1).code(); // profile button remapped
        assert_eq!(p.with_base(&b), None);
        let mut b = p.encode();
        b[16] = 0x99; // unknown function
        assert_eq!(p.with_base(&b), None);
    }

    #[test]
    fn extension_round_trips_and_is_validated() {
        use crate::lighting::Effect;
        let mut p = Settings::default().profiles[0];
        p.lighting.per_zone = true;
        p.lighting.effect = Effect::Breathe;
        p.shift_cpi = 250;
        p.cpi_y = [400, 0, 1600, 0, 0];
        let base = Settings::default().profiles[0];
        assert_eq!(base.with_ext(&p.encode_ext()), Some(p));
        // The base encoding keeps the extension.
        assert_eq!(p.with_base(&base.encode()), Some(p));
        assert_eq!(p.current_cpi_xy(), (1600, 1600));
        p.stage = 0;
        assert_eq!(p.current_cpi_xy(), (800, 400));
        let mut b = p.encode_ext();
        b[13..15].copy_from_slice(&30u16.to_le_bytes()); // shift below 50
        assert_eq!(base.with_ext(&b), None);
        b = p.encode_ext();
        b[15..17].copy_from_slice(&825u16.to_le_bytes()); // Y not a step
        assert_eq!(base.with_ext(&b), None);
        // LED phases; the old, shorter extension keeps them.
        p.lighting.phase = [1, 2, 3];
        let b = p.encode_ext();
        assert_eq!(&b[PROFILE_EXT_V1_LEN..], &[1, 2, 3]);
        let mut z = p;
        z.lighting.phase = [0; 3];
        assert_eq!(z.with_ext(&b), Some(p));
        let mut q = p;
        q.shift_cpi = 400;
        assert_eq!(p.with_ext(&q.encode_ext()[..PROFILE_EXT_V1_LEN]), Some(q));
    }

    /// `s` in format 5 (profile extensions without the LED phases).
    fn encode_v5(s: &Settings) -> Vec<u8> {
        let b = s.encode();
        let mut v = b[..SETTINGS_V3_LEN].to_vec();
        for i in 0..NUM_PROFILES {
            let o = SETTINGS_V3_LEN + i * PROFILE_EXT_LEN;
            v.extend_from_slice(&b[o..o + PROFILE_EXT_V1_LEN]);
        }
        v.extend_from_slice(&b[SETTINGS_V3_LEN + NUM_PROFILES * PROFILE_EXT_LEN..]);
        assert_eq!(v.len(), SETTINGS_V5_LEN);
        v
    }

    fn page(version: u8, body: &[u8]) -> [u8; PAGE_LEN] {
        let end = HEADER_LEN + body.len();
        let mut page = [0xffu8; PAGE_LEN];
        page[..4].copy_from_slice(MAGIC);
        page[4] = version;
        page[5..9].copy_from_slice(&4u32.to_le_bytes());
        page[HEADER_LEN..end].copy_from_slice(body);
        let crc = crc32(&page[..end]);
        page[end..end + 4].copy_from_slice(&crc.to_le_bytes());
        page
    }

    #[test]
    fn version_4_pages_load_without_input_flags() {
        let mut s = Settings::default();
        s.input.press_ms = 7;
        assert_eq!(decode_page(&page(4, &encode_v5(&s)[..SETTINGS_V4_LEN])), Some((4, s)));
    }

    #[test]
    fn version_5_pages_load_without_led_phases() {
        let mut s = Settings::default();
        s.input.mech_eager = true;
        s.profiles[1].lighting.effect = crate::lighting::Effect::Fade;
        let v5 = encode_v5(&s);
        assert_eq!(decode_page(&page(5, &v5)), Some((4, s)));
        s.profiles[1].lighting.phase = [0, 10, 20];
        let (_, loaded) = decode_page(&page(5, &encode_v5(&s))).unwrap();
        assert_eq!(loaded.profiles[1].lighting.phase, [0; 3]);
    }

    #[test]
    fn format_6_round_trips_everything() {
        let mut s = Settings::default();
        s.input.mech_eager = true;
        s.profiles[0].lighting.phase = [0, 64, 128];
        s.profiles[1].shift_cpi = 300;
        s.profiles[2].cpi_y[1] = 800;
        s.indicators.dpi = false;
        s.sensor.rotation_deg = -12;
        s.input.poll_ms = 4;
        assert_eq!(decode_page(&encode_page(9, &s)), Some((9, s)));
    }

    #[test]
    fn version_3_pages_load_with_default_extensions() {
        let mut s = Settings::default();
        s.profiles[0].colour = Rgb::new(1, 2, 3);
        s.idle.timeout_s = 99;
        let end = HEADER_LEN + SETTINGS_V3_LEN;
        let mut page = [0xffu8; PAGE_LEN];
        page[..4].copy_from_slice(MAGIC);
        page[4] = 3;
        page[5..9].copy_from_slice(&4u32.to_le_bytes());
        page[HEADER_LEN..end].copy_from_slice(&s.encode()[..SETTINGS_V3_LEN]);
        let crc = crc32(&page[..end]);
        page[end..end + 4].copy_from_slice(&crc.to_le_bytes());
        let (_, loaded) = decode_page(&page).unwrap();
        assert_eq!(loaded.idle.timeout_s, 99);
        assert_eq!(loaded.profiles[0].lighting, ProfileLighting::uniform(Rgb::new(1, 2, 3)));
        assert_eq!(loaded.input, InputConfig::default());
    }

    #[test]
    fn stages_clamp() {
        let mut p = Settings::default().profiles[0];
        p.stage = 0;
        assert!(!p.stage_down());
        assert!(p.stage_up() && p.stage_up() && p.stage_up());
        assert!(!p.stage_up());
        assert_eq!(p.current_cpi(), 6400);
    }

    #[test]
    fn crc_matches_standard() {
        assert_eq!(crc32(b"123456789"), 0xcbf4_3926);
    }

    #[test]
    fn ring_picks_newest_intact_page() {
        let mut a = Settings::default();
        let mut pages = [[0xffu8; PAGE_LEN]; 4];
        pages[0] = encode_page(7, &a);
        a.active = 2;
        pages[1] = encode_page(8, &a);
        a.active = 1;
        pages[2] = encode_page(9, &a);
        pages[2][20] ^= 1; // torn write
        let (i, seq, s) = latest(pages.iter().map(|p| &p[..])).unwrap();
        assert_eq!((i, seq, s.active), (1, 8, 2));
        assert_eq!(next_slot(Some((i, seq))), (2, 9));
        assert_eq!(next_slot(Some((STORE_PAGES - 1, 3))), (0, 4));
        assert_eq!(next_slot(None), (0, 1));
        let blank = [[0xffu8; PAGE_LEN]; 2];
        assert!(latest(blank.iter().map(|p| &p[..])).is_none());
    }

    #[test]
    fn wheel_config_round_trips_and_is_validated() {
        let s = Settings {
            wheel: WheelConfig {
                per_detent: 4,
                detents: 18,
                rest_state: 0b11,
                invert: false,
            },
            ..Settings::default()
        };
        assert_eq!(decode_page(&encode_page(5, &s)), Some((5, s)));
        let mut b = s.encode();
        b[SETTINGS_V1_LEN] = 3; // 3 transitions per detent
        assert_eq!(Settings::decode(&b), None);
    }

    #[test]
    fn version_1_pages_load_with_the_default_wheel() {
        let mut s = Settings {
            active: 2,
            ..Settings::default()
        };
        s.wheel.invert = false;
        // A page as written by format version 1 (no wheel section).
        let end = HEADER_LEN + SETTINGS_V1_LEN;
        let mut page = [0xffu8; PAGE_LEN];
        page[..4].copy_from_slice(MAGIC);
        page[4] = 1;
        page[5..9].copy_from_slice(&3u32.to_le_bytes());
        page[HEADER_LEN..end].copy_from_slice(&s.encode()[..SETTINGS_V1_LEN]);
        let crc = crc32(&page[..end]);
        page[end..end + 4].copy_from_slice(&crc.to_le_bytes());
        let (seq, loaded) = decode_page(&page).unwrap();
        assert_eq!((seq, loaded.active), (3, 2));
        assert_eq!(loaded.wheel, WheelConfig::default());
        // Unknown versions are ignored.
        page[4] = 9;
        assert_eq!(decode_page(&page), None);
    }

    #[test]
    fn version_2_pages_load_with_the_default_idle_timeout() {
        let mut s = Settings::default();
        s.wheel.detents = 18;
        let end = HEADER_LEN + SETTINGS_V2_LEN;
        let mut page = [0xffu8; PAGE_LEN];
        page[..4].copy_from_slice(MAGIC);
        page[4] = 2;
        page[5..9].copy_from_slice(&4u32.to_le_bytes());
        page[HEADER_LEN..end].copy_from_slice(&s.encode()[..SETTINGS_V2_LEN]);
        let crc = crc32(&page[..end]);
        page[end..end + 4].copy_from_slice(&crc.to_le_bytes());
        let (_, loaded) = decode_page(&page).unwrap();
        assert_eq!(loaded.wheel.detents, 18);
        assert_eq!(loaded.idle, IdleConfig::default());
    }

    #[test]
    fn idle_config_round_trips() {
        let s = Settings {
            idle: IdleConfig {
                timeout_s: 0,
                wake_mm: 12,
                brightness: 9,
            },
            ..Settings::default()
        };
        assert_eq!(decode_page(&encode_page(6, &s)), Some((6, s)));
    }
}
