//! GPIO pins (UM11071 ch. 10) with embedded-hal 1.0 traits.
//!
//! Uses the port-wide SET/CLR/DIRSET/DIRCLR registers, which are
//! write-1-to-act, so independent `Pin` handles never race each other.

use core::convert::Infallible;

use crate::pac;
use embedded_hal::digital::{ErrorType, InputPin, OutputPin, StatefulOutputPin};

fn gpio() -> &'static pac::gpio::RegisterBlock {
    // SAFETY: only atomic set/clear registers and read-only PIN are used.
    unsafe { &*pac::Gpio::ptr() }
}

/// A GPIO pin `P<port>_<pin>`. Direction is set with [`Pin::into_output`] /
/// [`Pin::into_input`]; IOCON must be configured separately.
#[derive(Debug)]
pub struct Pin {
    port: u8,
    pin: u8,
}

impl Pin {
    /// # Safety
    /// The caller must make sure only one `Pin` exists per physical pin (or
    /// that sharing is harmless).
    pub const unsafe fn new(port: u8, pin: u8) -> Self {
        Self { port, pin }
    }

    pub fn port(&self) -> u8 {
        self.port
    }
    pub fn pin(&self) -> u8 {
        self.pin
    }

    fn mask(&self) -> u32 {
        1 << self.pin
    }

    /// Set the output level, then switch the pin to output (no glitch).
    pub fn into_output(self, high: bool) -> Self {
        if high {
            gpio()
                .set(self.port as usize)
                .write(|w| unsafe { w.bits(self.mask()) });
        } else {
            gpio()
                .clr(self.port as usize)
                .write(|w| unsafe { w.bits(self.mask()) });
        }
        gpio()
            .dirset(self.port as usize)
            .write(|w| unsafe { w.bits(self.mask()) });
        self
    }

    pub fn into_input(self) -> Self {
        gpio()
            .dirclr(self.port as usize)
            .write(|w| unsafe { w.bits(self.mask()) });
        self
    }

    /// Raw pin level.
    #[inline]
    pub fn read(&self) -> bool {
        gpio().pin(self.port as usize).read().bits() & self.mask() != 0
    }

    #[inline]
    pub fn write(&mut self, high: bool) {
        if high {
            gpio()
                .set(self.port as usize)
                .write(|w| unsafe { w.bits(self.mask()) });
        } else {
            gpio()
                .clr(self.port as usize)
                .write(|w| unsafe { w.bits(self.mask()) });
        }
    }
}

/// Read a whole port at once (for sampling several buttons coherently).
#[inline]
pub fn read_port(port: u8) -> u32 {
    gpio().pin(port as usize).read().bits()
}

impl ErrorType for Pin {
    type Error = Infallible;
}

impl OutputPin for Pin {
    fn set_low(&mut self) -> Result<(), Infallible> {
        self.write(false);
        Ok(())
    }
    fn set_high(&mut self) -> Result<(), Infallible> {
        self.write(true);
        Ok(())
    }
}

impl StatefulOutputPin for Pin {
    fn is_set_high(&mut self) -> Result<bool, Infallible> {
        // SET reads back the output latch.
        Ok(gpio().set(self.port as usize).read().bits() & self.mask() != 0)
    }
    fn is_set_low(&mut self) -> Result<bool, Infallible> {
        self.is_set_high().map(|h| !h)
    }
}

impl InputPin for Pin {
    fn is_high(&mut self) -> Result<bool, Infallible> {
        Ok(self.read())
    }
    fn is_low(&mut self) -> Result<bool, Infallible> {
        Ok(!self.read())
    }
}
