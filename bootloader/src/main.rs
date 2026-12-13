#![no_std]
#![no_main]

mod flash;
mod leds;

use core::{cell::Cell, panic::PanicInfo};
use cortex_m_rt::entry;
use lpc51u68_hal::{clocks, gpio, iocon, pac, syscon, timer, usb};
use usb_device::device::{StringDescriptors, UsbDeviceBuilder, UsbVidPid};
use usbd_dfu::DFUClass;

use flash::ApplicationFlash;
use grim_boot::{boot_request, VECTOR_START};

const WHEEL_CLICK: u8 = 8;
// The board spec identifies these three GPIOs as profile and DPI buttons.
// Accept any one until the underside profile switch is traced.
const PROFILE_AND_DPI: [u8; 3] = [7, 18, 19];
const IAP_THUMB_ENTRY: usize = 0x0300_0205;
const REINVOKE_ISP: u32 = 57;
const USB_ISP: u32 = 2;
// Keep polling through the advertised manifestation timeout so the host
// can read the final status before USB disconnects.
const MANIFESTATION_RESTART_DELAY_US: u32 = 250_000;

/// The build text, found in flash by the app (host report 0x08).
#[used]
static BOOT_INFO: [u8; grim_boot::BOOT_INFO_LEN] = grim_boot::boot_info(env!("GRIM_SNEK_BUILD"));

/// bcdDevice: major.minor of the Cargo version.
const fn bcd_version() -> u16 {
    const fn num(s: &str) -> u16 {
        let b = s.as_bytes();
        let (mut i, mut v) = (0, 0u16);
        while i < b.len() {
            v = v * 10 + (b[i] - b'0') as u16;
            i += 1;
        }
        v
    }
    let (major, minor) = (num(env!("CARGO_PKG_VERSION_MAJOR")), num(env!("CARGO_PKG_VERSION_MINOR")));
    ((major / 10) << 12) | ((major % 10) << 8) | ((minor / 10) << 4) | (minor % 10)
}

#[entry]
fn main() -> ! {
    let peripherals = pac::Peripherals::take().unwrap();
    let reset = peripherals.syscon.sysrststat().read();
    let software_dfu = boot_request::take(reset.sysrst().bit());
    // RAM survives every reset but these, so the start count is only
    // meaningful without them.
    let fresh = reset.por().bit() || reset.bod().bit();

    // Match the runtime's LPC51U68 USB clock and VBUS setup.
    syscon::enable_clock(syscon::Periph::Iocon);
    iocon::configure(
        1,
        6,
        iocon::func(7) | iocon::NO_PULL | iocon::DIGITAL | iocon::FILTER_OFF,
    );
    let held = startup_buttons();
    let wheel = 1 << WHEEL_CLICK;
    let profile_or_dpi = PROFILE_AND_DPI
        .into_iter()
        .fold(0, |mask, pin| mask | (1 << pin));
    if held & wheel != 0 && (held & profile_or_dpi).count_ones() == 1 {
        iap([REINVOKE_ISP, USB_ISP, 0, 0, 0]);
    }
    // Set when the app kept failing (crash or watchdog loop): stay in DFU.
    let mut crash_loop = false;
    if !software_dfu && held & wheel == 0 && flash::valid_app() {
        if boot_request::count_start(fresh) <= boot_request::MAX_FAILED_STARTS {
            boot_app();
        }
        boot_request::forget_starts();
        crash_loop = true;
    }
    // Staying in DFU, which writes flash: never on a sagging supply. (After
    // the button check, so the ROM USB chord works whatever happens here.)
    syscon::enable_brownout_reset();
    clocks::init_fro_96mhz();
    let delay = timer::start(peripherals.ctimer0, clocks::MAIN_CLOCK_HZ);
    let mut leds = leds::DfuLeds::new(peripherals.flexcomm4, peripherals.i2c4, delay, crash_loop);
    clocks::enable_usb_clock();

    let bus = usb::UsbBus::new(peripherals.usb0);
    let restart_requested_at = Cell::new(None);
    let mut dfu = DFUClass::new(&bus, ApplicationFlash::new(&restart_requested_at));
    let mut device = UsbDeviceBuilder::new(&bus, UsbVidPid(0x1209, 0x0001))
        .strings(&[StringDescriptors::default()
            .manufacturer("Grim Snek")
            .product("Grim Snek DFU")])
        .unwrap()
        .device_release(bcd_version())
        .build();

    loop {
        device.poll(&mut [&mut dfu]);
        leds.update();
        if restart_requested_at.get().is_some_and(|start| {
            timer::now_us().wrapping_sub(start) >= MANIFESTATION_RESTART_DELAY_US
        }) {
            cortex_m::peripheral::SCB::sys_reset();
        }
    }
}

fn startup_buttons() -> u32 {
    syscon::enable_clock(syscon::Periph::Gpio0);
    for pin in [
        WHEEL_CLICK,
        PROFILE_AND_DPI[0],
        PROFILE_AND_DPI[1],
        PROFILE_AND_DPI[2],
    ] {
        iocon::configure(0, pin, iocon::GPIO_IN_PULLUP);
        // SAFETY: this is the only owner of each pad during startup.
        let _ = unsafe { gpio::Pin::new(0, pin) }.into_input();
    }

    let pressed = !gpio::read_port(0);
    // Check again after roughly 10 ms at the 12 MHz reset clock.
    cortex_m::asm::delay(120_000);
    pressed & !gpio::read_port(0)
}

fn boot_app() -> ! {
    // SAFETY: the app image was validated. No SysTick or peripheral
    // interrupts were enabled, and the USB controller is still at reset.
    unsafe {
        (*cortex_m::peripheral::SCB::PTR)
            .vtor
            .write(VECTOR_START);
        cortex_m::asm::dsb();
        cortex_m::asm::isb();
        cortex_m::asm::bootload(VECTOR_START as *const u32);
    }
}

fn iap(mut command: [u32; 5]) -> bool {
    let mut result = [0u32; 5];
    // SAFETY: UM11071 §4.6 defines this Thumb entry and the two RAM buffers.
    // The caller runs from the polling loop or early startup, outside any IRQ.
    unsafe {
        let entry: unsafe extern "C" fn(*mut u32, *mut u32) = core::mem::transmute(IAP_THUMB_ENTRY);
        entry(command.as_mut_ptr(), result.as_mut_ptr());
    }
    result[0] == 0
}

#[panic_handler]
fn panic(_: &PanicInfo) -> ! {
    // Reset rather than halt: without a debugger attached, a BKPT escalates to
    // HardFault and the mouse would hang off the bus with no way back except
    // grounding ISP0 inside the case. After a reset, the start-up button check
    // runs again before anything that can panic, so the wheel-click recovery
    // chords (ROM ISP / Grim Snek DFU) stay usable even in a reset loop.
    cortex_m::peripheral::SCB::sys_reset()
}

// cortex-m-rt's default HardFault handler spins forever; reset instead for the
// same reason as the panic handler above.
#[cortex_m_rt::exception]
unsafe fn HardFault(_frame: &cortex_m_rt::ExceptionFrame) -> ! {
    cortex_m::peripheral::SCB::sys_reset()
}
