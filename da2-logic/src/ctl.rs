//! Host control protocol: vendor-defined HID feature reports on a separate
//! HID interface (`docs/host-protocol.md`).
//!
//! Every report starts with its report ID. GET_REPORT reads, SET_REPORT
//! writes. A rejected SET (bad length or invalid values) changes nothing.
//! Report 0x05 is also sent unprompted on the interrupt IN endpoint.
//!
//! | ID          | Len | Dir     | Contents |
//! |-------------|-----|---------|----------|
//! | 0x01 info   | 7   | get     | protocol version, profiles, max stages, LEDs, firmware version (3) |
//! | 0x02 state  | 3   | get/set | active profile, its DPI stage, macro state (get only) |
//! | 0x03 cmd    | 1   | set     | 1 = save now, 2 = reload saved, 3 = restore defaults |
//! | 0x04 capabilities | 36 | get | features and ranges ([`capabilities`]) |
//! | 0x05 event  | 5   | get, input | why (state / settings changed), active profile, stage, macro state, DPI shift held |
//! | 0x06 build  | 32  | get     | firmware build, `git describe` text, NUL padded |
//! | 0x07 diagnostics | 26 | get/set | health and error counters ([`Diag`]); set clears the counters |
//! | 0x08 bootloader | 32 | get | bootloader build, `git describe` text, NUL padded (empty: too old to say) |
//! | 0x10..=0x12 | 24  | get/set | profile 0..=2 (`settings::Profile::encode`) |
//! | 0x18..=0x1A | 28  | get/set | profile 0..=2 extension (`settings::Profile::encode_ext`; a 25-byte set without the LED phases keeps them) |
//! | 0x20 led    | 15  | get/set | mode, effect, period (u16), timeout s, brightness, 3 × RGB |
//! | 0x21 led idle | 4 | get/set | idle timeout s (u16, 0 = never), wake distance mm, idle brightness (`crate::idle::IdleConfig`) |
//! | 0x22 indicators | 4 | get/set | DPI indicator, its duration (u16 ms), profile blink (`crate::lighting::Indicators`) |
//! | 0x32 sensor | 3   | get/set | orientation and screen-Y flags, rotation (i16 degrees) (`crate::orient::SensorConfig`) |
//! | 0x33 input  | 5   | get/set | report interval ms, optical lockout, press and release debounce ms, flags (`crate::input::InputConfig`) |
//! | 0x30 wheel  | 50  | get     | drains up to 8 wheel encoder events (`crate::wheel_log`) |
//! | 0x31 wheel config | 4 | get/set | transitions per detent, detents per turn, rest state, invert (`crate::detent::WheelConfig`) |
//! | 0x40 sensor init | 36 | get/set | upload / erase the sensor power-up script (`crate::sensor_page`); get = status |

use crate::buttons::{FUNCTION_CODES, NUM_INPUTS, PROFILE_INPUT};
use crate::detent::{WheelConfig, CONFIG_LEN as WHEEL_CONFIG_LEN};
use crate::dpi::Rgb;
use crate::idle::{IdleConfig, CONFIG_LEN as IDLE_CONFIG_LEN};
use crate::input::{InputConfig, CONFIG_LEN as INPUT_CONFIG_LEN, MAX_DEBOUNCE_MS, POLL_INTERVALS};
use crate::lighting::{Effect, HostLed, Indicators, EFFECTS_MASK, INDICATORS_LEN, NUM_ZONES};
use crate::macro_rec::State as MacroState;
use crate::orient::{SensorConfig, CONFIG_LEN as SENSOR_CONFIG_LEN, MAX_ROTATION};
use crate::paw3399::{CPI_MAX, CPI_MIN, CPI_STEP};
use crate::sensor_page::{MAX_BYTES as SENSOR_MAX_BYTES, MAX_PAIRS as SENSOR_MAX_PAIRS};
use crate::settings::{
    crc32, Settings, MAX_STAGES, NUM_PROFILES, PROFILE_EXT_LEN, PROFILE_EXT_V1_LEN, PROFILE_LEN,
};
use crate::wheel_log::{self, WheelLog};

/// 2: added the wheel configuration report. 3: added the sensor init report.
/// 4: added the LED idle report. 5: capabilities, events, profile
/// extensions, indicators, sensor orientation, input timing. 6: input
/// report flags byte (eager mechanical debounce), build and diagnostics
/// reports. 7: bootloader build report.
pub const PROTOCOL_VERSION: u8 = 8;
/// Largest report including its ID byte.
pub const MAX_REPORT: usize = 1 + wheel_log::REPORT_LEN;

pub mod id {
    pub const INFO: u8 = 0x01;
    pub const STATE: u8 = 0x02;
    pub const COMMAND: u8 = 0x03;
    pub const CAPABILITIES: u8 = 0x04;
    pub const EVENT: u8 = 0x05;
    pub const BUILD: u8 = 0x06;
    pub const DIAG: u8 = 0x07;
    pub const BOOTLOADER: u8 = 0x08;
    pub const PROFILE: u8 = 0x10;
    pub const PROFILE_EXT: u8 = 0x18;
    pub const LED: u8 = 0x20;
    pub const LED_IDLE: u8 = 0x21;
    pub const INDICATORS: u8 = 0x22;
    pub const SENSOR: u8 = 0x32;
    pub const INPUT: u8 = 0x33;
    pub const WHEEL_LOG: u8 = 0x30;
    pub const WHEEL_CONFIG: u8 = 0x31;
    pub const SENSOR_INIT: u8 = 0x40;
}

const INFO_LEN: usize = 7;
const STATE_LEN: usize = 3;
const SENSOR_INIT_LEN: usize = 36;
/// Script bytes per sensor init upload chunk.
pub const SENSOR_CHUNK: usize = 32;
const COMMAND_LEN: usize = 1;
const LED_LEN: usize = 15;
pub const CAPABILITIES_LEN: usize = 36;
pub const EVENT_LEN: usize = 5;
pub const BUILD_LEN: usize = 32;
pub const DIAG_LEN: usize = 26;

