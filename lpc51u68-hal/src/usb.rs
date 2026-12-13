//! `usb-device` bus driver for the LPC51U68 USB0 full-speed device
//! controller (UM11071 ch. 22, NXP "LPC IP3511" USB FS IP).
//!
//! Written for this project; the structure and the hardware quirks follow
//! `lpc55-hal` 0.7.1 (`src/drivers/usbd*.rs`, Apache-2.0 OR MIT), which drives
//! the same IP on the LPC55S6x. Register bits were checked against the
//! LPC51U68 SDK header `PERI_USB.h` (BSD-3-Clause).
//!
//! Design:
//! * Polled (no interrupt handler); `UsbDevice::poll` is called from the main
//!   loop. INTEN is still set so an interrupt-driven variant is easy.
//! * Single-buffered endpoints, 5 logical endpoints (EP0 control + EP1..EP4),
//!   64-byte buffer per direction, all in one static block in SRAM0.
//!
//! Endpoint command/status list (UM11071 §22.7.3), one 32-bit entry per
//! buffer, 256-byte aligned:
//!
//! ```text
//! [0] EP0 OUT   [1] SETUP     [2] EP0 IN    [3] reserved
//! [4] EP1 OUT0  [5] EP1 OUT1  [6] EP1 IN0   [7] EP1 IN1   ... up to EP4
//! ```
//!
//! Entry bits: A(31) active, D(30) disabled, S(29) stall, TR(28) toggle
//! reset, RF/TV(27) toggle value, T(26) type (iso), NBytes(25:16),
//! address offset(15:0) = buffer address bits 21:6 relative to DATABUFSTART.

use core::cell::UnsafeCell;
use core::ptr::{addr_of_mut, read_volatile, write_volatile};

use crate::pac;
use usb_device::bus::{PollResult, UsbBusAllocator};
use usb_device::endpoint::{EndpointAddress, EndpointType};
use usb_device::{Result, UsbDirection, UsbError};

pub const NUM_ENDPOINTS: usize = 5;
const BUF_SIZE: usize = 64;

// DEVCMDSTAT (PERI_USB.h)
const DEV_ADDR_MASK: u32 = 0x7F;
const DEV_EN: u32 = 1 << 7;
const SETUP: u32 = 1 << 8;
const DCON: u32 = 1 << 16;
const DSUS: u32 = 1 << 17;
const DCON_C: u32 = 1 << 24;
const DSUS_C: u32 = 1 << 25;
const DRES_C: u32 = 1 << 26;
/// Write-1-to-clear bits that must be written as 0 in read-modify-write.
const DEVCMDSTAT_W1C: u32 = SETUP | DCON_C | DSUS_C | DRES_C;

// INTSTAT / INTEN
const INT_FRAME: u32 = 1 << 30;
const INT_DEV: u32 = 1 << 31;
const INT_EP_ALL: u32 = (1 << (2 * NUM_ENDPOINTS)) - 1;

// Endpoint list entry bits
const EP_A: u32 = 1 << 31;
const EP_D: u32 = 1 << 30;
const EP_S: u32 = 1 << 29;
const EP_TR: u32 = 1 << 28;
const EP_NBYTES_SHIFT: u32 = 16;
const EP_NBYTES_MASK: u32 = 0x3FF << EP_NBYTES_SHIFT;

#[repr(C, align(64))]
struct Buf([u8; BUF_SIZE]);

/// All memory the USB controller DMAs into. Lives in `.bss` (SRAM0).
/// VERIFY: open-questions #17 — USB0 bus-master access to SRAM0.
#[repr(C, align(256))]
struct UsbRam {
    list: [u32; 4 * NUM_ENDPOINTS],
    setup: Buf,
    /// [ep][0 = OUT, 1 = IN]
    bufs: [[Buf; 2]; NUM_ENDPOINTS],
}

struct RamCell(UnsafeCell<UsbRam>);
// SAFETY: only accessed through raw pointers by the single `UsbBus`, which
// exists at most once because it consumes the `Usb0` peripheral singleton.
unsafe impl Sync for RamCell {}

static USB_RAM: RamCell = RamCell(UnsafeCell::new(UsbRam {
    list: [0; 4 * NUM_ENDPOINTS],
    setup: Buf([0; BUF_SIZE]),
    bufs: [const { [const { Buf([0; BUF_SIZE]) }; 2] }; NUM_ENDPOINTS],
}));

fn ram() -> *mut UsbRam {
    USB_RAM.0.get()
}

fn list_idx(ep: usize, dir: UsbDirection) -> usize {
    match dir {
        UsbDirection::Out => 4 * ep,
        UsbDirection::In => 4 * ep + 2,
    }
}

fn entry_ptr(i: usize) -> *mut u32 {
    // SAFETY: in-bounds pointer into the static list.
    unsafe { addr_of_mut!((*ram()).list).cast::<u32>().add(i) }
}

