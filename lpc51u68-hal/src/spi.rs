//! Flexcomm SPI master (UM11071 ch. 25), polled, 8-bit frames, with a GPIO
//! chip-select [`SpiDevice`] wrapper.

use core::convert::Infallible;

use crate::pac;
use crate::syscon::{self, FlexcommClock, Periph};
use embedded_hal::delay::DelayNs;
use embedded_hal::digital::OutputPin;
use embedded_hal::spi::{self, ErrorType, Operation, SpiBus, SpiDevice};

// CFG
const CFG_ENABLE: u32 = 1 << 0;
const CFG_MASTER: u32 = 1 << 2;
const CFG_CPHA: u32 = 1 << 4;
const CFG_CPOL: u32 = 1 << 5;
// FIFOCFG
const FIFOCFG_ENABLETX: u32 = 1 << 0;
const FIFOCFG_ENABLERX: u32 = 1 << 1;
const FIFOCFG_EMPTYTX: u32 = 1 << 16;
const FIFOCFG_EMPTYRX: u32 = 1 << 17;
// FIFOSTAT
const FIFOSTAT_TXERR: u32 = 1 << 0;
const FIFOSTAT_RXERR: u32 = 1 << 1;
const FIFOSTAT_TXNOTFULL: u32 = 1 << 5;
const FIFOSTAT_RXNOTEMPTY: u32 = 1 << 6;
// FIFOWR control bits: all four hardware SSELs deasserted (we use a GPIO CS),
// LEN = 7 -> 8-bit frame.
const FIFOWR_CTRL: u32 = (0xF << 16) | (7 << 24);
/// PSELID.PERSEL = SPI.
const PERSEL_SPI: u32 = 2;

/// SPI clock mode.
#[derive(Clone, Copy, Debug)]
pub enum Mode {
    Mode0,
    Mode3,
}

pub struct Spi {
    rb: &'static pac::spi0::RegisterBlock,
}

impl Spi {
    /// Flexcomm 3 as SPI master. Function clock is fro_hf (96 MHz); `sck_hz`
    /// is rounded down to 96 MHz / n. 8 MHz is exact (n = 12).
    ///
    /// Pins (P0_11 SCK, P0_12 MOSI, P0_13 MISO) must be set to FUNC1 in IOCON.
    ///
    /// VERIFY: open-questions #14 — 96 MHz Flexcomm clock and SPI with all
    /// hardware SSELs deasserted.
    pub fn flexcomm3(_fc: pac::Flexcomm3, _spi: pac::Spi3, mode: Mode, sck_hz: u32) -> Self {
        syscon::set_flexcomm_clock(3, FlexcommClock::FroHf);
        syscon::enable_and_reset(Periph::Flexcomm3);
        // SAFETY: we own Flexcomm3 / Spi3 (consumed above).
        let fc = unsafe { &*pac::Flexcomm3::ptr() };
        fc.pselid().write(|w| unsafe { w.bits(PERSEL_SPI) });
        let rb = unsafe { &*pac::Spi3::ptr() };

        let fclk = crate::clocks::MAIN_CLOCK_HZ;
        let div = fclk.div_ceil(sck_hz.max(1)).clamp(1, 0x1_0000) - 1;
        rb.cfg().write(|w| unsafe { w.bits(0) });
        rb.div().write(|w| unsafe { w.bits(div) });
        rb.fifocfg().write(|w| unsafe {
            w.bits(FIFOCFG_ENABLETX | FIFOCFG_ENABLERX | FIFOCFG_EMPTYTX | FIFOCFG_EMPTYRX)
        });
        let pol = match mode {
            Mode::Mode0 => 0,
            Mode::Mode3 => CFG_CPOL | CFG_CPHA,
        };
        rb.cfg()
            .write(|w| unsafe { w.bits(CFG_ENABLE | CFG_MASTER | pol) });
        Self { rb }
    }

