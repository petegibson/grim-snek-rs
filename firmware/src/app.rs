//! Firmware entry point and main loop: the hardware side. What to do with
//! the inputs is decided by `da2_logic::mouse` (tested on the host).
//!
//! Superloop, no interrupts:
//! * `UsbDevice::poll` on every pass (mouse HID, DFU runtime, control HID);
//! * wheel sampled every `WHEEL_SAMPLE_US`;
//! * P0_1 lowered `BUTTON_SETTLE_US` before each tick, so the optical
//!   switches can be read the moment it starts;
//! * every 1 ms tick: buttons, host requests, sensor CPI and Motion_Burst,
//!   LED colours, the control interface's event report and the mouse
//!   report, a settings save when the mouse is still, sensor and LED driver
//!   health checks (restarting them after a failure), remote wakeup, and a
//!   watchdog feed.

use core::panic::PanicInfo;

use cortex_m_rt::{entry, exception, ExceptionFrame};
use defmt_rtt as _;
use embedded_hal::delay::DelayNs;
use embedded_hal::digital::OutputPin;
use embedded_hal::spi::SpiDevice;
use lpc51u68_hal::i2c::Poll;
use lpc51u68_hal::{clocks, pac, spi, timer, usb};
use usb_device::device::{StringDescriptors, UsbDeviceBuilder, UsbDeviceState, UsbVidPid};
use usbd_hid::hid_class::{
    HIDClass, HidClassSettings, HidCountryCode, HidProtocol, HidProtocolMode, HidSubClass,
    ProtocolModeConfig,
};

use da2_logic::ctl::{self, bump, status, Command, Ctl, SensorInitOp, SensorInitStatus};
use da2_logic::detent::DetentDecoder;
use da2_logic::health::{Action, Health};
use da2_logic::hid::MOUSE_REPORT_DESCRIPTOR;
use da2_logic::is31fl3206::{self, Is31fl3206};
use da2_logic::mouse::{Mouse, Usb};
use da2_logic::paw3399::{self, Paw3399};

use crate::ctl_usb::CtlHid;
use crate::dfu_runtime::DfuRuntime;
use crate::flash_store::{self, FlashStore};
use crate::{board, config, watchdog};

/// Delay between storing a new sensor script and restarting with it, so the
/// host's SET_REPORT completes first (ms).
const SENSOR_RESTART_MS: u32 = 100;
/// Running this long counts as a healthy start, for the bootloader's
/// crash-loop fallback (ms).
const HEALTHY_AFTER_MS: u32 = 5000;
/// Give up on an LED frame still going out after this long (ms; one takes
/// under 1 ms of bus time).
const LED_TX_TIMEOUT_MS: u32 = 5;
/// Firmware build, from `git describe` (`build.rs`).
const BUILD: &str = env!("GRIM_SNEK_BUILD");

fn version() -> [u8; 3] {
    let v = |s: &str| s.parse().unwrap_or(0);
    [
        v(env!("CARGO_PKG_VERSION_MAJOR")),
        v(env!("CARGO_PKG_VERSION_MINOR")),
        v(env!("CARGO_PKG_VERSION_PATCH")),
    ]
}

/// Powers the sensor up with `script`. Returns the product ID it reads
/// back, and whether that looks like a sensor answering (not a floating
/// bus, which reads 0x00 or 0xFF).
fn start_sensor<S: SpiDevice, D: DelayNs, P: OutputPin>(
    sensor: &mut Paw3399<S, D>,
    nreset: &mut P,
    script: &[u8],
) -> (u8, bool) {
    watchdog::feed();
    match sensor.power_up(nreset, script, timer::now_us) {
        Ok(r) => {
            defmt::info!(
                "sensor init: {} pairs, ready={} after {} polls, product id {=u8:#04x}",
                r.pairs,
                r.ready,
                r.polls,
                r.product_id
            );
            (r.product_id, !matches!(r.product_id, 0x00 | 0xFF))
        }
        Err(e) => {
            defmt::error!("sensor init failed: {}", defmt::Debug2Format(&e));
            (0, false)
        }
    }
}

