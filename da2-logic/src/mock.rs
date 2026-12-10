//! Test doubles for embedded-hal traits (host tests only).

use std::collections::HashMap;

use embedded_hal::delay::DelayNs;
use embedded_hal::digital::{self, OutputPin};
use embedded_hal::i2c::{self, I2c};
use embedded_hal::spi::{self, Operation, SpiDevice};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MockError;

impl i2c::Error for MockError {
    fn kind(&self) -> i2c::ErrorKind {
        i2c::ErrorKind::NoAcknowledge(i2c::NoAcknowledgeSource::Address)
    }
}
impl spi::Error for MockError {
    fn kind(&self) -> spi::ErrorKind {
        spi::ErrorKind::Other
    }
}
impl digital::Error for MockError {
    fn kind(&self) -> digital::ErrorKind {
        digital::ErrorKind::Other
    }
}

/// Accumulates requested delay.
#[derive(Default)]
pub struct MockDelay {
    pub total_ns: u64,
}

impl DelayNs for MockDelay {
    fn delay_ns(&mut self, ns: u32) {
        self.total_ns += ns as u64;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PinEvent {
    Low,
    High,
}

#[derive(Default)]
pub struct MockPin {
    pub events: Vec<PinEvent>,
}

impl digital::ErrorType for MockPin {
    type Error = MockError;
}

impl OutputPin for MockPin {
    fn set_low(&mut self) -> Result<(), MockError> {
        self.events.push(PinEvent::Low);
        Ok(())
    }
    fn set_high(&mut self) -> Result<(), MockError> {
        self.events.push(PinEvent::High);
        Ok(())
    }
}

/// Records every write as `(address, bytes)`.
#[derive(Default)]
pub struct MockI2c {
    pub writes: Vec<(u8, Vec<u8>)>,
    pub fail: bool,
}

impl i2c::ErrorType for MockI2c {
    type Error = MockError;
}

impl I2c for MockI2c {
    fn transaction(
        &mut self,
        address: u8,
        ops: &mut [i2c::Operation<'_>],
    ) -> Result<(), MockError> {
        if self.fail {
            return Err(MockError);
        }
        for op in ops {
            match op {
                i2c::Operation::Write(b) => self.writes.push((address, b.to_vec())),
                i2c::Operation::Read(b) => b.fill(0),
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpiEvent {
    Write(u8, u8),
    Read(u8),
    Burst,
}

/// A register-file model of a PixArt-style sensor:
/// * `[addr | 0x80, value]` writes a register;
/// * `[addr]`, delay, read(1) reads it (from `read_queue` first, else `regs`);
/// * `[0x16]`, delay, read(n) returns `burst`.
pub struct MockSensor {
    pub regs: [u8; 128],
    pub read_queue: HashMap<u8, Vec<u8>>,
    pub burst: [u8; 6],
    pub events: Vec<SpiEvent>,
    /// Delays seen between address and data phases.
    pub address_delays: Vec<u32>,
}

impl Default for MockSensor {
    fn default() -> Self {
        Self {
            regs: [0; 128],
            read_queue: HashMap::new(),
            burst: [0; 6],
            events: Vec::new(),
            address_delays: Vec::new(),
        }
    }
}

impl spi::ErrorType for MockSensor {
    type Error = MockError;
}

impl SpiDevice for MockSensor {
    fn transaction(&mut self, ops: &mut [Operation<'_, u8>]) -> Result<(), MockError> {
        let mut addr: Option<u8> = None;
        for op in ops.iter_mut() {
            match op {
                Operation::Write(bytes) => {
                    let a = bytes[0];
                    if a & 0x80 != 0 {
                        assert_eq!(bytes.len(), 2, "write must be [addr, value]");
                        self.regs[(a & 0x7F) as usize] = bytes[1];
                        self.events.push(SpiEvent::Write(a & 0x7F, bytes[1]));
                    } else {
                        assert_eq!(bytes.len(), 1, "read address phase is one byte");
                        addr = Some(a);
                    }
                }
                Operation::DelayNs(ns) => self.address_delays.push(*ns),
                Operation::Read(buf) => {
                    let a = addr.expect("read without address");
                    if a == 0x16 {
                        self.events.push(SpiEvent::Burst);
                        buf.copy_from_slice(&self.burst[..buf.len()]);
                    } else {
                        self.events.push(SpiEvent::Read(a));
                        let q = self.read_queue.get_mut(&a).filter(|q| !q.is_empty());
                        buf[0] = match q {
                            Some(q) => q.remove(0),
                            None => self.regs[a as usize],
                        };
                    }
                }
                _ => panic!("unexpected SPI operation"),
            }
        }
        Ok(())
    }
}
