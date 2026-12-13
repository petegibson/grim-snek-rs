//! Flexcomm I2C master (UM11071 ch. 24), polled, with an embedded-hal 1.0
//! [`I2c`] implementation, and non-blocking writes ([`I2cMaster::start_write`],
//! [`I2cMaster::poll`]): while the master waits for its next byte it holds
//! SCL low, so the bus simply pauses between polls.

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

/// Room for the messages of one non-blocking write, in bytes.
pub const WRITE_MAX: usize = 48;
/// Messages per non-blocking write.
pub const WRITE_MSGS: usize = 4;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    /// Waiting for the bus to be idle, then START the next message.
    Start,
    /// Sending the message's bytes; then STOP.
    Send,
    /// STOP sent; waiting for idle.
    Stop,
}

/// A non-blocking write in progress.
#[derive(Clone, Copy)]
struct Tx {
    addr: u8,
    buf: [u8; WRITE_MAX],
    /// End of each message in `buf`.
    ends: [u8; WRITE_MSGS],
    msgs: u8,
    msg: u8,
    pos: u8,
    phase: Phase,
    err: Option<Error>,
}

/// State of a non-blocking write ([`I2cMaster::poll`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Poll {
    /// None in progress.
    Idle,
    Busy,
    /// Just finished.
    Done(Result<(), Error>),
}

pub struct I2cMaster {
    rb: &'static pac::i2c0::RegisterBlock,
    tx: Option<Tx>,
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
        Self { rb, tx: None }
    }

    /// Starts writing `msgs` to `addr`, each message its own START…STOP;
    /// [`Self::poll`] carries it on. `Err(Error::Bus)` if a write is still in
    /// progress or the messages do not fit ([`WRITE_MAX`], [`WRITE_MSGS`]).
    pub fn start_write<'a>(
        &mut self,
        addr: u8,
        msgs: impl IntoIterator<Item = &'a [u8]>,
    ) -> Result<(), Error> {
        if self.tx.is_some() {
            return Err(Error::Bus);
        }
        let mut tx = Tx {
            addr,
            buf: [0; WRITE_MAX],
            ends: [0; WRITE_MSGS],
            msgs: 0,
            msg: 0,
            pos: 0,
            phase: Phase::Start,
            err: None,
        };
        let mut end = 0;
        for m in msgs {
            if usize::from(tx.msgs) == WRITE_MSGS || end + m.len() > WRITE_MAX {
                return Err(Error::Bus);
            }
            tx.buf[end..end + m.len()].copy_from_slice(m);
            end += m.len();
            tx.ends[usize::from(tx.msgs)] = end as u8;
            tx.msgs += 1;
        }
        if tx.msgs > 0 {
            self.tx = Some(tx);
        }
        Ok(())
    }

    /// A non-blocking write is in progress.
    pub fn busy(&self) -> bool {
        self.tx.is_some()
    }

    /// Gives up on the non-blocking write in progress, if any.
    pub fn abort(&mut self) {
        if self.tx.take().is_some() {
            self.ctl(MSTCTL_STOP);
        }
    }

    /// Carries a non-blocking write on by at most one step; call often.
    pub fn poll(&mut self) -> Poll {
        let Some(mut tx) = self.tx.take() else {
            return Poll::Idle;
        };
        let st = self.rb.stat().read().bits();
        let fatal = if st & STAT_MSTARBLOSS != 0 {
            Some(Error::ArbitrationLoss)
        } else if st & STAT_MSTSTSTPERR != 0 {
            Some(Error::Bus)
        } else {
            None
        };
        if let Some(e) = fatal {
            self.rb
                .stat()
                .write(|w| unsafe { w.bits(STAT_MSTARBLOSS | STAT_MSTSTSTPERR) });
            self.ctl(MSTCTL_STOP);
            return Poll::Done(Err(e));
        }
        if st & STAT_MSTPENDING == 0 {
            self.tx = Some(tx);
            return Poll::Busy;
        }
        let state = (st >> STAT_MSTSTATE_SHIFT) & 0x7;
        match (tx.phase, state) {
            (Phase::Start, ST_IDLE) => {
                self.rb
                    .mstdat()
                    .write(|w| unsafe { w.bits(u32::from(tx.addr) << 1) });
                self.ctl(MSTCTL_START);
                tx.phase = Phase::Send;
            }
            (Phase::Send, ST_TX_READY) => {
                if tx.pos < tx.ends[usize::from(tx.msg)] {
                    let b = tx.buf[usize::from(tx.pos)];
                    self.rb.mstdat().write(|w| unsafe { w.bits(u32::from(b)) });
                    self.ctl(MSTCTL_CONTINUE);
                    tx.pos += 1;
                } else {
                    self.ctl(MSTCTL_STOP);
                    tx.phase = Phase::Stop;
                }
            }
            (Phase::Send, ST_NACK_ADDR | ST_NACK_DATA) => {
                tx.err = Some(if state == ST_NACK_ADDR {
                    Error::NackAddress
                } else {
                    Error::NackData
                });
                self.ctl(MSTCTL_STOP);
                tx.phase = Phase::Stop;
            }
            (Phase::Stop, ST_IDLE) => {
                tx.msg += 1;
                if let Some(e) = tx.err {
                    return Poll::Done(Err(e));
                }
                if tx.msg == tx.msgs {
                    return Poll::Done(Ok(()));
                }
                tx.pos = tx.ends[usize::from(tx.msg - 1)];
                tx.phase = Phase::Start;
            }
            _ => {
                self.ctl(MSTCTL_STOP);
                return Poll::Done(Err(Error::Bus));
            }
        }
        self.tx = Some(tx);
        Poll::Busy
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
        if self.tx.is_some() {
            return Err(Error::Bus);
        }
        let r = self.run(address, operations);
        if r != Err(Error::Timeout) {
            self.stop();
        }
        r
    }
}
