//! PixArt PAW3399 optical sensor driver (SPI).
//!
//! No public PAW3399 datasheet exists; this follows `docs/sensor.md` and the
//! public **PAW3395DM-T6QU General Product Datasheet v1.2** (PixArt, 2022),
//! which gives the SPI timing used below (tSWW/tSWR 5 µs, tSRW/tSRR 2 µs,
//! tSRAD 2 µs, tBEXIT 500 ns, fSCLK ≤ 10 MHz, tMOT-RST 50 ms). Timings are
//! deliberately generous (20 µs) until verified on hardware.
//!
//! The general datasheet does **not** contain the register map. Register
//! facts beyond `sensor.md` were cross-checked (addresses and bit meanings
//! only — no init tables copied) against:
//!
//! * PixArt **PMW3360DM-T2QU Product Datasheet R1.50** (older family member;
//!   used for conventions only: Power_Up_Reset 0x3A = 0x5A or NRESET toggle,
//!   50 ms wait, read 0x02..0x06 once; Shutdown 0x3B = 0xB6; Motion register
//!   bit 7 MOT, bit 3 Lift_Stat, bits 1:0 OP_Mode; burst layout).
//! * `AIALRA-0/NRF52_Tri_Mode_Wireless_Mouse` @ ad2afe4f (MIT), PAW3399
//!   driver `examples/peripheral/gm_mouse/.../Drives/paw3399.c`.
//! * `kirltrz/PAW3395_Arduino_ESP32` @ 5bbdf16b (MIT), `PAW3395.h/.cpp`.
//!
//! See `docs/sensor.md` ("Register facts and sources") for the full table.
//!
//! The power-up register script is opaque data supplied by the user at build
//! time (see `docs/sensor.md`); this driver only replays it.

use embedded_hal::delay::DelayNs;
use embedded_hal::digital::OutputPin;
use embedded_hal::spi::{Operation, SpiDevice};

/// Register addresses.
pub mod reg {
    /// Product ID (read for diagnostics only).
    pub const PRODUCT_ID: u8 = 0x00;
    /// Motion status; reading 0x02..=0x06 after init clears pending motion.
    pub const MOTION: u8 = 0x02;
    pub const DELTA_X_L: u8 = 0x03;
    pub const DELTA_X_H: u8 = 0x04;
    pub const DELTA_Y_L: u8 = 0x05;
    pub const DELTA_Y_H: u8 = 0x06;
    /// Motion_Burst.
    pub const MOTION_BURST: u8 = 0x16;
    /// Power_Up_Reset (write [`super::POWER_UP_RESET_VALUE`]). Confirmed by
    /// the PMW3360 DS and both MIT PAW3395/PAW3399 drivers.
    pub const POWER_UP_RESET: u8 = 0x3A;
    /// Shutdown (write [`super::SHUTDOWN_VALUE`]). PMW3360 DS + PAW3399 driver.
    pub const SHUTDOWN: u8 = 0x3B;
    /// Resolution: 16-bit value = CPI / 50 in X_LOW/X_HIGH (and Y), latched by
    /// writing 0x01 to SET_RESOLUTION. Agreed by both MIT drivers (PAW3395 and
    /// PAW3399). With MOTION_CTRL (0x5C) bit 1 RES_Mod = 0 (default per those
    /// drivers) Y uses the X value; we write both, so either setting works.
    /// VERIFY: open-questions #15 (no PixArt register map for this sensor).
    pub const SET_RESOLUTION: u8 = 0x47;
    pub const RESOLUTION_X_LOW: u8 = 0x48;
    pub const RESOLUTION_X_HIGH: u8 = 0x49;
    pub const RESOLUTION_Y_LOW: u8 = 0x4A;
    pub const RESOLUTION_Y_HIGH: u8 = 0x4B;
    /// Init status polled after the power-up script (`sensor.md`); ready value
    /// 0x80, 60 polls 1 ms apart — same in both MIT drivers.
    pub const INIT_STATUS: u8 = 0x6C;
    /// Register bank select.
    pub const BANK_SELECT: u8 = 0x7F;
    /// Performance: bit 7 ([`super::PERFORMANCE_AWAKE`]) keeps the sensor
    /// out of its rest modes. The stock firmware sets it after power-up.
    pub const PERFORMANCE: u8 = 0x40;
}