#[entry]
fn main() -> ! {
    let dp = pac::Peripherals::take().unwrap();

    // Pins first so the unknown outputs reach stock levels early (runs at the
    // 12 MHz reset clock).
    let mut outs = board::init();
    clocks::init_fro_96mhz();
    let delay = timer::start(dp.ctimer0, clocks::MAIN_CLOCK_HZ);
    let reset_cause = watchdog::take_reset_cause(&dp.syscon);
    watchdog::start(&dp.syscon);
    // The app writes flash too (settings, sensor script).
    lpc51u68_hal::syscon::enable_brownout_reset();
    defmt::info!("da2-firmware {=str} start, reset cause {=u8:#04x}", BUILD, reset_cause);

    // --- Settings
    let (mut store, saved) = FlashStore::open();
    let settings = saved.unwrap_or_default();
    defmt::info!("settings: {}, profile {}", saved.is_some(), settings.active);

    // --- LEDs (colours are scaled by `lighting`, so the driver runs at 255)
    let i2c = lpc51u68_hal::i2c::I2cMaster::flexcomm4_400khz(dp.flexcomm4, dp.i2c4);
    let mut leds = Is31fl3206::new(i2c, outs.led_sdb, delay, is31fl3206::DEFAULT_ZONES);
    leds.set_brightness(255);
    let leds_up = match leds.init() {
        Ok(()) => true,
        Err(e) => {
            defmt::warn!("LED driver init failed: {}", defmt::Debug2Format(&e));
            false
        }
    };
    let mut led_health = Health::new(leds_up, 0);

    // --- Sensor
    let spi_bus = spi::Spi::flexcomm3(
        dp.flexcomm3,
        dp.spi3,
        spi::Mode::Mode3,
        config::SENSOR_SPI_HZ,
    );
    let spi_dev = spi::CsDevice::new(spi_bus, outs.sensor_ncs, delay);
    let mut sensor = Paw3399::new(spi_dev, delay);
    // The user's own power-up script, from its flash page (`just sensor-init`).
    let sensor_script = flash_store::sensor_script();
    let (mut sensor_id, sensor_up) = match sensor_script {
        None => {
            defmt::warn!("no sensor init script stored: running without sensor (docs/sensor.md)");
            (0, false)
        }
        Some(script) => start_sensor(&mut sensor, &mut outs.sensor_nreset, script),
    };
    let mut sensor_health = Health::new(sensor_up, 0);
    let mut sensor_asleep = false;
    // CPI last written to the sensor (its own X, Y axes).
    let mut applied_cpi: Option<(u16, u16)> = None;

    // --- USB
    clocks::enable_usb_clock();
    let usb_bus = usb::UsbBus::new(dp.usb0);
    let mut hid = HIDClass::new_ep_in_with_settings(
        &usb_bus,
        MOUSE_REPORT_DESCRIPTOR,
        config::HID_POLL_MS,
        HidClassSettings {
            // Report protocol only: with the boot subclass, usbd-hid rejects
            // input writes while the device is in its default report mode.
            subclass: HidSubClass::NoSubClass,
            protocol: HidProtocol::Generic,
            config: ProtocolModeConfig::DefaultBehavior,
            locale: HidCountryCode::NotSupported,
        },
    );
    let mut dfu_runtime = DfuRuntime::new(&usb_bus);
    let mut ctl = CtlHid::new(&usb_bus, Ctl::new(settings, version()));
    ctl.ctl.build = BUILD;
    // SAFETY: the bootloader's sector, read-only flash for the whole run.
    // From word 1: address 0 is a null pointer to Rust, and the record lies
    // past the vector table anyway.
    let boot_flash = unsafe { core::slice::from_raw_parts(4 as *const u8, grim_boot::APP_START as usize - 4) };
    ctl.ctl.boot_build = grim_boot::find_boot_info(boot_flash).unwrap_or("");
    ctl.ctl.diag.reset_cause = reset_cause;
    ctl.ctl.diag.sensor_id = sensor_id;
    ctl.ctl.sensor_init = SensorInitStatus {
        stored: sensor_script.map(ctl::sensor_init_stored),
        running: sensor_up,
    };
    let mut restart_at: Option<u32> = None;
    let mut usb_dev = UsbDeviceBuilder::new(&usb_bus, UsbVidPid(config::USB_VID, config::USB_PID))
        .strings(&[StringDescriptors::default()
            .manufacturer(config::USB_MANUFACTURER)
            .product(config::USB_PRODUCT)
            .serial_number(config::USB_SERIAL)])
        .unwrap()
        .max_packet_size_0(64)
        .unwrap()
        .max_power(config::USB_MAX_POWER_MA)
        .unwrap()
        .supports_remote_wakeup(true)
        .device_release(grim_boot::bcd_version(
            env!("CARGO_PKG_VERSION_MAJOR"),
            env!("CARGO_PKG_VERSION_MINOR"),
            env!("CARGO_PKG_VERSION_PATCH"),
        ))
        .device_class(0)
        .build();

    // --- Input state
    let mut mouse = Mouse::new(&ctl.ctl, saved, 0);
    let (a, b) = board::sample_wheel();
    let mut wheel_ab = (u8::from(a) << 1) | u8::from(b);
    let new_wheel = |a: bool, b: bool, cfg| {
        DetentDecoder::new(
            a,
            b,
            cfg,
            config::WHEEL_DEBOUNCE_SAMPLES,
            (config::WHEEL_REST_MS * 1000 / config::WHEEL_SAMPLE_US) as u16,
        )
    };
    let mut wheel_cfg = ctl.ctl.settings.wheel;
    let mut wheel = new_wheel(a, b, wheel_cfg);
    // Millisecond clock: advanced once per tick (`now_us` wraps after 71 min).
    let mut ms: u32 = 0;
    let mut ms_in_s: u32 = 0;
    // When P0_1 went low for the next button sample.
    let mut p0_1_low_at: Option<u32> = None;

    let mut next_tick = timer::now_us().wrapping_add(1000);
    let mut next_wheel = timer::now_us();

    // LED frames go out without blocking, a byte per loop pass when the
    // bus is ready (the tick only pauses them): ms the current one started.
    let mut led_tx_at: Option<u32> = None;
    let mut led_tx_failed = false;

    loop {
        if let Poll::Done(r) = leds.i2c_mut().poll() {
            led_tx_at = None;
            led_tx_failed |= r.is_err();
        }
        usb_dev.poll(&mut [&mut hid, &mut dfu_runtime, &mut ctl]);
        dfu_runtime.reset_if_requested();

        let now = timer::now_us();

        if now.wrapping_sub(next_wheel) as i32 >= 0 {
            next_wheel = next_wheel.wrapping_add(config::WHEEL_SAMPLE_US);
            let (a, b) = board::sample_wheel();
            let step = wheel.update(a, b);
            let ab = (u8::from(a) << 1) | u8::from(b);
            if ab != wheel_ab || step != 0 {
                wheel_ab = ab;
                ctl.ctl
                    .wheel_log
                    .push(now, ab, wheel.at_learnt_position(), step);
            }
            mouse.wheel(ms, step);
        }

        // P0_1 low ahead of the tick, while the loop has nothing to do.
        let settle_from = next_tick.wrapping_sub(config::BUTTON_SETTLE_US);
        if p0_1_low_at.is_none() && now.wrapping_sub(settle_from) as i32 >= 0 {
            outs.p0_1.write(false);
            p0_1_low_at = Some(now);
        }

        if (now.wrapping_sub(next_tick) as i32) < 0 {
            continue;
        }
        next_tick = next_tick.wrapping_add(1000);
        if now.wrapping_sub(next_tick) as i32 > 10_000 {
            // Fell far behind (e.g. a flash write): resynchronise.
            next_tick = now.wrapping_add(1000);
        }
        ms = ms.wrapping_add(1);
        ms_in_s += 1;
        if ms_in_s == 1000 {
            ms_in_s = 0;
            ctl.ctl.diag.uptime_s = ctl.ctl.diag.uptime_s.saturating_add(1);
        }
        watchdog::feed();
        if ms == HEALTHY_AFTER_MS {
            let failed = grim_boot::boot_request::report_healthy();
            ctl.ctl.diag.failed_starts = failed.min(255) as u8;
        }

        // --- Buttons (P0_1 has normally been low long enough already)
        let low_at = p0_1_low_at.take().unwrap_or_else(|| {
            outs.p0_1.write(false);
            timer::now_us()
        });
        while timer::now_us().wrapping_sub(low_at) < config::BUTTON_SETTLE_US {}
        let raw = board::sample_buttons();
        outs.p0_1.write(true);

        let state = usb_dev.state();
        let usb = Usb {
            configured: state == UsbDeviceState::Configured,
            suspended: state == UsbDeviceState::Suspend,
            remote_wakeup: usb_dev.remote_wakeup_enabled(),
        };

        // --- Host requests
        let pending = ctl.ctl.take_pending();
        if pending.command == Some(Command::Reload) {
            ctl.ctl.settings = store.load().unwrap_or_default();
        }
        mouse.host(&mut ctl.ctl, ms, &pending);
        if let Some(op) = pending.sensor_init {
            let script = match op {
                SensorInitOp::Write(pairs) => Some(ctl.ctl.sensor_upload(pairs)),
                SensorInitOp::Erase => None,
            };
            watchdog::feed();
            match flash_store::store_sensor_script(script) {
                Ok(()) => {
                    defmt::info!("sensor init script stored; restarting");
                    ctl.ctl.sensor_init.stored = flash_store::sensor_script().map(ctl::sensor_init_stored);
                    restart_at = Some(ms);
                }
                Err(_) => defmt::warn!("sensor init script write failed"),
            }
        }
        if restart_at.is_some_and(|t| ms.wrapping_sub(t) >= SENSOR_RESTART_MS) {
            // Power the sensor up with the new script; keep unsaved settings.
            if let Some(s) = mouse.unsaved(&ctl.ctl) {
                watchdog::feed();
                let _ = store.save(&s);
            }
            cortex_m::peripheral::SCB::sys_reset();
        }
        if ctl.ctl.settings.wheel != wheel_cfg {
            // New wheel geometry (host, reload or defaults): start over,
            // forgetting learnt detents.
            wheel_cfg = ctl.ctl.settings.wheel;
            let (a, b) = board::sample_wheel();
            wheel = new_wheel(a, b, wheel_cfg);
            defmt::info!("wheel config {}", wheel_cfg.encode());
        }

        // --- Buttons, profile / DPI / macro, CPI plan
        mouse.tick(&mut ctl.ctl, ms, raw, usb);
        if mouse.take_wake(ms) {
            defmt::info!("remote wakeup");
            usb_dev.bus().remote_wakeup();
            bump(&mut ctl.ctl.diag.wakeups);
        }

        // --- Sensor: power in suspend, health, CPI, motion
        if let Some(script) = sensor_script {
            let sleep = mouse.sensor_sleep(ms);
            if sleep != sensor_asleep {
                sensor_asleep = sleep;
                if sleep {
                    defmt::info!("sensor shut down for suspend");
                    let _ = sensor.shutdown();
                } else {
                    let (id, good) = start_sensor(&mut sensor, &mut outs.sensor_nreset, script);
                    sensor_id = id;
                    sensor_health.restarted(ms, good);
                    applied_cpi = None;
                }
            } else if !sleep {
                match sensor_health.due(ms) {
                    Some(Action::Check) => {
                        let good = sensor.read_reg(paw3399::reg::PRODUCT_ID).ok() == Some(sensor_id);
                        if !good {
                            bump(&mut ctl.ctl.diag.sensor_errors);
                        }
                        if sensor_health.checked(ms, good) {
                            defmt::warn!("sensor stopped answering");
                        }
                    }
                    Some(Action::Restart) => {
                        bump(&mut ctl.ctl.diag.sensor_restarts);
                        let (id, good) = start_sensor(&mut sensor, &mut outs.sensor_nreset, script);
                        sensor_id = id;
                        if !good {
                            bump(&mut ctl.ctl.diag.sensor_errors);
                        }
                        sensor_health.restarted(ms, good);
                        applied_cpi = None;
                    }
                    None => {}
                }
            }
        }
        let sensor_up = sensor_health.is_up() && !sensor_asleep;
        let want = mouse.sensor_cpi();
        if sensor_up && config::SENSOR_APPLY_CPI && applied_cpi != Some(want) {
            applied_cpi = sensor.set_cpi_xy(want.0, want.1).is_ok().then_some(want);
        }
        if sensor_up {
            match sensor.read_burst() {
                Ok(burst) => {
                    let (sx, sy) = burst.deltas();
                    mouse.motion(ms, sx, sy);
                }
                Err(_) => {
                    bump(&mut ctl.ctl.diag.sensor_errors);
                    sensor_health.checked(ms, false);
                }
            }
        }

        // --- LEDs: the last frame, health, then this frame
        if led_tx_at.is_some_and(|at| ms.wrapping_sub(at) > LED_TX_TIMEOUT_MS) {
            leds.i2c_mut().abort();
            led_tx_at = None;
            led_tx_failed = true;
        }
        if core::mem::take(&mut led_tx_failed) {
            defmt::warn!("LED driver write failed");
            bump(&mut ctl.ctl.diag.led_errors);
            led_health.failed(ms);
            leds.forget_ctrl();
            mouse.leds_lost();
        }
        // Checks wait for the bus (they stay due); a restart takes it.
        let led_due = match led_health.due(ms) {
            Some(Action::Check) if led_tx_at.is_some() => None,
            due => due,
        };
        match led_due {
            Some(Action::Check) => {
                let good = leds.ping().is_ok();
                if !good {
                    bump(&mut ctl.ctl.diag.led_errors);
                }
                led_health.checked(ms, good);
            }
            Some(Action::Restart) => {
                bump(&mut ctl.ctl.diag.led_restarts);
                watchdog::feed();
                leds.i2c_mut().abort();
                led_tx_at = None;
                let good = leds.init().is_ok();
                if !good {
                    bump(&mut ctl.ctl.diag.led_errors);
                }
                led_health.restarted(ms, good);
                mouse.leds_lost();
            }
            None => {}
        }
        let sensor_missing = sensor_script.is_none() || !sensor_health.is_up();
        if let Some(out) = mouse.leds(&mut ctl.ctl, ms, sensor_missing) {
            if !led_health.is_up() || led_tx_at.is_some() {
                // Down, or the last frame is still going out: try again
                // next dither tick.
                mouse.leds_lost();
            } else {
                let sent = leds
                    .encode_outputs(&out)
                    .ok()
                    .and_then(|f| leds.i2c_mut().start_write(is31fl3206::ADDR, f.messages()).ok());
                if sent.is_some() {
                    led_tx_at = Some(ms);
                } else {
                    led_tx_failed = true;
                }
            }
        }

        // --- Status for the host
        ctl.ctl.sensor_init.running = sensor_up;
        let d = &mut ctl.ctl.diag;
        d.sensor_id = sensor_id;
        d.set_status(status::SENSOR_UP, sensor_up);
        d.set_status(status::LEDS_UP, led_health.is_up());
        d.set_status(status::REMOTE_WAKEUP, usb.remote_wakeup);

        // --- Event report (control interface): retried until the host reads
        if let Some(e) = mouse.event(&ctl.ctl) {
            if ctl.send_event(&e).is_ok() {
                mouse.event_sent();
            }
        }

        // --- Mouse report
        let boot = matches!(hid.get_protocol_mode(), Ok(HidProtocolMode::Boot));
        if let Some(r) = mouse.report(ms, boot) {
            if hid.push_raw_input(r.bytes()).is_ok() {
                mouse.report_sent(ms, &r);
            } // else WouldBlock: keep accumulating
        }

        // --- Save settings (when the mouse is still)
        if let Some(s) = mouse.save(&ctl.ctl, ms) {
            watchdog::feed();
            let ok = store.save(&s).is_ok();
            if ok {
                bump(&mut ctl.ctl.diag.saves);
            } else {
                defmt::warn!("settings save failed");
                bump(&mut ctl.ctl.diag.save_failures);
            }
            mouse.saved(ms, s, ok);
        }

        // --- Tick length (from the scheduled start)
        let took = timer::now_us().wrapping_sub(next_tick.wrapping_sub(1000));
        let d = &mut ctl.ctl.diag;
        d.max_tick_us = d.max_tick_us.max(took.min(u32::from(u16::MAX)) as u16);
        if took > 1000 {
            bump(&mut d.long_ticks);
        }
    }
}

#[exception]
unsafe fn HardFault(_ef: &ExceptionFrame) -> ! {
    // No debugger on a production mouse: reset rather than hang. Holding the
    // wheel click at plug-in keeps the bootloader in DFU for recovery.
    cortex_m::peripheral::SCB::sys_reset()
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    if let Some(l) = info.location() {
        defmt::error!("panic at {=str}:{=u32}", l.file(), l.line());
    } else {
        defmt::error!("panic");
    }
    cortex_m::peripheral::SCB::sys_reset()
}
