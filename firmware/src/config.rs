//! Compile-time configuration. Everything marked VERIFY needs checking on
//! real hardware; see docs/open-questions.md.

use da2_logic::debounce::Mode;

/// The shared pid.codes test VID/PID (0x1209:0x0001); other devices may use
/// it too, so host tools also match the product string (README "USB IDs").
/// Never use Razer's IDs (1532:xxxx).
pub const USB_VID: u16 = 0x1209;
pub const USB_PID: u16 = 0x0001;
pub const USB_MANUFACTURER: &str = "Grim Snek";
pub const USB_PRODUCT: &str = "DeathAdder V2 (open firmware)";
pub const USB_SERIAL: &str = "0001";
/// bMaxPower in mA.
pub const USB_MAX_POWER_MA: usize = 100;
/// HID interrupt IN polling interval (ms).
pub const HID_POLL_MS: u8 = 1;

/// SPI clock for the sensor (PAW3395 DS: fSCLK <= 10 MHz; docs: 8 MHz).
pub const SENSOR_SPI_HZ: u32 = 8_000_000;
/// Write the resolution registers (0x48..0x4B = CPI/50, latch 0x47 = 1) on
/// DPI changes. Encoding agreed by two independent MIT PAW3395/PAW3399
/// drivers (docs/sensor.md). VERIFY: open-questions #15. Set to false if
/// DPI changes misbehave; CPI then stays at what the power-up script set.
pub const SENSOR_APPLY_CPI: bool = true;
/// VERIFY: open-questions #9 — sensor axis orientation.
pub const SENSOR_SWAP_XY: bool = false;
pub const SENSOR_INVERT_X: bool = false;
pub const SENSOR_INVERT_Y: bool = false;

// Wheel geometry and direction are settings (`da2_logic::detent::WheelConfig`,
// host report 0x31); the defaults match the test mouse. The timings below are
// decoder tuning and stay fixed.

/// Samples a new wheel contact state must be stable to be accepted
/// (3 × 250 µs). Captured genuine states last ≥ 1.08 ms even in fast flicks;
/// most contact bounce lasts one sample.
pub const WHEEL_DEBOUNCE_SAMPLES: u8 = 3;
/// How long the wheel must sit still to count as resting at a detent, for
/// learning shifted detents (ms). Long enough that slowly scrolling through
/// a detent does not count.
pub const WHEEL_REST_MS: u32 = 150;
/// LED frame period (ms): effects animate at 50 Hz; the I2C write only
/// happens when a colour changes.
pub const LED_FRAME_MS: u32 = 20;
/// Settings are written to flash this long after the last change (ms), so a
/// burst of DPI clicks costs one flash write.
pub const SAVE_DELAY_MS: u32 = 2000;

/// Wheel sampling period (µs). Fast enough for quick spins, slow enough to
/// skip most contact bounce. VERIFY: open-questions #20.
pub const WHEEL_SAMPLE_US: u32 = 250;

/// Debounce per button input, in `da2_logic::buttons::INPUT_NAMES` order.
/// Left/right are optical (no bounce): immediate with 1 ms lockout. Others are
/// mechanical: 3 ms press / 5 ms release (`hardware.md`: 2–5 ms).
/// VERIFY: open-questions #22.
pub const DEBOUNCE: [Mode; 8] = [
    Mode::Immediate { lockout_ms: 1 },
    Mode::Immediate { lockout_ms: 1 },
    Mode::Stable {
        press_ms: 3,
        release_ms: 5,
    },
    Mode::Stable {
        press_ms: 3,
        release_ms: 5,
    },
    Mode::Stable {
        press_ms: 3,
        release_ms: 5,
    },
    Mode::Stable {
        press_ms: 3,
        release_ms: 5,
    },
    Mode::Stable {
        press_ms: 3,
        release_ms: 5,
    },
    Mode::Stable {
        press_ms: 3,
        release_ms: 5,
    },
];