fn rd_entry(i: usize) -> u32 {
    unsafe { read_volatile(entry_ptr(i)) }
}

fn wr_entry(i: usize, v: u32) {
    unsafe { write_volatile(entry_ptr(i), v) }
}

fn buf_ptr(ep: usize, dir: UsbDirection) -> *mut u8 {
    let d = match dir {
        UsbDirection::Out => 0,
        UsbDirection::In => 1,
    };
    unsafe { addr_of_mut!((*ram()).bufs[ep][d]).cast::<u8>() }
}

fn setup_ptr() -> *mut u8 {
    unsafe { addr_of_mut!((*ram()).setup).cast::<u8>() }
}

/// Address offset field for a buffer.
fn offset(p: *mut u8) -> u32 {
    ((p as u32) >> 6) & 0xFFFF
}

fn regs() -> &'static pac::usb0::RegisterBlock {
    // SAFETY: owned by `UsbBus` (constructed from the `Usb0` singleton).
    unsafe { &*pac::Usb0::ptr() }
}

/// Read-modify-write DEVCMDSTAT without accidentally clearing W1C flags.
fn devcmdstat_update(clear: u32, set: u32) {
    regs()
        .devcmdstat()
        .modify(|r, w| unsafe { w.bits(((r.bits() & !DEVCMDSTAT_W1C) & !clear) | set) });
}

fn devcmdstat_clear_flags(flags: u32) {
    regs()
        .devcmdstat()
        .modify(|r, w| unsafe { w.bits((r.bits() & !DEVCMDSTAT_W1C) | (flags & DEVCMDSTAT_W1C)) });
}

#[derive(Clone, Copy, Default)]
struct EpConfig {
    out_size: Option<u16>,
    in_size: Option<u16>,
    ep_type: Option<EndpointType>,
}

/// The USB0 device bus. Create with [`UsbBus::new`] after
/// [`crate::clocks::enable_usb_clock`] and with P1_6 set to USB0_VBUS.
pub struct UsbBus {
    eps: [EpConfig; NUM_ENDPOINTS],
}

impl UsbBus {
    pub fn new(_usb: pac::Usb0) -> UsbBusAllocator<UsbBus> {
        UsbBusAllocator::new(UsbBus {
            eps: [EpConfig::default(); NUM_ENDPOINTS],
        })
    }

    /// Write the endpoint list to its idle state for the configured
    /// endpoints (after enable and on every bus reset).
    fn init_list(&self) {
        for i in 0..4 * NUM_ENDPOINTS {
            wr_entry(i, 0);
        }
        for (ep, cfg) in self.eps.iter().enumerate() {
            let control = ep == 0;
            match cfg.out_size {
                Some(sz) => {
                    let p = buf_ptr(ep, UsbDirection::Out);
                    let tr = if control { 0 } else { EP_TR };
                    wr_entry(
                        list_idx(ep, UsbDirection::Out),
                        EP_A | tr | ((sz as u32) << EP_NBYTES_SHIFT) | offset(p),
                    );
                }
                None if !control => wr_entry(list_idx(ep, UsbDirection::Out), EP_D),
                None => {}
            }
            match cfg.in_size {
                Some(_) => {
                    let p = buf_ptr(ep, UsbDirection::In);
                    let tr = if control { 0 } else { EP_TR };
                    wr_entry(list_idx(ep, UsbDirection::In), tr | offset(p));
                }
                None if !control => wr_entry(list_idx(ep, UsbDirection::In), EP_D),
                None => {}
            }
        }
        // SETUP buffer entry (EP0 OUT buffer 1): only the offset is used.
        wr_entry(1, offset(setup_ptr()));
    }

    fn arm_out(ep: usize, size: u16) {
        let p = buf_ptr(ep, UsbDirection::Out);
        wr_entry(
            list_idx(ep, UsbDirection::Out),
            EP_A | ((size as u32) << EP_NBYTES_SHIFT) | offset(p),
        );
    }

    fn copy_out(ep: usize, size: u16, buf: &mut [u8]) -> Result<usize> {
        let e = rd_entry(list_idx(ep, UsbDirection::Out));
        let remaining = (e & EP_NBYTES_MASK) >> EP_NBYTES_SHIFT;
        let count = (size as usize).saturating_sub(remaining as usize);
        if buf.len() < count {
            return Err(UsbError::BufferOverflow);
        }
        let p = buf_ptr(ep, UsbDirection::Out);
        for (k, b) in buf[..count].iter_mut().enumerate() {
            *b = unsafe { read_volatile(p.add(k)) };
        }
        Ok(count)
    }
}