/// Feature bits of the capabilities report.
pub mod feature {
    pub const PROFILES: u32 = 1 << 0;
    pub const PROFILE_EXT: u32 = 1 << 1;
    pub const HOST_LED: u32 = 1 << 2;
    pub const LED_IDLE: u32 = 1 << 3;
    pub const INDICATORS: u32 = 1 << 4;
    pub const WHEEL_LOG: u32 = 1 << 5;
    pub const WHEEL_CONFIG: u32 = 1 << 6;
    pub const SENSOR: u32 = 1 << 7;
    pub const INPUT: u32 = 1 << 8;
    pub const SENSOR_INIT: u32 = 1 << 9;
    pub const EVENTS: u32 = 1 << 10;
    pub const SEPARATE_XY_CPI: u32 = 1 << 11;
    pub const MACROS: u32 = 1 << 12;
    /// Sensor report flag bit 3: Y CPI along the screen (protocol 5).
    pub const SCREEN_Y: u32 = 1 << 13;
    /// Build (0x06) and diagnostics (0x07) reports (protocol 6).
    pub const DIAGNOSTICS: u32 = 1 << 14;
    /// Input report flag bit 0: eager mechanical debounce (protocol 6).
    pub const EAGER_DEBOUNCE: u32 = 1 << 15;
    /// Bootloader build report 0x08 (protocol 7).
    pub const BOOTLOADER_INFO: u32 = 1 << 16;
    /// Per-LED effect phases in the profile extension and the fade
    /// effect (protocol 8).
    pub const LED_PHASE: u32 = 1 << 17;
    pub const ALL: u32 = (1 << 18) - 1;
}

/// Flags in byte 0 of the event report: why it was sent.
pub mod event {
    /// Active profile, DPI stage, macro state or DPI shift changed.
    pub const STATE: u8 = 1 << 0;
    /// A setting changed (on the mouse or by any host): re-read what you show.
    pub const SETTINGS: u8 = 1 << 1;
}

/// Report 0x04 body:
///
/// | Offset | Size | Field |
/// |---|---|---|
/// | 0 | 1 | protocol version |
/// | 1 | 4 | feature bits (u32, [`feature`]) |
/// | 5 | 1 | profiles |
/// | 6 | 1 | max DPI stages |
/// | 7 | 6 | CPI min, max, step (u16 each) |
/// | 13 | 1 | LED zones |
/// | 14 | 1 | LED effects (bit per effect code) |
/// | 15 | 1 | report intervals (bit n = 2^n ms) |
/// | 16 | 1 | max debounce ms |
/// | 17 | 2 | max rotation, degrees (u16) |
/// | 19 | 1 | button inputs |
/// | 20 | 1 | input that is always the profile button |
/// | 21 | 15 | supported button function codes, padded with 0xFF |
pub fn capabilities() -> [u8; CAPABILITIES_LEN] {
    let mut b = [0xFFu8; CAPABILITIES_LEN];
    b[0] = PROTOCOL_VERSION;
    b[1..5].copy_from_slice(&feature::ALL.to_le_bytes());
    b[5] = NUM_PROFILES as u8;
    b[6] = MAX_STAGES as u8;
    b[7..9].copy_from_slice(&CPI_MIN.to_le_bytes());
    b[9..11].copy_from_slice(&CPI_MAX.to_le_bytes());
    b[11..13].copy_from_slice(&CPI_STEP.to_le_bytes());
    b[13] = NUM_ZONES as u8;
    b[14] = EFFECTS_MASK;
    b[15] = POLL_INTERVALS.iter().fold(0, |m, &i| m | i);
    b[16] = MAX_DEBOUNCE_MS;
    b[17..19].copy_from_slice(&(MAX_ROTATION as u16).to_le_bytes());
    b[19] = NUM_INPUTS as u8;
    b[20] = PROFILE_INPUT as u8;
    b[21..21 + FUNCTION_CODES.len()].copy_from_slice(&FUNCTION_CODES);
    b
}

/// Report descriptor: vendor page 0xFF00, feature reports only.
#[rustfmt::skip]
pub const REPORT_DESCRIPTOR: &[u8] = &[
    0x06, 0x00, 0xFF,       // Usage Page (Vendor 0xFF00)
    0x09, 0x01,             // Usage (1)
    0xA1, 0x01,             // Collection (Application)
    0x15, 0x00,             //   Logical Minimum (0)
    0x26, 0xFF, 0x00,       //   Logical Maximum (255)
    0x75, 0x08,             //   Report Size (8)
    0x85, id::INFO, 0x95, INFO_LEN as u8, 0x09, 0x01, 0xB1, 0x02,
    0x85, id::STATE, 0x95, STATE_LEN as u8, 0x09, 0x02, 0xB1, 0x02,
    0x85, id::COMMAND, 0x95, COMMAND_LEN as u8, 0x09, 0x03, 0xB1, 0x02,
    0x85, id::PROFILE, 0x95, PROFILE_LEN as u8, 0x09, 0x10, 0xB1, 0x02,
    0x85, id::PROFILE + 1, 0x95, PROFILE_LEN as u8, 0x09, 0x11, 0xB1, 0x02,
    0x85, id::PROFILE + 2, 0x95, PROFILE_LEN as u8, 0x09, 0x12, 0xB1, 0x02,
    0x85, id::CAPABILITIES, 0x95, CAPABILITIES_LEN as u8, 0x09, 0x04, 0xB1, 0x02,
    0x85, id::EVENT, 0x95, EVENT_LEN as u8, 0x09, 0x05, 0x81, 0x02, // input
    0x85, id::BUILD, 0x95, BUILD_LEN as u8, 0x09, 0x06, 0xB1, 0x02,
    0x85, id::DIAG, 0x95, DIAG_LEN as u8, 0x09, 0x07, 0xB1, 0x02,
    0x85, id::BOOTLOADER, 0x95, BUILD_LEN as u8, 0x09, 0x08, 0xB1, 0x02,
    0x85, id::PROFILE_EXT, 0x95, PROFILE_EXT_LEN as u8, 0x09, 0x18, 0xB1, 0x02,
    0x85, id::PROFILE_EXT + 1, 0x95, PROFILE_EXT_LEN as u8, 0x09, 0x19, 0xB1, 0x02,
    0x85, id::PROFILE_EXT + 2, 0x95, PROFILE_EXT_LEN as u8, 0x09, 0x1A, 0xB1, 0x02,
    0x85, id::LED, 0x95, LED_LEN as u8, 0x09, 0x20, 0xB1, 0x02,
    0x85, id::LED_IDLE, 0x95, IDLE_CONFIG_LEN as u8, 0x09, 0x21, 0xB1, 0x02,
    0x85, id::INDICATORS, 0x95, INDICATORS_LEN as u8, 0x09, 0x22, 0xB1, 0x02,
    0x85, id::WHEEL_LOG, 0x95, wheel_log::REPORT_LEN as u8, 0x09, 0x30, 0xB1, 0x02,
    0x85, id::WHEEL_CONFIG, 0x95, WHEEL_CONFIG_LEN as u8, 0x09, 0x31, 0xB1, 0x02,
    0x85, id::SENSOR, 0x95, SENSOR_CONFIG_LEN as u8, 0x09, 0x32, 0xB1, 0x02,
    0x85, id::INPUT, 0x95, INPUT_CONFIG_LEN as u8, 0x09, 0x33, 0xB1, 0x02,
    0x85, id::SENSOR_INIT, 0x95, SENSOR_INIT_LEN as u8, 0x09, 0x40, 0xB1, 0x02,
    0xC0,                   // End Collection
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    Save = 1,
    Reload = 2,
    Defaults = 3,
}