/// [`reg::PERFORMANCE`] bit: never rest (always run mode), as a corded
/// mouse wants: no wake-up delay on the first motion after a pause.
pub const PERFORMANCE_AWAKE: u8 = 0x80;

/// Register byte of the marker pair in a power-up script: `[MARK, n]`
/// ends the writes before the init-status poll; the `n` pairs after it are
/// written only if the sensor never reports ready, the rest always, after
/// the poll. Registers are 7-bit, so it is never a register.
pub const SCRIPT_MARK: u8 = 0xFF;

/// A power-up script split at its [`SCRIPT_MARK`]: (before the poll,
/// recovery if not ready, after the poll). Without a marker everything
/// comes before the poll. `None` if the marker is malformed.
pub fn split_script(script: &[u8]) -> Option<(&[u8], &[u8], &[u8])> {
    let Some(i) = script.chunks_exact(2).position(|p| p[0] == SCRIPT_MARK) else {
        return Some((script, &[], &[]));
    };
    let (init, rest) = script.split_at(2 * i);
    let n = 2 * usize::from(rest[1]);
    let rest = &rest[2..];
    if n > rest.len() || rest.chunks_exact(2).any(|p| p[0] == SCRIPT_MARK) {
        return None;
    }
    let (recovery, tail) = rest.split_at(n);
    Some((init, recovery, tail))
}

/// Value of [`reg::INIT_STATUS`] that signals "init done".
pub const INIT_STATUS_READY: u8 = 0x80;
/// Value written to [`reg::POWER_UP_RESET`].
pub const POWER_UP_RESET_VALUE: u8 = 0x5A;
/// Value written to [`reg::SHUTDOWN`].
pub const SHUTDOWN_VALUE: u8 = 0xB6;
/// Max number of init-status polls (1 ms apart).
pub const INIT_STATUS_POLLS: u8 = 60;

/// Delay after a register write before the next command (DS tSWW/tSWR = 5 µs).
pub const T_AFTER_WRITE_NS: u32 = 20_000;
/// Address-to-data delay for reads (DS tSRAD = 2 µs).
pub const T_SRAD_NS: u32 = 20_000;
/// Delay after a read before the next command (DS tSRW/tSRR = 2 µs).
pub const T_AFTER_READ_NS: u32 = 20_000;
/// NCS high time after a burst (DS tBEXIT = 500 ns).
pub const T_BEXIT_NS: u32 = 1_000;
/// NRESET low pulse width (not specified in the general datasheet).
pub const T_RESET_PULSE_MS: u32 = 1;
/// Wait after reset before the power-up script (DS tMOT-RST = 50 ms).
pub const T_AFTER_RESET_MS: u32 = 50;
/// Wait after a Power_Up_Reset write before the script (both MIT drivers).
pub const T_POWER_UP_RESET_MS: u32 = 5;
/// Init-status poll interval (µs): the first poll this long after the
/// script, then one every interval, on absolute deadlines so the reads'
/// own time does not stretch it (the sensor expects 1 ms ± 1%).
pub const T_POLL_US: u32 = 1000;

/// CPI range supported by [`Paw3399::set_cpi`]. PAW3399 is a 20 000 CPI part
/// (the PAW3399 driver rejects > 20 000; PAW3395 goes to 26 000). Above
/// ~9000 CPI that driver also enables "ripple control" (0x5A bit 7), which is
/// not implemented here: our stages stop at 6400.
pub const CPI_MIN: u16 = 50;
pub const CPI_MAX: u16 = 20_000;
pub const CPI_STEP: u16 = 50;

/// Length of the short Motion_Burst read.
pub const BURST_LEN: usize = 6;

#[derive(Debug, PartialEq, Eq)]
pub enum Error<E> {
    Spi(E),
    /// No power-up script stored (`crate::sensor_page`).
    NoScript,
    /// Script length is odd.
    BadScript,
    /// The reset pin could not be driven.
    Pin,
}

/// Parsed Motion_Burst (PAW3395 layout, `sensor.md`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MotionBurst {
    pub motion: u8,
    pub observation: u8,
    pub dx: i16,
    pub dy: i16,
}