    /// Full-duplex single byte.
    #[inline]
    fn xfer(&mut self, out: u8) -> u8 {
        while self.rb.fifostat().read().bits() & FIFOSTAT_TXNOTFULL == 0 {}
        self.rb
            .fifowr()
            .write(|w| unsafe { w.bits(out as u32 | FIFOWR_CTRL) });
        while self.rb.fifostat().read().bits() & FIFOSTAT_RXNOTEMPTY == 0 {}
        let v = self.rb.fiford().read().bits() as u8;
        // Clear sticky errors (cannot normally happen with this lock-step use).
        let st = self.rb.fifostat().read().bits();
        if st & (FIFOSTAT_TXERR | FIFOSTAT_RXERR) != 0 {
            self.rb
                .fifostat()
                .write(|w| unsafe { w.bits(FIFOSTAT_TXERR | FIFOSTAT_RXERR) });
        }
        v
    }
}

impl ErrorType for Spi {
    type Error = Infallible;
}

impl SpiBus<u8> for Spi {
    fn read(&mut self, words: &mut [u8]) -> Result<(), Infallible> {
        for w in words {
            *w = self.xfer(0);
        }
        Ok(())
    }
    fn write(&mut self, words: &[u8]) -> Result<(), Infallible> {
        for &w in words {
            self.xfer(w);
        }
        Ok(())
    }
    fn transfer(&mut self, read: &mut [u8], write: &[u8]) -> Result<(), Infallible> {
        let n = read.len().max(write.len());
        for i in 0..n {
            let v = self.xfer(write.get(i).copied().unwrap_or(0));
            if let Some(r) = read.get_mut(i) {
                *r = v;
            }
        }
        Ok(())
    }
    fn transfer_in_place(&mut self, words: &mut [u8]) -> Result<(), Infallible> {
        for w in words {
            *w = self.xfer(*w);
        }
        Ok(())
    }
    fn flush(&mut self) -> Result<(), Infallible> {
        // xfer() waits for each received byte, so the bus is idle here.
        Ok(())
    }
}

/// An exclusive SPI device: bus + GPIO chip select (active low) + delay for
/// `Operation::DelayNs`.
pub struct CsDevice<BUS, CS, D> {
    bus: BUS,
    cs: CS,
    delay: D,
}

impl<BUS, CS: OutputPin, D> CsDevice<BUS, CS, D> {
    /// `cs` should already be configured as an output, idle high.
    pub fn new(bus: BUS, cs: CS, delay: D) -> Self {
        Self { bus, cs, delay }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CsError {
    Bus,
    Cs,
}

impl spi::Error for CsError {
    fn kind(&self) -> spi::ErrorKind {
        match self {
            CsError::Bus => spi::ErrorKind::Other,
            CsError::Cs => spi::ErrorKind::ChipSelectFault,
        }
    }
}

impl<BUS, CS, D> ErrorType for CsDevice<BUS, CS, D> {
    type Error = CsError;
}

impl<BUS: SpiBus<u8>, CS: OutputPin, D: DelayNs> SpiDevice<u8> for CsDevice<BUS, CS, D> {
    fn transaction(&mut self, ops: &mut [Operation<'_, u8>]) -> Result<(), CsError> {
        self.cs.set_low().map_err(|_| CsError::Cs)?;
        // tNCS-SCLK >= 120 ns
        self.delay.delay_ns(200);
        let mut res = Ok(());
        for op in ops.iter_mut() {
            let r = match op {
                Operation::Read(b) => self.bus.read(b),
                Operation::Write(b) => self.bus.write(b),
                Operation::Transfer(r, w) => self.bus.transfer(r, w),
                Operation::TransferInPlace(b) => self.bus.transfer_in_place(b),
                Operation::DelayNs(ns) => {
                    let _ = self.bus.flush();
                    self.delay.delay_ns(*ns);
                    Ok(())
                }
            };
            if r.is_err() {
                res = Err(CsError::Bus);
                break;
            }
        }
        let _ = self.bus.flush();
        // tSCLK-NCS: >= 1 µs after a write's last clock (120 ns for reads);
        // the longer for both.
        self.delay.delay_ns(1000);
        self.cs.set_high().map_err(|_| CsError::Cs)?;
        res
    }
}