impl UsbBus {
    /// Signals remote wakeup to a suspended host (UM11071 DEVCMDSTAT:
    /// writing 0 to DSUS while suspended and connected). Only call it when
    /// the host enabled remote wakeup and the bus has been suspended for at
    /// least 5 ms; it has no effect otherwise.
    pub fn remote_wakeup(&self) {
        devcmdstat_update(DSUS, 0);
    }
}

impl usb_device::bus::UsbBus for UsbBus {
    /// UM11071: the new address must be programmed before the status stage
    /// of SET_ADDRESS completes (same as lpc55-hal).
    const QUIRK_SET_ADDRESS_BEFORE_STATUS: bool = true;

    fn alloc_ep(
        &mut self,
        ep_dir: UsbDirection,
        ep_addr: Option<EndpointAddress>,
        ep_type: EndpointType,
        max_packet_size: u16,
        _interval: u8,
    ) -> Result<EndpointAddress> {
        if max_packet_size as usize > BUF_SIZE {
            return Err(UsbError::EndpointMemoryOverflow);
        }
        if matches!(ep_type, EndpointType::Isochronous { .. }) {
            return Err(UsbError::Unsupported);
        }
        let range = match ep_addr {
            Some(a) if a.index() < NUM_ENDPOINTS => a.index()..a.index() + 1,
            Some(_) => return Err(UsbError::InvalidEndpoint),
            None => 1..NUM_ENDPOINTS,
        };
        for i in range {
            let cfg = &mut self.eps[i];
            // EP0 is the only control endpoint.
            if (i == 0) != (ep_type == EndpointType::Control) {
                continue;
            }
            let slot = match ep_dir {
                UsbDirection::Out => &mut cfg.out_size,
                UsbDirection::In => &mut cfg.in_size,
            };
            if slot.is_none() {
                *slot = Some(max_packet_size);
                cfg.ep_type = Some(ep_type);
                return Ok(EndpointAddress::from_parts(i, ep_dir));
            }
        }
        Err(match ep_addr {
            Some(_) => UsbError::InvalidEndpoint,
            None => UsbError::EndpointOverflow,
        })
    }

    fn enable(&mut self) {
        let r = regs();
        let base = ram() as u32;
        // All buffers must share DATABUFSTART's 4 MB window.
        debug_assert_eq!(
            base & 0xFFC0_0000,
            (base + core::mem::size_of::<UsbRam>() as u32) & 0xFFC0_0000
        );
        debug_assert_eq!(base & 0xFF, 0);

        self.init_list();
        r.epliststart()
            .write(|w| unsafe { w.bits(base & 0xFFFF_FF00) });
        r.databufstart()
            .write(|w| unsafe { w.bits(base & 0xFFC0_0000) });
        r.epskip().write(|w| unsafe { w.bits(0) });
        r.epbufcfg().write(|w| unsafe { w.bits(0) });
        r.intstat().write(|w| unsafe { w.bits(!0) });
        r.inten().write(|w| unsafe { w.bits(INT_EP_ALL | INT_DEV) });
        devcmdstat_update(DEV_ADDR_MASK, DEV_EN | DCON);
    }

    fn reset(&self) {
        devcmdstat_update(DEV_ADDR_MASK, 0);
        self.init_list();
        regs().intstat().write(|w| unsafe { w.bits(!0) });
    }

    fn set_device_address(&self, addr: u8) {
        devcmdstat_update(DEV_ADDR_MASK, addr as u32 & DEV_ADDR_MASK);
    }

    fn write(&self, ep_addr: EndpointAddress, buf: &[u8]) -> Result<usize> {
        let ep = ep_addr.index();
        if !ep_addr.is_in() || ep >= NUM_ENDPOINTS {
            return Err(UsbError::InvalidEndpoint);
        }
        let size = self.eps[ep].in_size.ok_or(UsbError::InvalidEndpoint)?;
        if buf.len() > size as usize {
            return Err(UsbError::BufferOverflow);
        }
        let idx = list_idx(ep, UsbDirection::In);
        let e = rd_entry(idx);
        if e & EP_A != 0 {
            return Err(UsbError::WouldBlock);
        }
        let p = buf_ptr(ep, UsbDirection::In);
        for (k, &b) in buf.iter().enumerate() {
            unsafe { write_volatile(p.add(k), b) };
        }
        // Order buffer writes before handing the buffer to the controller.
        core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
        cortex_m::asm::dmb();
        wr_entry(
            idx,
            EP_A | ((buf.len() as u32) << EP_NBYTES_SHIFT) | offset(p),
        );
        Ok(buf.len())
    }