/// Work for the main loop resulting from host writes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Pending {
    /// Settings changed: apply CPI and schedule a save.
    pub settings_changed: bool,
    /// The active profile changed (flash its colour, stop the macro).
    pub profile_changed: bool,
    /// `Some(x)`: the host set (`Some`) or released (`None`) the LEDs.
    pub led: Option<Option<HostLed>>,
    pub command: Option<Command>,
    /// The host changed what the LEDs show (LED, profile, state or idle
    /// report, reload, defaults): restart the LED idle timeout.
    pub wake: bool,
    pub sensor_init: Option<SensorInitOp>,
}

/// Sensor init page changes requested by the host. The main loop writes
/// the page and restarts, so the sensor powers up with the new script.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SensorInitOp {
    /// Store the first `n` pairs of the upload buffer ([`Ctl::sensor_upload`]).
    Write(u8),
    Erase,
}

/// Sensor init state for GET report 0x40, kept up to date by the main loop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SensorInitStatus {
    /// The stored script: pair count and CRC-32 of its bytes.
    pub stored: Option<(u8, u32)>,
    /// The sensor powered up successfully with it at boot.
    pub running: bool,
}

/// Reset causes in [`Diag::reset_cause`] (the LPC51U68's SYSRSTSTAT bits).
pub mod reset {
    pub const POWER_ON: u8 = 1 << 0;
    pub const PIN: u8 = 1 << 1;
    pub const WATCHDOG: u8 = 1 << 2;
    pub const BROWNOUT: u8 = 1 << 3;
    /// Software reset (DFU, sensor script change, crash handler).
    pub const SOFTWARE: u8 = 1 << 4;
}

/// Status bits in [`Diag::status`].
pub mod status {
    pub const SENSOR_UP: u8 = 1 << 0;
    pub const LEDS_UP: u8 = 1 << 1;
    /// The host allows remote wakeup (a click wakes it from sleep).
    pub const REMOTE_WAKEUP: u8 = 1 << 2;
}

/// Health and error counters since power-up, kept by the main loop.
/// Counters saturate.
///
/// Report 0x07 body:
///
/// | Offset | Size | Field |
/// |---|---|---|
/// | 0 | 1 | reset cause ([`reset`]) |
/// | 1 | 1 | status ([`status`]) |
/// | 2 | 1 | sensor product ID read at its last start |
/// | 3 | 1 | app starts that failed (crash or watchdog) before the current run proved healthy |
/// | 4 | 4 | uptime, seconds |
/// | 8 | 2 | sensor errors (failed checks and reads) |
/// | 10 | 2 | sensor restarts |
/// | 12 | 2 | LED driver errors |
/// | 14 | 2 | LED driver restarts |
/// | 16 | 2 | settings saves |
/// | 18 | 2 | failed saves |
/// | 20 | 2 | longest main-loop tick, µs |
/// | 22 | 2 | ticks over 1 ms |
/// | 24 | 2 | remote wakeups signalled |
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Diag {
    pub reset_cause: u8,
    pub status: u8,
    pub sensor_id: u8,
    pub failed_starts: u8,
    pub uptime_s: u32,
    pub sensor_errors: u16,
    pub sensor_restarts: u16,
    pub led_errors: u16,
    pub led_restarts: u16,
    pub saves: u16,
    pub save_failures: u16,
    pub max_tick_us: u16,
    pub long_ticks: u16,
    pub wakeups: u16,
}

impl Diag {
    pub fn encode(&self) -> [u8; DIAG_LEN] {
        let mut b = [0u8; DIAG_LEN];
        b[0] = self.reset_cause;
        b[1] = self.status;
        b[2] = self.sensor_id;
        b[3] = self.failed_starts;
        b[4..8].copy_from_slice(&self.uptime_s.to_le_bytes());
        let counters = [
            self.sensor_errors,
            self.sensor_restarts,
            self.led_errors,
            self.led_restarts,
            self.saves,
            self.save_failures,
            self.max_tick_us,
            self.long_ticks,
            self.wakeups,
        ];
        for (i, c) in counters.iter().enumerate() {
            b[8 + 2 * i..10 + 2 * i].copy_from_slice(&c.to_le_bytes());
        }
        b
    }