impl MotionBurst {
    /// `[0] Motion, [1] Observation, [2] ΔX_L, [3] ΔX_H, [4] ΔY_L, [5] ΔY_H`.
    pub fn parse(b: &[u8; BURST_LEN]) -> Self {
        Self {
            motion: b[0],
            observation: b[1],
            dx: i16::from_le_bytes([b[2], b[3]]),
            dy: i16::from_le_bytes([b[4], b[5]]),
        }
    }

    /// MOT bit (bit 7 of Motion): PMW3360 DS, PAW3399 driver.
    pub fn has_motion(&self) -> bool {
        self.motion & 0x80 != 0
    }

    /// Lift_Stat (bit 3 of Motion): PMW3360 DS, PAW3399 driver. Diagnostic;
    /// the sensor applies its own lift cut-off.
    pub fn is_lifted(&self) -> bool {
        self.motion & 0x08 != 0
    }

    /// OP_Mode (bits 1:0 of Motion): 0 run, 1..3 rest 1..3.
    pub fn op_mode(&self) -> u8 {
        self.motion & 0x03
    }

    /// Deltas, or zero if the MOT bit is clear.
    pub fn deltas(&self) -> (i16, i16) {
        if self.has_motion() {
            (self.dx, self.dy)
        } else {
            (0, 0)
        }
    }
}

/// Result of [`Paw3399::power_up`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InitReport {
    /// Number of (register, value) pairs in the script (marker not counted).
    pub pairs: usize,
    /// Whether the init-status register reported ready.
    pub ready: bool,
    /// Number of polls done.
    pub polls: u8,
    /// Product ID read after init (diagnostic).
    pub product_id: u8,
}

/// Converts a CPI value to the 16-bit resolution register value:
/// CPI / 50 − 1 (0 = 50 CPI, 399 = 20 000 CPI), as the stock DeathAdder V2
/// firmware writes it.
pub fn cpi_to_reg(cpi: u16) -> u16 {
    cpi.clamp(CPI_MIN, CPI_MAX) / CPI_STEP - 1
}

pub struct Paw3399<SPI, D> {
    spi: SPI,
    delay: D,
}

impl<SPI: SpiDevice, D: DelayNs> Paw3399<SPI, D> {
    /// `spi` must drive NCS (P0_14) around each transaction, mode 3, ≤ 10 MHz.
    pub fn new(spi: SPI, delay: D) -> Self {
        Self { spi, delay }
    }

    pub fn release(self) -> (SPI, D) {
        (self.spi, self.delay)
    }

    pub fn write_reg(&mut self, reg: u8, value: u8) -> Result<(), Error<SPI::Error>> {
        self.spi
            .transaction(&mut [Operation::Write(&[reg | 0x80, value])])
            .map_err(Error::Spi)?;
        self.delay.delay_ns(T_AFTER_WRITE_NS);
        Ok(())
    }

    pub fn read_reg(&mut self, reg: u8) -> Result<u8, Error<SPI::Error>> {
        let mut buf = [0u8; 1];
        self.spi
            .transaction(&mut [
                Operation::Write(&[reg & 0x7F]),
                Operation::DelayNs(T_SRAD_NS),
                Operation::Read(&mut buf),
            ])
            .map_err(Error::Spi)?;
        self.delay.delay_ns(T_AFTER_READ_NS);
        Ok(buf[0])
    }

    /// Reads Motion_Burst (6 bytes).
    pub fn read_burst(&mut self) -> Result<MotionBurst, Error<SPI::Error>> {
        let mut buf = [0u8; BURST_LEN];
        self.spi
            .transaction(&mut [
                Operation::Write(&[reg::MOTION_BURST]),
                Operation::DelayNs(T_SRAD_NS),
                Operation::Read(&mut buf),
            ])
            .map_err(Error::Spi)?;
        self.delay.delay_ns(T_BEXIT_NS);
        Ok(MotionBurst::parse(&buf))
    }

