//! CTIMER0 as a free-running 1 MHz microsecond counter (UM11071 ch. 15).
//!
//! Provides a monotonic `now_us()` used for the 1 kHz main-loop tick and a
//! cheap, `Copy` [`Delay`] implementing embedded-hal's `DelayNs`.

use crate::pac;
use crate::syscon::{self, Periph};
use embedded_hal::delay::DelayNs;

const TCR_CEN: u32 = 1 << 0;
const TCR_CRST: u32 = 1 << 1;

fn ctimer() -> &'static pac::ctimer0::RegisterBlock {
    // SAFETY: after `start`, only the read-only TC register is accessed.
    unsafe { &*pac::Ctimer0::ptr() }
}

/// Start CTIMER0 counting microseconds. `clk_hz` is the AHB clock (CTIMER
/// is clocked from it) and must be a multiple of 1 MHz.
pub fn start(_t: pac::Ctimer0, clk_hz: u32) -> Delay {
    syscon::enable_and_reset(Periph::Ctimer0);
    let t = ctimer();
    t.tcr().write(|w| unsafe { w.bits(TCR_CRST) });
    t.pr().write(|w| unsafe { w.bits(clk_hz / 1_000_000 - 1) });
    t.mcr().write(|w| unsafe { w.bits(0) });
    t.ctcr().write(|w| unsafe { w.bits(0) }); // timer mode
    t.tcr().write(|w| unsafe { w.bits(TCR_CEN) });
    Delay { _private: () }
}

/// Microseconds since [`start`] (wraps every ~71.6 minutes; use wrapping
/// arithmetic).
#[inline]
pub fn now_us() -> u32 {
    ctimer().tc().read().bits()
}

/// Busy-wait delay based on the running CTIMER0.
#[derive(Clone, Copy, Debug)]
pub struct Delay {
    _private: (),
}

impl Delay {
    /// Busy-wait `us` microseconds (at least; resolution 1 µs).
    pub fn wait_us(&self, us: u32) {
        let start = now_us();
        // +1 so that a partially elapsed first tick never shortens the wait.
        while now_us().wrapping_sub(start) < us.saturating_add(1) {}
    }
}

impl DelayNs for Delay {
    fn delay_ns(&mut self, ns: u32) {
        self.wait_us(ns.div_ceil(1000));
    }
    fn delay_us(&mut self, us: u32) {
        self.wait_us(us);
    }
    fn delay_ms(&mut self, ms: u32) {
        for _ in 0..ms {
            self.wait_us(1000);
        }
    }
}