    /// Zeroes the counters, keeping the reset cause, status, start history
    /// and uptime.
    pub fn clear(&mut self) {
        *self = Self {
            reset_cause: self.reset_cause,
            status: self.status,
            sensor_id: self.sensor_id,
            failed_starts: self.failed_starts,
            uptime_s: self.uptime_s,
            ..Self::default()
        };
    }

    pub fn set_status(&mut self, bit: u8, on: bool) {
        if on {
            self.status |= bit;
        } else {
            self.status &= !bit;
        }
    }
}

/// Saturating counter increment.
pub fn bump(c: &mut u16) {
    *c = c.saturating_add(1);
}

pub struct Ctl {
    /// The live settings. The main loop changes them too (buttons).
    pub settings: Settings,
    /// Snapshots for GET, updated by the main loop.
    pub macro_state: MacroState,
    pub host_led: Option<HostLed>,
    /// A DPI-shift button is held.
    pub dpi_shift: bool,
    /// Wheel encoder diagnostics, filled by the main loop.
    pub wheel_log: WheelLog,
    pub sensor_init: SensorInitStatus,
    pub diag: Diag,
    /// Firmware build (`git describe`), for report 0x06.
    pub build: &'static str,
    /// Bootloader build, for report 0x08 (empty if unknown).
    pub boot_build: &'static str,
    sensor_buf: [u8; SENSOR_MAX_BYTES],
    pending: Pending,
    version: [u8; 3],
}

fn macro_code(s: MacroState) -> u8 {
    match s {
        MacroState::Empty => 0,
        MacroState::Recording => 1,
        MacroState::Playing => 2,
        MacroState::Paused => 3,
    }
}

impl Ctl {
    pub fn new(settings: Settings, version: [u8; 3]) -> Self {
        Self {
            settings,
            macro_state: MacroState::Empty,
            host_led: None,
            dpi_shift: false,
            wheel_log: WheelLog::new(),
            sensor_init: SensorInitStatus::default(),
            diag: Diag::default(),
            build: "",
            boot_build: "",
            sensor_buf: [0; SENSOR_MAX_BYTES],
            pending: Pending::default(),
            version,
        }
    }

    /// The first `pairs` pairs uploaded through report 0x40.
    pub fn sensor_upload(&self, pairs: u8) -> &[u8] {
        &self.sensor_buf[..(2 * pairs as usize).min(SENSOR_MAX_BYTES)]
    }

    /// Event report (ID byte first) with the given [`event`] flags and the
    /// current state.
    pub fn event_report(&self, flags: u8) -> [u8; 1 + EVENT_LEN] {
        let s = &self.settings;
        [
            id::EVENT,
            flags,
            s.active,
            s.profile().stage,
            macro_code(self.macro_state),
            self.dpi_shift as u8,
        ]
    }

    /// Takes the work queued by host writes since the last call.
    pub fn take_pending(&mut self) -> Pending {
        core::mem::take(&mut self.pending)
    }

    /// Fills `out` with report `rid` (ID byte first); returns its length.
    /// Reading the wheel log consumes the events it returns.
    pub fn get_report(&mut self, rid: u8, out: &mut [u8; MAX_REPORT]) -> Option<usize> {
        out[0] = rid;
        let body = &mut out[1..];
        let len = match rid {
            id::INFO => {
                body[..INFO_LEN].copy_from_slice(&[
                    PROTOCOL_VERSION,
                    NUM_PROFILES as u8,
                    MAX_STAGES as u8,
                    NUM_ZONES as u8,
                    self.version[0],
                    self.version[1],
                    self.version[2],
                ]);
                INFO_LEN
            }
            id::STATE => {
                let s = &self.settings;
                body[..STATE_LEN].copy_from_slice(&[
                    s.active,
                    s.profile().stage,
                    macro_code(self.macro_state),
                ]);
                STATE_LEN
            }
            id::COMMAND => {
                body[0] = 0;
                COMMAND_LEN
            }
            id::CAPABILITIES => {
                body[..CAPABILITIES_LEN].copy_from_slice(&capabilities());
                CAPABILITIES_LEN
            }
            id::EVENT => {
                body[..EVENT_LEN].copy_from_slice(&self.event_report(0)[1..]);
                EVENT_LEN
            }
            id::BUILD | id::BOOTLOADER => {
                let b = if rid == id::BUILD { self.build } else { self.boot_build }.as_bytes();
                let n = b.len().min(BUILD_LEN);
                body[..BUILD_LEN].fill(0);
                body[..n].copy_from_slice(&b[..n]);
                BUILD_LEN
            }
            id::DIAG => {
                body[..DIAG_LEN].copy_from_slice(&self.diag.encode());
                DIAG_LEN
            }
            r if (id::PROFILE..id::PROFILE + NUM_PROFILES as u8).contains(&r) => {
                let p = &self.settings.profiles[(r - id::PROFILE) as usize];
                body[..PROFILE_LEN].copy_from_slice(&p.encode());
                PROFILE_LEN
            }
            r if (id::PROFILE_EXT..id::PROFILE_EXT + NUM_PROFILES as u8).contains(&r) => {
                let p = &self.settings.profiles[(r - id::PROFILE_EXT) as usize];
                body[..PROFILE_EXT_LEN].copy_from_slice(&p.encode_ext());
                PROFILE_EXT_LEN
            }
            id::INDICATORS => {
                body[..INDICATORS_LEN].copy_from_slice(&self.settings.indicators.encode());
                INDICATORS_LEN
            }
            id::SENSOR => {
                body[..SENSOR_CONFIG_LEN].copy_from_slice(&self.settings.sensor.encode());
                SENSOR_CONFIG_LEN
            }
            id::INPUT => {
                body[..INPUT_CONFIG_LEN].copy_from_slice(&self.settings.input.encode());
                INPUT_CONFIG_LEN
            }
            id::LED => {
                body[..LED_LEN].copy_from_slice(&encode_led(self.host_led));
                LED_LEN
            }
            id::WHEEL_LOG => {
                let mut r = [0u8; wheel_log::REPORT_LEN];
                self.wheel_log.drain_report(&mut r);
                body[..wheel_log::REPORT_LEN].copy_from_slice(&r);
                wheel_log::REPORT_LEN
            }
            id::WHEEL_CONFIG => {
                body[..WHEEL_CONFIG_LEN].copy_from_slice(&self.settings.wheel.encode());
                WHEEL_CONFIG_LEN
            }
            id::LED_IDLE => {
                body[..IDLE_CONFIG_LEN].copy_from_slice(&self.settings.idle.encode());
                IDLE_CONFIG_LEN
            }
            id::SENSOR_INIT => {
                let s = self.sensor_init;
                let (pairs, crc) = s.stored.unwrap_or((0, 0));
                body[..SENSOR_INIT_LEN].fill(0);
                body[0] = s.stored.is_some() as u8;
                body[1] = pairs;
                body[2..6].copy_from_slice(&crc.to_le_bytes());
                body[6] = s.running as u8;
                SENSOR_INIT_LEN
            }
            _ => return None,
        };
        Some(1 + len)
    }