    /// Full power-up (`sensor.md` "Power-up sequence", cross-checked with the
    /// PMW3360 DS §7 and the MIT drivers):
    /// NRESET pulse, 50 ms, Power_Up_Reset (0x3A = 0x5A) + 5 ms unless the
    /// script contains its own, replay `script`, 1 ms, poll init status,
    /// read 0x02..=0x06 once.
    ///
    /// Returns [`Error::NoScript`] without touching the sensor if `script` is
    /// empty. A not-ready init status is reported in [`InitReport::ready`],
    /// not as an error, so the caller can decide (and log) what to do.
    ///
    /// `now_us` is a free-running microsecond clock (wrapping), for the
    /// init-status poll's 1 ms cadence.
    pub fn power_up<P: OutputPin>(
        &mut self,
        nreset: &mut P,
        script: &[u8],
        mut now_us: impl FnMut() -> u32,
    ) -> Result<InitReport, Error<SPI::Error>> {
        if script.is_empty() {
            return Err(Error::NoScript);
        }
        if !script.len().is_multiple_of(2) {
            return Err(Error::BadScript);
        }
        let (init, recovery, tail) = split_script(script).ok_or(Error::BadScript)?;

        // VERIFY: open-questions #7 — P0_15 as NRESET.
        nreset.set_low().map_err(|_| Error::Pin)?;
        self.delay.delay_ms(T_RESET_PULSE_MS);
        nreset.set_high().map_err(|_| Error::Pin)?;
        self.delay.delay_ms(T_AFTER_RESET_MS);

        // Software reset as well: P0_15 may not be NRESET (#7), and the
        // family sequence resets via 0x3A *or* NRESET. Skipped if the script
        // carries its own Power_Up_Reset, so it is never applied twice.
        let script_resets = init
            .chunks_exact(2)
            .any(|p| p[0] & 0x7F == reg::POWER_UP_RESET);
        if !script_resets {
            self.write_reg(reg::POWER_UP_RESET, POWER_UP_RESET_VALUE)?;
            self.delay.delay_ms(T_POWER_UP_RESET_MS);
        }

        for pair in init.chunks_exact(2) {
            self.write_reg(pair[0], pair[1])?;
            if pair[0] & 0x7F == reg::POWER_UP_RESET {
                self.delay.delay_ms(T_POWER_UP_RESET_MS);
            }
        }

        // What follows the poll (a recovery if never ready, then the
        // tail) comes from the user's own script, after its marker.
        let mut ready = false;
        let mut polls = 0;
        let mut due = now_us().wrapping_add(T_POLL_US);
        while polls < INIT_STATUS_POLLS {
            while (now_us().wrapping_sub(due) as i32) < 0 {}
            due = due.wrapping_add(T_POLL_US);
            polls += 1;
            if self.read_reg(reg::INIT_STATUS)? == INIT_STATUS_READY {
                ready = true;
                break;
            }
        }
        if !ready {
            for pair in recovery.chunks_exact(2) {
                self.write_reg(pair[0], pair[1])?;
            }
        }
        for pair in tail.chunks_exact(2) {
            self.write_reg(pair[0], pair[1])?;
        }
        // Rest modes off, as the stock firmware does after power-up (the
        // tail may clear the register).
        let perf = self.read_reg(reg::PERFORMANCE)?;
        self.write_reg(reg::PERFORMANCE, perf | PERFORMANCE_AWAKE)?;

        for r in reg::MOTION..=reg::DELTA_Y_H {
            self.read_reg(r)?;
        }
        let product_id = self.read_reg(reg::PRODUCT_ID)?;

        Ok(InitReport {
            pairs: (init.len() + recovery.len() + tail.len()) / 2,
            ready,
            polls,
            product_id,
        })
    }

    /// Enter shutdown (0x3B = 0xB6). Waking requires a full [`power_up`]
    /// (the PAW3395 general DS: "A RESET must be asserted after a shutdown").
    ///
    /// [`power_up`]: Self::power_up
    pub fn shutdown(&mut self) -> Result<(), Error<SPI::Error>> {
        self.write_reg(reg::SHUTDOWN, SHUTDOWN_VALUE)
    }

    /// Sets X and Y resolution (CPI / 50, latched). VERIFY: open-questions #15.
    pub fn set_cpi(&mut self, cpi: u16) -> Result<(), Error<SPI::Error>> {
        self.set_cpi_xy(cpi, cpi)
    }

