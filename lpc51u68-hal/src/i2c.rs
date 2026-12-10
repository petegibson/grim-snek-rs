//! Flexcomm I2C master (UM11071 ch. 24), polled, with an embedded-hal 1.0
//! [`I2c`] implementation.

use crate::pac;
use crate::syscon::{self, FlexcommClock, Periph};
use embedded_hal::i2c::{self, ErrorKind, ErrorType, I2c, NoAcknowledgeSource, Operation};

// CFG
const CFG_MSTEN: u32 = 1 << 0;
// STAT
const STAT_MSTPENDING: u32 = 1 << 0;
const STAT_MSTSTATE_SHIFT: u32 = 1;
const STAT_MSTARBLOSS: u32 = 1 << 4;
const STAT_MSTSTSTPERR: u32 = 1 << 6;
// MSTCTL
const MSTCTL_CONTINUE: u32 = 1 << 0;
const MSTCTL_START: u32 = 1 << 1;
const MSTCTL_STOP: u32 = 1 << 2;
/// PSELID.PERSEL = I2C.
const PERSEL_I2C: u32 = 3;

// MSTSTATE values
const ST_IDLE: u32 = 0;
const ST_RX_READY: u32 = 1;
const ST_TX_READY: u32 = 2;
const ST_NACK_ADDR: u32 = 3;
const ST_NACK_DATA: u32 = 4;

/// Polling iterations before giving up on a bus state change. At 96 MHz this
/// is several ms, far longer than one byte at 400 kHz (~23 µs).
const TIMEOUT: u32 = 200_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    NackAddress,
    NackData,
    ArbitrationLoss,
    Bus,
    Timeout,
}

impl i2c::Error for Error {
    fn kind(&self) -> ErrorKind {
        match self {
            Error::NackAddress => ErrorKind::NoAcknowledge(NoAcknowledgeSource::Address),
            Error::NackData => ErrorKind::NoAcknowledge(NoAcknowledgeSource::Data),
            Error::ArbitrationLoss => ErrorKind::ArbitrationLoss,
            Error::Bus => ErrorKind::Bus,
            Error::Timeout => ErrorKind::Other,
        }
    }
}

pub struct I2cMaster {
    rb: &'static pac::i2c0::RegisterBlock,
}

impl I2cMaster {
    /// Flexcomm 4 as I2C master at 400 kHz from fro_12m:
    /// CLKDIV = 2 -> 4 MHz; SCL low 6 clocks (1.5 µs >= tLOW 1.3 µs),
    /// high 4 clocks (1.0 µs >= tHIGH 0.6 µs) -> 400 kHz.
    ///
    /// Pins (P0_25 SCL, P0_26 SDA) must be FUNC1 with I2C pad mode in IOCON.
    pub fn flexcomm4_400khz(_fc: pac::Flexcomm4, _i2c: pac::I2c4) -> Self {
        syscon::set_flexcomm_clock(4, FlexcommClock::Fro12M);
        syscon::enable_and_reset(Periph::Flexcomm4);
        // SAFETY: we own Flexcomm4 / I2c4 (consumed above).
        let fc = unsafe { &*pac::Flexcomm4::ptr() };
        fc.pselid().write(|w| unsafe { w.bits(PERSEL_I2C) });
        let rb = unsafe { &*pac::I2c4::ptr() };
        rb.cfg().write(|w| unsafe { w.bits(0) });
        rb.clkdiv().write(|w| unsafe { w.bits(2) });
        // MSTSCLLOW (bits 2:0) = 4 -> 6 clocks; MSTSCLHIGH (bits 6:4) = 2 -> 4 clocks.
        rb.msttime().write(|w| unsafe { w.bits(4 | (2 << 4)) });
        rb.cfg().write(|w| unsafe { w.bits(CFG_MSTEN) });
        Self { rb }
    }

    fn wait(&self) -> Result<u32, Error> {
        for _ in 0..TIMEOUT {
            let st = self.rb.stat().read().bits();
            if st & STAT_MSTARBLOSS != 0 {
                self.rb.stat().write(|w| unsafe { w.bits(STAT_MSTARBLOSS) });
                return Err(Error::ArbitrationLoss);
            }
            if st & STAT_MSTSTSTPERR != 0 {
                self.rb
                    .stat()
                    .write(|w| unsafe { w.bits(STAT_MSTSTSTPERR) });
                return Err(Error::Bus);
            }
            if st & STAT_MSTPENDING != 0 {
                return Ok((st >> STAT_MSTSTATE_SHIFT) & 0x7);
            }
        }
        Err(Error::Timeout)
    }

    fn ctl(&self, v: u32) {
        self.rb.mstctl().write(|w| unsafe { w.bits(v) });
    }

    fn stop(&self) {
        self.ctl(MSTCTL_STOP);
        let _ = self.wait();
    }

    fn start(&self, addr: u8, read: bool) -> Result<(), Error> {
        self.rb
            .mstdat()
            .write(|w| unsafe { w.bits(((addr as u32) << 1) | read as u32) });
        self.ctl(MSTCTL_START);
        match self.wait()? {
            ST_NACK_ADDR => Err(Error::NackAddress),
            ST_TX_READY if !read => Ok(()),
            ST_RX_READY if read => Ok(()),
            _ => Err(Error::Bus),
        }
    }

    fn run(&mut self, addr: u8, ops: &mut [Operation<'_>]) -> Result<(), Error> {
        let st = self.wait()?;
        if st != ST_IDLE {
            return Err(Error::Bus);
        }
        let n = ops.len();
        let mut prev_read: Option<bool> = None;
        for i in 0..n {
            let is_read = matches!(ops[i], Operation::Read(_));
            let next_is_read = i + 1 < n && matches!(ops[i + 1], Operation::Read(_));
            if prev_read != Some(is_read) {
                self.start(addr, is_read)?;
            }
            prev_read = Some(is_read);
            match &mut ops[i] {
                Operation::Write(buf) => {
                    for &b in buf.iter() {
                        self.rb.mstdat().write(|w| unsafe { w.bits(b as u32) });
                        self.ctl(MSTCTL_CONTINUE);
                        match self.wait()? {
                            ST_TX_READY => {}
                            ST_NACK_DATA => return Err(Error::NackData),
                            _ => return Err(Error::Bus),
                        }
                    }
                }
                Operation::Read(buf) => {
                    let len = buf.len();
                    for (j, b) in buf.iter_mut().enumerate() {
                        *b = self.rb.mstdat().read().bits() as u8;
                        // ACK and fetch another byte only if more are wanted
                        // without a direction change. Otherwise the next
                        // START/STOP NACKs the last byte.
                        if j + 1 < len || next_is_read {
                            self.ctl(MSTCTL_CONTINUE);
                            if self.wait()? != ST_RX_READY {
                                return Err(Error::Bus);
                            }
                        }
                    }
                }
            }
        }
        Ok(())
    }
}

impl ErrorType for I2cMaster {
    type Error = Error;
}

impl I2c for I2cMaster {
    fn transaction(&mut self, address: u8, operations: &mut [Operation<'_>]) -> Result<(), Error> {
        let r = self.run(address, operations);
        if r != Err(Error::Timeout) {
            self.stop();
        }
        r
    }
}