    fn read(&self, ep_addr: EndpointAddress, buf: &mut [u8]) -> Result<usize> {
        let ep = ep_addr.index();
        if !ep_addr.is_out() || ep >= NUM_ENDPOINTS {
            return Err(UsbError::InvalidEndpoint);
        }
        let size = self.eps[ep].out_size.ok_or(UsbError::InvalidEndpoint)?;
        let r = regs();
        let out_bit = 1u32 << (2 * ep);

        if ep == 0 && r.devcmdstat().read().bits() & SETUP != 0 {
            if buf.len() < 8 {
                return Err(UsbError::BufferOverflow);
            }
            let p = setup_ptr();
            for (k, b) in buf[..8].iter_mut().enumerate() {
                *b = unsafe { read_volatile(p.add(k)) };
            }
            r.intstat().write(|w| unsafe { w.bits(out_bit) });
            // UM: clear Active/Stall of EP0 OUT and IN before clearing SETUP.
            wr_entry(
                list_idx(0, UsbDirection::Out),
                offset(buf_ptr(0, UsbDirection::Out)),
            );
            wr_entry(
                list_idx(0, UsbDirection::In),
                offset(buf_ptr(0, UsbDirection::In)),
            );
            r.intstat().write(|w| unsafe { w.bits(out_bit << 1) });
            devcmdstat_clear_flags(SETUP);
            Self::arm_out(0, size);
            return Ok(8);
        }

        if r.intstat().read().bits() & out_bit == 0
            || rd_entry(list_idx(ep, UsbDirection::Out)) & EP_A != 0
        {
            return Err(UsbError::WouldBlock);
        }
        let n = Self::copy_out(ep, size, buf)?;
        r.intstat().write(|w| unsafe { w.bits(out_bit) });
        Self::arm_out(ep, size);
        Ok(n)
    }

    fn set_stalled(&self, ep_addr: EndpointAddress, stalled: bool) {
        let ep = ep_addr.index();
        if ep >= NUM_ENDPOINTS {
            return;
        }
        let dir = ep_addr.direction();
        let idx = list_idx(ep, dir);
        let p = buf_ptr(ep, dir);
        if stalled {
            // Deactivate and stall; any pending IN data is dropped.
            wr_entry(idx, EP_S | offset(p));
        } else if rd_entry(idx) & EP_S != 0 {
            // Un-stall: data toggle back to DATA0 (TR with TV = 0), re-arm OUT.
            let tr = if ep == 0 { 0 } else { EP_TR };
            match (dir, self.eps[ep].out_size) {
                (UsbDirection::Out, Some(sz)) => wr_entry(
                    idx,
                    EP_A | tr | ((sz as u32) << EP_NBYTES_SHIFT) | offset(p),
                ),
                _ => wr_entry(idx, tr | offset(p)),
            }
        }
    }

    fn is_stalled(&self, ep_addr: EndpointAddress) -> bool {
        let ep = ep_addr.index();
        ep < NUM_ENDPOINTS && rd_entry(list_idx(ep, ep_addr.direction())) & EP_S != 0
    }

    fn suspend(&self) {
        // The application powers down what it can (sensor, LEDs).
    }

    fn resume(&self) {}

    fn poll(&self) -> PollResult {
        let r = regs();
        let dcs = r.devcmdstat().read().bits();

        if dcs & DRES_C != 0 {
            devcmdstat_clear_flags(DRES_C | DSUS_C | DCON_C);
            return PollResult::Reset;
        }
        if dcs & DSUS_C != 0 {
            devcmdstat_clear_flags(DSUS_C);
            return if dcs & DSUS != 0 {
                PollResult::Suspend
            } else {
                PollResult::Resume
            };
        }
        if dcs & DCON_C != 0 {
            devcmdstat_clear_flags(DCON_C);
        }

        let ints = r.intstat().read().bits();
        let mut ep_out = 0u16;
        let mut ep_in_complete = 0u16;
        let ep_setup = if dcs & SETUP != 0 { 1u16 } else { 0 };

        for ep in 0..NUM_ENDPOINTS {
            if ints & (1 << (2 * ep)) != 0 {
                // Cleared in read().
                ep_out |= 1 << ep;
            }
            let in_bit = 1u32 << (2 * ep + 1);
            if ints & in_bit != 0 && rd_entry(list_idx(ep, UsbDirection::In)) & EP_A == 0 {
                r.intstat().write(|w| unsafe { w.bits(in_bit) });
                ep_in_complete |= 1 << ep;
            }
        }
        r.intstat()
            .write(|w| unsafe { w.bits(INT_DEV | INT_FRAME) });

        if (ep_out | ep_in_complete | ep_setup) != 0 {
            PollResult::Data {
                ep_out,
                ep_in_complete,
                ep_setup,
            }
        } else {
            PollResult::None
        }
    }
}

/// Current USB frame number (11 bits); handy for diagnostics.
pub fn frame_number() -> u16 {
    (regs().info().read().bits() & 0x7FF) as u16
}

/// True when VBUS is present (debounced).
pub fn vbus_present() -> bool {
    regs().devcmdstat().read().bits() & (1 << 28) != 0
}