    /// Sets separate X and Y resolutions. The axes are the sensor's own
    /// (before any orientation swap).
    pub fn set_cpi_xy(&mut self, x: u16, y: u16) -> Result<(), Error<SPI::Error>> {
        let [xl, xh] = cpi_to_reg(x).to_le_bytes();
        let [yl, yh] = cpi_to_reg(y).to_le_bytes();
        self.write_reg(reg::RESOLUTION_X_LOW, xl)?;
        self.write_reg(reg::RESOLUTION_X_HIGH, xh)?;
        self.write_reg(reg::RESOLUTION_Y_LOW, yl)?;
        self.write_reg(reg::RESOLUTION_Y_HIGH, yh)?;
        self.write_reg(reg::SET_RESOLUTION, 0x01)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mock::{MockDelay, MockPin, MockSensor, PinEvent, SpiEvent};

    fn sensor() -> Paw3399<MockSensor, MockDelay> {
        Paw3399::new(MockSensor::default(), MockDelay::default())
    }

    /// A clock that advances 1 µs per reading.
    fn clock() -> impl FnMut() -> u32 {
        let mut t = 0u32;
        move || {
            t = t.wrapping_add(1);
            t
        }
    }

    #[test]
    fn init_status_polls_on_1_ms_deadlines() {
        // A clock that moves in 250 µs steps: each wait overshoots its
        // deadline, but the next deadline is still 1 ms after the last
        // one, so 60 polls end 60 ms (plus one step) after the script.
        let mut t = 0u32;
        let mut s = sensor();
        let mut end = 0;
        let r = s
            .power_up(&mut MockPin::default(), &[0x10, 0x00], || {
                t += 250;
                end = t;
                t
            })
            .unwrap();
        assert_eq!(r.polls, INIT_STATUS_POLLS);
        assert!((60 * T_POLL_US..=60 * T_POLL_US + 500).contains(&(end - 250)), "{end}");
    }

    #[test]
    fn burst_parsing() {
        let b = MotionBurst::parse(&[0x80, 0x3F, 0x01, 0x00, 0xFF, 0xFF]);
        assert_eq!(
            b,
            MotionBurst {
                motion: 0x80,
                observation: 0x3F,
                dx: 1,
                dy: -1
            }
        );
        assert_eq!(b.deltas(), (1, -1));
        let b = MotionBurst::parse(&[0x80, 0, 0x00, 0x80, 0xFF, 0x7F]);
        assert_eq!((b.dx, b.dy), (i16::MIN, i16::MAX));
    }

    #[test]
    fn burst_without_mot_bit_gives_no_motion() {
        let b = MotionBurst::parse(&[0x00, 0, 5, 0, 5, 0]);
        assert_eq!(b.deltas(), (0, 0));
    }

    #[test]
    fn read_burst_uses_motion_burst_register() {
        let mut s = sensor();
        s.spi.burst = [0x80, 0x11, 0x10, 0x00, 0xF0, 0xFF];
        let b = s.read_burst().unwrap();
        assert_eq!(b.deltas(), (16, -16));
        assert_eq!(s.spi.events, [SpiEvent::Burst]);
        assert_eq!(s.spi.address_delays, [T_SRAD_NS]);
    }

    #[test]
    fn write_sets_msb_and_read_clears_it() {
        let mut s = sensor();
        s.write_reg(0x12, 0x34).unwrap();
        assert_eq!(s.read_reg(0x92).unwrap(), 0x34);
        assert_eq!(
            s.spi.events,
            [SpiEvent::Write(0x12, 0x34), SpiEvent::Read(0x12)]
        );
        assert!(s.delay.total_ns >= (T_AFTER_WRITE_NS + T_AFTER_READ_NS) as u64);
    }

    #[test]
    fn power_up_without_script_does_nothing() {
        let mut s = sensor();
        let mut pin = MockPin::default();
        assert_eq!(s.power_up(&mut pin, &[], clock()), Err(Error::NoScript));
        assert!(s.spi.events.is_empty());
        assert!(pin.events.is_empty());
    }

    #[test]
    fn power_up_rejects_odd_script() {
        let mut s = sensor();
        assert_eq!(
            s.power_up(&mut MockPin::default(), &[1, 2, 3], clock()),
            Err(Error::BadScript)
        );
    }

    #[test]
    fn power_up_sequence() {
        let mut s = sensor();
        // init status: not ready twice, then ready
        s.spi
            .read_queue
            .insert(reg::INIT_STATUS, vec![0x00, 0x00, INIT_STATUS_READY]);
        s.spi.regs[reg::PRODUCT_ID as usize] = 0x51;
        let mut pin = MockPin::default();
        let script = [0x7F, 0x05, 0x10, 0x20, 0x7F, 0x00];
        let r = s.power_up(&mut pin, &script, clock()).unwrap();
        assert_eq!(
            r,
            InitReport {
                pairs: 3,
                ready: true,
                polls: 3,
                product_id: 0x51
            }
        );

        assert_eq!(pin.events, [PinEvent::Low, PinEvent::High]);
        let mut expected = vec![
            SpiEvent::Write(reg::POWER_UP_RESET, POWER_UP_RESET_VALUE),
            SpiEvent::Write(0x7F, 0x05),
            SpiEvent::Write(0x10, 0x20),
            SpiEvent::Write(0x7F, 0x00),
            SpiEvent::Read(reg::INIT_STATUS),
            SpiEvent::Read(reg::INIT_STATUS),
            SpiEvent::Read(reg::INIT_STATUS),
            SpiEvent::Read(reg::PERFORMANCE),
            SpiEvent::Write(reg::PERFORMANCE, PERFORMANCE_AWAKE),
        ];
        expected.extend((0x02..=0x06).map(SpiEvent::Read));
        expected.push(SpiEvent::Read(reg::PRODUCT_ID));
        assert_eq!(s.spi.events, expected);
        // reset pulse 1 + 50 ms + 5 ms after 0x3A (the poll waits on the
        // clock, `init_status_polls_on_1_ms_deadlines`)
        assert!(s.delay.total_ns >= 56_000_000);
    }

    #[test]
    fn script_marker_splits_recovery_and_tail_around_the_poll() {
        let script = [0x10, 0x01, SCRIPT_MARK, 1, 0x20, 0x02, 0x30, 0x03];
        assert_eq!(
            split_script(&script),
            Some((&[0x10, 0x01][..], &[0x20, 0x02][..], &[0x30, 0x03][..]))
        );
        assert_eq!(split_script(&[0x10, 0x01]), Some((&[0x10, 0x01][..], &[][..], &[][..])));
        assert_eq!(split_script(&[SCRIPT_MARK, 2, 0x20, 0x02]), None);
        assert_eq!(split_script(&[SCRIPT_MARK, 0, SCRIPT_MARK, 0]), None);

        let writes = |s: &Paw3399<MockSensor, MockDelay>| -> Vec<SpiEvent> {
            s.spi.events.iter().filter(|e| matches!(e, SpiEvent::Write(..))).cloned().collect()
        };
        // Ready: the recovery is skipped, the tail written after the poll.
        let mut s = sensor();
        s.spi.regs[reg::INIT_STATUS as usize] = INIT_STATUS_READY;
        let r = s.power_up(&mut MockPin::default(), &script, clock()).unwrap();
        assert_eq!(r.pairs, 3);
        assert_eq!(
            writes(&s),
            [
                SpiEvent::Write(reg::POWER_UP_RESET, POWER_UP_RESET_VALUE),
                SpiEvent::Write(0x10, 0x01),
                SpiEvent::Write(0x30, 0x03),
                SpiEvent::Write(reg::PERFORMANCE, PERFORMANCE_AWAKE),
            ]
        );
        let poll = s.spi.events.iter().position(|e| *e == SpiEvent::Read(reg::INIT_STATUS)).unwrap();
        let tail = s.spi.events.iter().position(|e| *e == SpiEvent::Write(0x30, 0x03)).unwrap();
        assert!(poll < tail);
        // Never ready: recovery, then tail.
        let mut s = sensor();
        s.power_up(&mut MockPin::default(), &script, clock()).unwrap();
        assert_eq!(writes(&s)[2..4], [SpiEvent::Write(0x20, 0x02), SpiEvent::Write(0x30, 0x03)]);
        // A malformed marker is refused before touching the sensor.
        let mut s = sensor();
        let r = s.power_up(&mut MockPin::default(), &[SCRIPT_MARK, 5], clock());
        assert_eq!(r, Err(Error::BadScript));
        assert!(s.spi.events.is_empty());
    }

    #[test]
    fn power_up_reports_not_ready_after_60_polls() {
        let mut s = sensor();
        let r = s.power_up(&mut MockPin::default(), &[0x10, 0x00], clock()).unwrap();
        assert!(!r.ready);
        assert_eq!(r.polls, INIT_STATUS_POLLS);
    }

    #[test]
    fn script_with_own_power_up_reset_is_not_reset_twice() {
        let mut a = sensor();
        a.spi.regs[reg::INIT_STATUS as usize] = INIT_STATUS_READY;
        a.power_up(&mut MockPin::default(), &[0x10, 0x00], clock()).unwrap();
        let mut b = sensor();
        b.spi.regs[reg::INIT_STATUS as usize] = INIT_STATUS_READY;
        b.power_up(
            &mut MockPin::default(),
            &[reg::POWER_UP_RESET, 0x5A, 0x10, 0x00],
            clock(),
        )
        .unwrap();
        let resets = |e: &[SpiEvent]| {
            e.iter()
                .filter(|x| matches!(x, SpiEvent::Write(r, _) if *r == reg::POWER_UP_RESET))
                .count()
        };
        assert_eq!(resets(&a.spi.events), 1); // driver-issued
                                              // script's own reset, no duplicate
        assert_eq!(resets(&b.spi.events), 1);
        // Same number of writes and exactly one 5 ms post-reset wait in each.
        assert_eq!(a.delay.total_ns, b.delay.total_ns);
    }

    #[test]
    fn shutdown_writes_b6() {
        let mut s = sensor();
        s.shutdown().unwrap();
        assert_eq!(s.spi.events, [SpiEvent::Write(0x3B, 0xB6)]);
    }

    #[test]
    fn motion_register_bits() {
        let b = MotionBurst::parse(&[0x80 | 0x08 | 0x02, 0, 0, 0, 0, 0]);
        assert!(b.has_motion() && b.is_lifted());
        assert_eq!(b.op_mode(), 2);
        let b = MotionBurst::parse(&[0x20, 0, 0, 0, 0, 0]); // PMW3360 reset value
        assert!(!b.has_motion() && !b.is_lifted());
        assert_eq!(b.op_mode(), 0);
    }

    #[test]
    fn cpi_encoding() {
        // value = CPI / 50 - 1 (stock firmware)
        assert_eq!(cpi_to_reg(50), 0);
        assert_eq!(cpi_to_reg(800), 15);
        assert_eq!(cpi_to_reg(1600), 31);
        assert_eq!(cpi_to_reg(6400), 127);
        assert_eq!(cpi_to_reg(20_000), 399);
        assert_eq!(cpi_to_reg(0), 0); // clamped to 50 CPI
        assert_eq!(cpi_to_reg(26_000), 399); // clamped to the PAW3399 maximum
        assert_eq!(cpi_to_reg(825), 15); // rounds down to a 50 CPI step
    }

    #[test]
    fn set_cpi_xy_writes_separate_axes() {
        let mut s = sensor();
        s.set_cpi_xy(800, 20_000).unwrap();
        assert_eq!(
            s.spi.events,
            [
                SpiEvent::Write(0x48, 15),
                SpiEvent::Write(0x49, 0),
                SpiEvent::Write(0x4A, 0x8F),
                SpiEvent::Write(0x4B, 0x01),
                SpiEvent::Write(0x47, 0x01),
            ]
        );
    }

    #[test]
    fn set_cpi_writes_xy_then_latches() {
        let mut s = sensor();
        s.set_cpi(6400).unwrap();
        assert_eq!(
            s.spi.events,
            [
                SpiEvent::Write(0x48, 0x7F),
                SpiEvent::Write(0x49, 0x00),
                SpiEvent::Write(0x4A, 0x7F),
                SpiEvent::Write(0x4B, 0x00),
                SpiEvent::Write(0x47, 0x01),
            ]
        );
    }
}
