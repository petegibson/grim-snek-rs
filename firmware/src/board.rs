//! Board pin setup, exactly as `docs/hardware.md`.

use lpc51u68_hal::gpio::{self, Pin};
use lpc51u68_hal::iocon::{
    self, func, DIGITAL, FILTER_OFF, GPIO_IN_PULLUP, GPIO_OUT, I2C_MODE, NO_PULL,
};
use lpc51u68_hal::syscon::{self, Periph};

/// Button inputs `(port, pin)` in `da2_logic::buttons::INPUT_NAMES` order.
pub const BUTTON_PINS: [(u8, u8); 8] = [
    (0, 29),
    (0, 30),
    (0, 8),
    (0, 5),
    (0, 6),
    (0, 19),
    (0, 18),
    (0, 7),
];
/// Scroll wheel encoder A / B (P1_7 / P1_8).
pub const WHEEL_A: (u8, u8) = (1, 7);
pub const WHEEL_B: (u8, u8) = (1, 8);

/// Output pins the board needs, handed to drivers.
pub struct Outputs {
    /// Sensor NCS, P0_14, idle high.
    pub sensor_ncs: Pin,
    /// Probable sensor NRESET, P0_15, idle high. VERIFY: open-questions #7.
    pub sensor_nreset: Pin,
    /// IS31FL3206 SDB, P0_20 (low = hardware shutdown).
    pub led_sdb: Pin,
    /// P0_1: idle high; must be low while sampling the left/right optical
    /// switches (hardware.md "Buttons"). The circuit is untraced:
    /// open-questions #6.
    pub p0_1: Pin,
}

/// Configure every pin. Call first thing after reset (the "unknown outputs"
/// should reach their stock levels as early as possible).
pub fn init() -> Outputs {
    syscon::enable_clock(Periph::Iocon);
    syscon::enable_clock(Periph::Gpio0);
    syscon::enable_clock(Periph::Gpio1);

    // --- Unknown outputs at stock levels (hardware.md "Other outputs").
    // VERIFY: open-questions #6 for all of these.
    let _p1_5 = output(1, 5, true); // possibly a power/regulator enable
    let _p0_0 = output(0, 0, false); // also ROM USART RXD
    let p0_1 = output(0, 1, true); // also ROM USART TXD; idle high
    let _p0_4 = output(0, 4, false); // ISP1 strap, only sampled at reset
    let _p0_31 = output(0, 31, false); // ISP0 strap, only sampled at reset (#21)
    let _p1_17 = output(1, 17, false);

    // --- Sensor: NCS and NRESET idle high before the SPI pins come up.
    let sensor_ncs = output(0, 14, true);
    let sensor_nreset = output(0, 15, true);

    // --- LED driver in hardware shutdown until its driver initialises it.
    let led_sdb = output(0, 20, false);

    // --- Buttons (active low) and the spare P0_10: input, pull-up.
    for (port, pin) in BUTTON_PINS {
        input_pullup(port, pin);
    }
    input_pullup(0, 10);

    // --- Scroll wheel.
    input_pullup(WHEEL_A.0, WHEEL_A.1);
    input_pullup(WHEEL_B.0, WHEEL_B.1);

    // --- Flexcomm 3 SPI: P0_11 SCK, P0_12 MOSI, P0_13 MISO (FUNC1).
    for pin in [11, 12, 13] {
        iocon::configure(0, pin, func(1) | NO_PULL | DIGITAL | FILTER_OFF);
    }

    // --- Flexcomm 4 I2C: P0_25 SCL, P0_26 SDA (FUNC1, I2C pad mode).
    // External pull-ups are assumed. VERIFY: open-questions #18.
    for pin in [25, 26] {
        iocon::configure(0, pin, func(1) | DIGITAL | FILTER_OFF | I2C_MODE);
    }

    // --- USB0_VBUS on P1_6 (FUNC7).
    iocon::configure(1, 6, func(7) | NO_PULL | DIGITAL | FILTER_OFF);

    // P0_16 / P0_17 stay SWCLK / SWDIO (reset function) for the debugger.

    Outputs {
        sensor_ncs,
        sensor_nreset,
        led_sdb,
        p0_1,
    }
}

fn output(port: u8, pin: u8, high: bool) -> Pin {
    iocon::configure(port, pin, GPIO_OUT);
    // SAFETY: each pin is created exactly once, here.
    unsafe { Pin::new(port, pin) }.into_output(high)
}

fn input_pullup(port: u8, pin: u8) {
    iocon::configure(port, pin, GPIO_IN_PULLUP);
    // SAFETY: as above; the handle is dropped, reads go through `read_port`.
    let _ = unsafe { Pin::new(port, pin) }.into_input();
}

/// Sample all buttons. Bit i = input i pressed (pins are active low).
pub fn sample_buttons() -> u16 {
    let p0 = gpio::read_port(0);
    let p1 = gpio::read_port(1);
    let mut out = 0u16;
    for (i, (port, pin)) in BUTTON_PINS.iter().enumerate() {
        let level = if *port == 0 { p0 } else { p1 } & (1 << pin) != 0;
        if !level {
            out |= 1 << i;
        }
    }
    out
}

/// Sample the wheel encoder pins (A, B) as raw levels.
pub fn sample_wheel() -> (bool, bool) {
    let p1 = gpio::read_port(1);
    (p1 & (1 << WHEEL_A.1) != 0, p1 & (1 << WHEEL_B.1) != 0)
}