    /// Applies SET_REPORT `data` (ID byte first). False = rejected.
    pub fn set_report(&mut self, rid: u8, data: &[u8]) -> bool {
        if data.first() != Some(&rid) {
            return false;
        }
        let body = &data[1..];
        let ok = self.apply_set(rid, body);
        if ok
            && (matches!(rid, id::STATE | id::LED | id::LED_IDLE | id::INDICATORS)
                || (id::PROFILE..id::PROFILE + NUM_PROFILES as u8).contains(&rid)
                || (id::PROFILE_EXT..id::PROFILE_EXT + NUM_PROFILES as u8).contains(&rid)
                || matches!(self.pending.command, Some(Command::Reload | Command::Defaults)))
        {
            self.pending.wake = true;
        }
        ok
    }

    fn apply_set(&mut self, rid: u8, body: &[u8]) -> bool {
        match rid {
            id::STATE if body.len() == STATE_LEN => {
                let (active, stage) = (body[0], body[1]);
                if active as usize >= NUM_PROFILES {
                    return false;
                }
                let p = &self.settings.profiles[active as usize];
                if stage != 0xFF && stage >= p.stage_count {
                    return false;
                }
                if active != self.settings.active {
                    self.settings.active = active;
                    self.pending.profile_changed = true;
                }
                if stage != 0xFF {
                    self.settings.profiles[active as usize].stage = stage;
                }
                self.pending.settings_changed = true;
                true
            }
            id::COMMAND if body.len() == COMMAND_LEN => {
                let cmd = match body[0] {
                    1 => Command::Save,
                    2 => Command::Reload,
                    3 => Command::Defaults,
                    _ => return false,
                };
                self.pending.command = Some(cmd);
                true
            }
            r if (id::PROFILE..id::PROFILE + NUM_PROFILES as u8).contains(&r)
                && body.len() == PROFILE_LEN =>
            {
                let p = &mut self.settings.profiles[(r - id::PROFILE) as usize];
                let Some(new) = p.with_base(body) else {
                    return false;
                };
                *p = new;
                self.pending.settings_changed = true;
                true
            }
            r if (id::PROFILE_EXT..id::PROFILE_EXT + NUM_PROFILES as u8).contains(&r)
                && (body.len() == PROFILE_EXT_LEN || body.len() == PROFILE_EXT_V1_LEN) =>
            {
                let p = &mut self.settings.profiles[(r - id::PROFILE_EXT) as usize];
                let Some(new) = p.with_ext(body) else {
                    return false;
                };
                *p = new;
                self.pending.settings_changed = true;
                true
            }
            id::INDICATORS if body.len() == INDICATORS_LEN => {
                let Some(i) = Indicators::decode(body) else {
                    return false;
                };
                self.settings.indicators = i;
                self.pending.settings_changed = true;
                true
            }
            id::SENSOR if body.len() == SENSOR_CONFIG_LEN => {
                let Some(c) = SensorConfig::decode(body) else {
                    return false;
                };
                self.settings.sensor = c;
                self.pending.settings_changed = true;
                true
            }
            id::INPUT if body.len() == INPUT_CONFIG_LEN => {
                let Some(c) = InputConfig::decode(body) else {
                    return false;
                };
                self.settings.input = c;
                self.pending.settings_changed = true;
                true
            }
            id::WHEEL_CONFIG if body.len() == WHEEL_CONFIG_LEN => {
                let Some(w) = WheelConfig::decode(body) else {
                    return false;
                };
                self.settings.wheel = w;
                self.pending.settings_changed = true;
                true
            }
            id::LED_IDLE if body.len() == IDLE_CONFIG_LEN => {
                let Some(i) = IdleConfig::decode(body) else {
                    return false;
                };
                self.settings.idle = i;
                self.pending.settings_changed = true;
                true
            }
            id::SENSOR_INIT if body.len() == SENSOR_INIT_LEN => self.set_sensor_init(body),
            id::DIAG if body.len() == DIAG_LEN => {
                self.diag.clear();
                true
            }
            id::LED if body.len() == LED_LEN => match decode_led(body) {
                Some(led) => {
                    self.pending.led = Some(led);
                    true
                }
                None => false,
            },
            _ => false,
        }
    }
}

impl Ctl {
    /// Report 0x40: `[op, a, b, 0, data × 32]`.
    /// * op 1, upload: copy `data[..b]` (b ≤ 32) to buffer offset `a`;
    /// * op 2, commit: store the first `a` pairs of the buffer;
    /// * op 3, erase the stored script.
    fn set_sensor_init(&mut self, body: &[u8]) -> bool {
        let (op, a, b) = (body[0], body[1] as usize, body[2] as usize);
        match op {
            1 if b <= SENSOR_CHUNK && a + b <= SENSOR_MAX_BYTES => {
                self.sensor_buf[a..a + b].copy_from_slice(&body[4..4 + b]);
                true
            }
            2 if (1..=SENSOR_MAX_PAIRS).contains(&a) => {
                self.pending.sensor_init = Some(SensorInitOp::Write(a as u8));
                true
            }
            3 => {
                self.pending.sensor_init = Some(SensorInitOp::Erase);
                true
            }
            _ => false,
        }
    }
}

/// Status for report 0x40 of a stored `script`.
pub fn sensor_init_stored(script: &[u8]) -> (u8, u32) {
    ((script.len() / 2) as u8, crc32(script))
}

fn encode_led(led: Option<HostLed>) -> [u8; LED_LEN] {
    let mut b = [0u8; LED_LEN];
    if let Some(l) = led {
        b[0] = 1;
        b[1] = l.effect as u8;
        b[2..4].copy_from_slice(&l.period_ms.to_le_bytes());
        b[4] = l.timeout_s;
        b[5] = l.brightness;
        for (i, c) in l.zones.iter().enumerate() {
            b[6 + 3 * i..9 + 3 * i].copy_from_slice(&[c.r, c.g, c.b]);
        }
    }
    b
}

/// `Some(None)` = release to firmware; `None` = invalid.
fn decode_led(b: &[u8]) -> Option<Option<HostLed>> {
    match b[0] {
        0 => Some(None),
        1 => {
            let mut zones = [Rgb::new(0, 0, 0); NUM_ZONES];
            for (i, z) in zones.iter_mut().enumerate() {
                *z = Rgb::new(b[6 + 3 * i], b[7 + 3 * i], b[8 + 3 * i]);
            }
            Some(Some(HostLed {
                zones,
                brightness: b[5],
                effect: Effect::from_code(b[1])?,
                period_ms: u16::from_le_bytes([b[2], b[3]]),
                timeout_s: b[4],
            }))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctl() -> Ctl {
        Ctl::new(Settings::default(), [0, 1, 0])
    }

    fn get(c: &mut Ctl, rid: u8) -> Vec<u8> {
        let mut buf = [0u8; MAX_REPORT];
        let n = c.get_report(rid, &mut buf).unwrap();
        buf[..n].to_vec()
    }

    #[test]
    fn descriptor_lengths_match_reports() {
        // Every Report ID item is followed by its Report Count.
        let d = REPORT_DESCRIPTOR;
        let mut c = ctl();
        let mut i = 0;
        let mut seen = 0;
        while i + 3 < d.len() {
            if d[i] == 0x85 && d[i + 2] == 0x95 {
                assert_eq!(get(&mut c, d[i + 1]).len(), 1 + d[i + 3] as usize);
                seen += 1;
            }
            i += 1;
        }
        assert_eq!(seen, 22);
    }

    #[test]
    fn info_and_state() {
        let mut c = ctl();
        assert_eq!(get(&mut c, id::INFO), [1, PROTOCOL_VERSION, 3, 5, 3, 0, 1, 0]);
        assert_eq!(get(&mut c, id::STATE), [2, 0, 1, 0]);
        assert!(c.get_report(0x77, &mut [0; MAX_REPORT]).is_none());
    }

    #[test]
    fn set_state_switches_profile_and_stage() {
        let mut c = ctl();
        assert!(c.set_report(id::STATE, &[id::STATE, 2, 3, 0]));
        assert_eq!((c.settings.active, c.settings.profile().stage), (2, 3));
        let p = c.take_pending();
        assert!(p.profile_changed && p.settings_changed);
        assert_eq!(c.take_pending(), Pending::default());
        // Stage out of range, profile out of range, wrong length, wrong ID.
        assert!(!c.set_report(id::STATE, &[id::STATE, 0, 9, 0]));
        assert!(!c.set_report(id::STATE, &[id::STATE, 3, 0, 0]));
        assert!(!c.set_report(id::STATE, &[id::STATE, 0, 0]));
        assert!(!c.set_report(id::STATE, &[id::INFO, 0, 0, 0]));
        // 0xFF keeps the stage.
        assert!(c.set_report(id::STATE, &[id::STATE, 0, 0xFF, 0]));
        assert_eq!(c.settings.profile().stage, 1);
    }

    #[test]
    fn profile_round_trip_and_validation() {
        let mut c = ctl();
        let mut r = get(&mut c, id::PROFILE + 1);
        r[1] = 10; // colour red component
        assert!(c.set_report(id::PROFILE + 1, &r));
        assert_eq!(c.settings.profiles[1].colour.r, 10);
        assert!(c.take_pending().settings_changed);
        r[5] = 0; // no stages
        assert!(!c.set_report(id::PROFILE + 1, &r));
        assert_eq!(c.take_pending(), Pending::default());
    }

    #[test]
    fn led_set_release_and_get() {
        let mut c = ctl();
        let mut r = vec![id::LED, 1, 2, 0xE8, 0x03, 5, 200];
        r.extend([255, 0, 0, 0, 255, 0, 0, 0, 255]);
        assert!(c.set_report(id::LED, &r));
        let led = c.take_pending().led.unwrap().unwrap();
        assert_eq!(led.effect, Effect::Breathe);
        assert_eq!(
            (led.period_ms, led.timeout_s, led.brightness),
            (1000, 5, 200)
        );
        assert_eq!(led.zones[1], Rgb::new(0, 255, 0));
        c.host_led = Some(led);
        assert_eq!(get(&mut c, id::LED), r);
        let mut off = [0u8; 16];
        off[0] = id::LED;
        assert!(c.set_report(id::LED, &off));
        assert_eq!(c.take_pending().led, Some(None));
        r[2] = 9; // bad effect
        assert!(!c.set_report(id::LED, &r));
    }

    #[test]
    fn wheel_log_drains() {
        let mut c = ctl();
        c.wheel_log.push(42, 0b01, false, 1);
        let r = get(&mut c, id::WHEEL_LOG);
        assert_eq!(r.len(), 1 + wheel_log::REPORT_LEN);
        assert_eq!(&r[..9], &[id::WHEEL_LOG, 1, 0, 42, 0, 0, 0, 0b01, 1]);
        assert_eq!(get(&mut c, id::WHEEL_LOG)[1], 0);
    }

    #[test]
    fn wheel_config_get_set() {
        let mut c = ctl();
        assert_eq!(
            get(&mut c, id::WHEEL_CONFIG),
            [id::WHEEL_CONFIG, 2, 24, 0, 1]
        );
        assert!(c.set_report(id::WHEEL_CONFIG, &[id::WHEEL_CONFIG, 4, 18, 3, 0]));
        assert_eq!(c.settings.wheel.per_detent, 4);
        assert!(c.take_pending().settings_changed);
        assert!(!c.set_report(id::WHEEL_CONFIG, &[id::WHEEL_CONFIG, 3, 18, 3, 0]));
        assert!(!c.set_report(id::WHEEL_CONFIG, &[id::WHEEL_CONFIG, 2, 18, 3]));
        assert_eq!(c.take_pending(), Pending::default());
        assert_eq!(
            get(&mut c, id::WHEEL_CONFIG),
            [id::WHEEL_CONFIG, 4, 18, 3, 0]
        );
    }

    #[test]
    fn sensor_init_upload_commit_erase_and_status() {
        let mut c = ctl();
        let script: Vec<u8> = (0..40).collect();
        for (i, chunk) in script.chunks(SENSOR_CHUNK).enumerate() {
            let mut r = vec![id::SENSOR_INIT, 1, (i * SENSOR_CHUNK) as u8, chunk.len() as u8, 0];
            r.extend_from_slice(chunk);
            r.resize(1 + SENSOR_INIT_LEN, 0);
            assert!(c.set_report(id::SENSOR_INIT, &r));
        }
        assert_eq!(c.take_pending(), Pending::default());
        let mut commit = vec![0u8; 1 + SENSOR_INIT_LEN];
        commit[..3].copy_from_slice(&[id::SENSOR_INIT, 2, 20]);
        assert!(c.set_report(id::SENSOR_INIT, &commit));
        assert_eq!(c.take_pending().sensor_init, Some(SensorInitOp::Write(20)));
        assert_eq!(c.sensor_upload(20), &script[..]);
        // Status as set by the main loop after writing the page.
        c.sensor_init = SensorInitStatus {
            stored: Some(sensor_init_stored(&script)),
            running: true,
        };
        let r = get(&mut c, id::SENSOR_INIT);
        assert_eq!(r.len(), 1 + SENSOR_INIT_LEN);
        assert_eq!(r[1..3], [1, 20]);
        assert_eq!(u32::from_le_bytes(r[3..7].try_into().unwrap()), crc32(&script));
        assert_eq!(r[7], 1);
        // Out of range chunk / commit, erase.
        let mut bad = vec![0u8; 1 + SENSOR_INIT_LEN];
        bad[..4].copy_from_slice(&[id::SENSOR_INIT, 1, 230, 20]);
        assert!(!c.set_report(id::SENSOR_INIT, &bad));
        bad[..4].copy_from_slice(&[id::SENSOR_INIT, 2, 121, 0]);
        assert!(!c.set_report(id::SENSOR_INIT, &bad));
        bad[..4].copy_from_slice(&[id::SENSOR_INIT, 3, 0, 0]);
        assert!(c.set_report(id::SENSOR_INIT, &bad));
        assert_eq!(c.take_pending().sensor_init, Some(SensorInitOp::Erase));
    }

    #[test]
    fn led_idle_get_set_and_wake() {
        let mut c = ctl();
        assert_eq!(get(&mut c, id::LED_IDLE), [id::LED_IDLE, 0, 0, 5, 10]);
        assert!(c.set_report(id::LED_IDLE, &[id::LED_IDLE, 60, 0, 10, 30]));
        let i = c.settings.idle;
        assert_eq!((i.timeout_s, i.wake_mm, i.brightness), (60, 10, 30));
        let p = c.take_pending();
        assert!(p.settings_changed && p.wake);
        assert!(!c.set_report(id::LED_IDLE, &[id::LED_IDLE, 60, 0, 10]));
        assert_eq!(c.take_pending(), Pending::default());
        // Host LED colours wake; wheel config and rejected writes do not.
        let mut led = vec![0u8; 16];
        led[..2].copy_from_slice(&[id::LED, 1]);
        assert!(c.set_report(id::LED, &led));
        assert!(c.take_pending().wake);
        assert!(c.set_report(id::WHEEL_CONFIG, &[id::WHEEL_CONFIG, 4, 18, 3, 0]));
        assert!(!c.take_pending().wake);
        led[2] = 9;
        assert!(!c.set_report(id::LED, &led));
        assert!(!c.take_pending().wake);
        assert!(c.set_report(id::COMMAND, &[id::COMMAND, 3]));
        assert!(c.take_pending().wake);
        assert!(c.set_report(id::COMMAND, &[id::COMMAND, 1]));
        assert!(!c.take_pending().wake);
    }

    #[test]
    fn capabilities_report() {
        let mut c = ctl();
        let r = get(&mut c, id::CAPABILITIES);
        assert_eq!(r.len(), 1 + CAPABILITIES_LEN);
        assert_eq!(r[1], PROTOCOL_VERSION);
        assert_eq!(u32::from_le_bytes(r[2..6].try_into().unwrap()), feature::ALL);
        assert_eq!(u16::from_le_bytes([r[8], r[9]]), 50);
        assert_eq!(u16::from_le_bytes([r[10], r[11]]), 20_000);
        assert_eq!(r[15], 0b1_1111); // solid, blink, breathe, spectrum, fade
        assert_eq!(r[16], 0b1111); // 1, 2, 4, 8 ms
        assert_eq!(&r[22..34], &FUNCTION_CODES);
        assert!(r[34..].iter().all(|&b| b == 0xFF));
    }

    #[test]
    fn event_report_reflects_state() {
        let mut c = ctl();
        c.settings.active = 2;
        c.macro_state = MacroState::Playing;
        c.dpi_shift = true;
        assert_eq!(c.event_report(event::STATE), [id::EVENT, 1, 2, 1, 2, 1]);
        assert_eq!(get(&mut c, id::EVENT), [id::EVENT, 0, 2, 1, 2, 1]);
    }

    #[test]
    fn profile_ext_set_keeps_base_and_vice_versa() {
        let mut c = ctl();
        let mut ext = get(&mut c, id::PROFILE_EXT + 1);
        ext[1] = 1; // per-zone colours
        ext[11] = 3; // spectrum
        ext[14..16].copy_from_slice(&200u16.to_le_bytes()); // shift CPI
        assert!(c.set_report(id::PROFILE_EXT + 1, &ext));
        let p = c.take_pending();
        assert!(p.settings_changed && p.wake);
        assert_eq!(c.settings.profiles[1].shift_cpi, 200);
        assert_eq!(c.settings.profiles[1].lighting.effect, Effect::Spectrum);
        // Writing the base profile leaves the extension alone.
        let base = get(&mut c, id::PROFILE + 1);
        assert!(c.set_report(id::PROFILE + 1, &base));
        assert_eq!(get(&mut c, id::PROFILE_EXT + 1), ext);
        ext[14..16].copy_from_slice(&10u16.to_le_bytes());
        assert!(!c.set_report(id::PROFILE_EXT + 1, &ext));
        // LED phases at the end; an older host's shorter set keeps them.
        ext[14..16].copy_from_slice(&200u16.to_le_bytes());
        ext[26..29].copy_from_slice(&[0, 0, 128]);
        assert!(c.set_report(id::PROFILE_EXT + 1, &ext));
        assert_eq!(c.settings.profiles[1].lighting.phase, [0, 0, 128]);
        ext[11] = 4; // fade
        assert!(c.set_report(id::PROFILE_EXT + 1, &ext[..1 + PROFILE_EXT_V1_LEN]));
        assert_eq!(c.settings.profiles[1].lighting.effect, Effect::Fade);
        assert_eq!(c.settings.profiles[1].lighting.phase, [0, 0, 128]);
    }

    #[test]
    fn device_config_reports() {
        let mut c = ctl();
        assert_eq!(get(&mut c, id::INDICATORS), [id::INDICATORS, 1, 0xDC, 0x05, 1]);
        assert!(c.set_report(id::INDICATORS, &[id::INDICATORS, 0, 0xF4, 0x01, 0]));
        assert!(!c.settings.indicators.dpi && !c.settings.indicators.profile_blink);
        assert!(c.take_pending().wake);
        assert_eq!(get(&mut c, id::SENSOR), [id::SENSOR, 0, 0, 0]);
        assert!(c.set_report(id::SENSOR, &[id::SENSOR, 0b101, 0xF6, 0xFF]));
        assert_eq!(c.settings.sensor.rotation_deg, -10);
        assert!(c.settings.sensor.swap_xy && c.settings.sensor.invert_y);
        assert!(!c.take_pending().wake);
        assert!(!c.set_report(id::SENSOR, &[id::SENSOR, 0, 0xFF, 0x7F]));
        assert_eq!(get(&mut c, id::INPUT), [id::INPUT, 1, 1, 3, 5, 0]);
        assert!(c.set_report(id::INPUT, &[id::INPUT, 2, 0, 8, 10, 1]));
        assert_eq!(c.settings.input.poll_ms, 2);
        assert!(c.settings.input.mech_eager);
        assert!(!c.set_report(id::INPUT, &[id::INPUT, 5, 0, 8, 10, 0]));
        assert!(!c.set_report(id::INPUT, &[id::INPUT, 2, 0, 8, 10]));
    }

    #[test]
    fn build_and_diagnostics() {
        let mut c = ctl();
        c.build = "v0.2.0-3-gabcdef1-dirty";
        let r = get(&mut c, id::BUILD);
        assert_eq!(r.len(), 1 + BUILD_LEN);
        assert_eq!(&r[1..24], b"v0.2.0-3-gabcdef1-dirty");
        assert!(r[24..].iter().all(|&b| b == 0));
        assert!(get(&mut c, id::BOOTLOADER)[1..].iter().all(|&b| b == 0));
        c.boot_build = "v0.2.0";
        assert_eq!(&get(&mut c, id::BOOTLOADER)[1..8], b"v0.2.0\0");
        c.diag.reset_cause = reset::WATCHDOG;
        c.diag.failed_starts = 2;
        c.diag.set_status(status::SENSOR_UP, true);
        c.diag.uptime_s = 70_000;
        bump(&mut c.diag.sensor_restarts);
        c.diag.wakeups = 3;
        let r = get(&mut c, id::DIAG);
        assert_eq!(r[1..5], [reset::WATCHDOG, status::SENSOR_UP, 0, 2]);
        assert_eq!(u32::from_le_bytes(r[5..9].try_into().unwrap()), 70_000);
        assert_eq!(r[11..13], [1, 0]);
        assert_eq!(r[25..27], [3, 0]);
        // Set clears the counters only.
        assert!(c.set_report(id::DIAG, &r));
        let r = get(&mut c, id::DIAG);
        assert_eq!(r[1..5], [reset::WATCHDOG, status::SENSOR_UP, 0, 2]);
        assert_eq!(u32::from_le_bytes(r[5..9].try_into().unwrap()), 70_000);
        assert!(r[9..].iter().all(|&b| b == 0));
        let mut d = Diag { saves: u16::MAX, ..Diag::default() };
        bump(&mut d.saves);
        assert_eq!(d.saves, u16::MAX);
    }

    #[test]
    fn commands() {
        let mut c = ctl();
        assert!(c.set_report(id::COMMAND, &[id::COMMAND, 1]));
        assert_eq!(c.take_pending().command, Some(Command::Save));
        assert!(!c.set_report(id::COMMAND, &[id::COMMAND, 7]));
    }
}
