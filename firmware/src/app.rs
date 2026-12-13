//! Firmware entry point and main loop.
//!
//! Superloop, no interrupts:
//! * `UsbDevice::poll` on every pass (mouse HID, DFU runtime, control HID);
//! * wheel sampled every `WHEEL_SAMPLE_US`;
//! * every 1 ms: host requests, buttons (debounced), profile/DPI/macro
//!   actions, sensor Motion_Burst (oriented, `da2_logic::orient`), an event
//!   report on the control interface if state or settings changed, and one
//!   HID report if anything changed and the report interval has passed;
//! * every `LED_FRAME_MS`: LED colours, faded after the idle timeout
//!   (`da2_logic::idle`); settings saved `SAVE_DELAY_MS`
//!   after the last change.

use core::panic::PanicInfo;

use cortex_m_rt::{entry, exception, ExceptionFrame};
use defmt_rtt as _;
use lpc51u68_hal::{clocks, pac, spi, timer, usb};
use usb_device::device::{StringDescriptors, UsbDeviceBuilder, UsbDeviceState, UsbVidPid};
use usb_device::UsbError;
use usbd_hid::hid_class::{
    HIDClass, HidClassSettings, HidCountryCode, HidProtocol, HidProtocolMode, HidSubClass,
    ProtocolModeConfig,
};

use da2_logic::buttons::{self, Function};
use da2_logic::ctl::{self, event, Command, Ctl, SensorInitOp, SensorInitStatus};
use da2_logic::debounce::DebounceBank;
use da2_logic::detent::DetentDecoder;
use da2_logic::dpi::Rgb;
use da2_logic::idle::Idle;
use da2_logic::hid::{MouseReport, MOUSE_REPORT_DESCRIPTOR};
use da2_logic::is31fl3206::{self, Is31fl3206};
use da2_logic::lighting::{Frame, Lighting, NUM_ZONES};
use da2_logic::macro_rec::Macro;
use da2_logic::motion::MotionAccumulator;
use da2_logic::orient::{self, Orientation, Scale};
use da2_logic::paw3399::Paw3399;
use da2_logic::settings::Settings;

use crate::ctl_usb::CtlHid;
use crate::dfu_runtime::DfuRuntime;
use crate::flash_store::{self, FlashStore};
use crate::{board, config};

/// Delay between storing a new sensor script and restarting with it, so the
/// host's SET_REPORT completes first (ms).
const SENSOR_RESTART_MS: u32 = 100;

fn version() -> [u8; 3] {
    let v = |s: &str| s.parse().unwrap_or(0);
    [
        v(env!("CARGO_PKG_VERSION_MAJOR")),
        v(env!("CARGO_PKG_VERSION_MINOR")),
        v(env!("CARGO_PKG_VERSION_PATCH")),
    ]
}

#[entry]
fn main() -> ! {
    let dp = pac::Peripherals::take().unwrap();

    // Pins first so the unknown outputs reach stock levels early (runs at the
    // 12 MHz reset clock).
    let mut outs = board::init();
    clocks::init_fro_96mhz();
    let delay = timer::start(dp.ctimer0, clocks::MAIN_CLOCK_HZ);
    defmt::info!("da2-firmware {} start", env!("CARGO_PKG_VERSION"));

    // --- Settings
    let (mut store, saved) = FlashStore::open();
    let settings = saved.unwrap_or_default();
    let mut last_saved = saved;
    defmt::info!("settings: {}, profile {}", saved.is_some(), settings.active);

    // --- LEDs (colours are scaled by `lighting`, so the driver runs at 255)
    let i2c = lpc51u68_hal::i2c::I2cMaster::flexcomm4_400khz(dp.flexcomm4, dp.i2c4);
    let mut leds = Is31fl3206::new(i2c, outs.led_sdb, delay, is31fl3206::DEFAULT_ZONES);
    leds.set_brightness(255);
    let mut leds_ok = match leds.init() {
        Ok(()) => true,
        Err(e) => {
            defmt::warn!("LED driver init failed: {}", defmt::Debug2Format(&e));
            false
        }
    };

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
    let sensor_ok = match sensor_script {
        None => {
            defmt::warn!("no sensor init script stored: running without sensor (docs/sensor.md)");
            false
        }
        Some(script) => match sensor.power_up(&mut outs.sensor_nreset, script) {
            Ok(r) => {
                defmt::info!(
                    "sensor init: {} pairs, ready={} after {} polls, product id {=u8:#04x}",
                    r.pairs,
                    r.ready,
                    r.polls,
                    r.product_id
                );
                true
            }
            Err(e) => {
                defmt::error!("sensor init failed: {}", defmt::Debug2Format(&e));
                false
            }
        },
    };
    // CPI last written to the sensor (its own X, Y axes); set every tick
    // from the profile, stage, DPI shift and orientation.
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
    ctl.ctl.sensor_init = SensorInitStatus {
        stored: sensor_script.map(ctl::sensor_init_stored),
        running: sensor_ok,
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
        .device_class(0)
        .build();

    // --- Input and output state
    let mut input_cfg = ctl.ctl.settings.input;
    let mut debounce = DebounceBank::new(input_cfg.debounce_modes());
    let mut orient = Orientation::new(ctl.ctl.settings.sensor);
    let mut scale = Scale::new((1, 1, 1));
    let mut last_report: u32 = 0;
    // What the last event report covered, and the reasons still to send.
    let mut event_state = ctl.ctl.event_report(0);
    let mut event_settings = ctl.ctl.settings;
    let mut event_flags: u8 = 0;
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
    let mut motion = MotionAccumulator::new();
    let mut lighting = Lighting::new();
    let mut idle = Idle::new(0);
    let mut macro_rec = Macro::new();
    let mut record_held = false;
    let mut sent_buttons: u8 = 0;
    let mut shown = [Rgb::new(0, 0, 0); NUM_ZONES];
    // Millisecond clock: advanced once per tick (`now_us` wraps after 71 min).
    let mut ms: u32 = 0;
    let mut dirty_since: Option<u32> = None;

    let mut next_tick = timer::now_us().wrapping_add(1000);
    let mut next_wheel = timer::now_us();

    loop {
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
            if step != 0 {
                motion.add_wheel(step);
                idle.activity(ms);
            }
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

        let state = usb_dev.state();
        let suspended = state == UsbDeviceState::Suspend;
        let configured = state == UsbDeviceState::Configured;

        // --- Host requests
        let pending = ctl.ctl.take_pending();
        let mut profile_changed = pending.profile_changed;
        let mut settings_changed = pending.settings_changed;
        let mut save_now = false;
        if let Some(led) = pending.led {
            lighting.set_host(ms, led);
        }
        if pending.wake {
            idle.activity(ms);
        }
        match pending.command {
            Some(Command::Save) => save_now = true,
            Some(Command::Reload) => {
                ctl.ctl.settings = store.load().unwrap_or_default();
                profile_changed = true;
            }
            Some(Command::Defaults) => {
                ctl.ctl.settings = Settings::default();
                profile_changed = true;
                settings_changed = true;
            }
            None => {}
        }
        if let Some(op) = pending.sensor_init {
            let script = match op {
                SensorInitOp::Write(pairs) => Some(ctl.ctl.sensor_upload(pairs)),
                SensorInitOp::Erase => None,
            };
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
            let current = ctl.ctl.settings;
            if last_saved != Some(current) {
                let _ = store.save(&current);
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
        if ctl.ctl.settings.input != input_cfg {
            input_cfg = ctl.ctl.settings.input;
            debounce.set_modes(input_cfg.debounce_modes());
        }
        if ctl.ctl.settings.sensor != orient.config() {
            orient = Orientation::new(ctl.ctl.settings.sensor);
        }

        // --- Buttons
        // P0_1 must be low to sample the optical switches on this board.
        outs.p0_1.write(false);
        delay.wait_us(100);
        let raw = board::sample_buttons();
        outs.p0_1.write(true);
        let (pressed, changed) = debounce.update(raw);
        let map = ctl.ctl.settings.profile().buttons;
        let live = buttons::hid_buttons(&map, pressed);
        if changed != 0 {
            idle.activity(ms);
            let act = buttons::actions(&map, pressed, changed);
            if act.profile {
                ctl.ctl.settings.next_profile();
                profile_changed = true;
                settings_changed = true;
            } else {
                let p = ctl.ctl.settings.profile_mut();
                if (act.dpi_up && p.stage_up()) | (act.dpi_down && p.stage_down()) {
                    defmt::info!("DPI stage {} = {} CPI", p.stage, p.current_cpi());
                    let (stage, count) = (p.stage, p.stage_count);
                    if ctl.ctl.settings.indicators.dpi {
                        lighting.flash_dpi(ms, stage, count);
                    }
                    settings_changed = true;
                }
                if act.macro_toggle {
                    macro_rec.toggle(ms);
                }
            }
        }

        if profile_changed {
            defmt::info!("profile {}", ctl.ctl.settings.active);
            macro_rec.pause();
            if ctl.ctl.settings.indicators.profile_blink {
                lighting.flash_profile(ms);
            }
        }
        if settings_changed || profile_changed {
            dirty_since = Some(ms);
        }

        // --- CPI (stage, DPI shift, X/Y)
        let p = ctl.ctl.settings.profile();
        let dpi_shift = buttons::held(&p.buttons, pressed, Function::DpiShift);
        ctl.ctl.dpi_shift = dpi_shift;
        let (cx, cy) = if dpi_shift {
            (p.shift_cpi, p.shift_cpi)
        } else {
            p.current_cpi_xy()
        };
        // Sensor registers, and any scaling after rotation (screen Y).
        let plan = orient::cpi_plan(&ctl.ctl.settings.sensor, cx, cy);
        let want = plan.sensor;
        if scale.params() != plan.scale {
            scale = Scale::new(plan.scale);
        }
        if sensor_ok && config::SENSOR_APPLY_CPI && applied_cpi != Some(want) {
            applied_cpi = sensor.set_cpi_xy(want.0, want.1).is_ok().then_some(want);
        }

        // --- Macro
        let map = ctl.ctl.settings.profile().buttons;
        let recording = buttons::held(&map, pressed, Function::MacroRecord);
        if recording != record_held {
            if recording {
                macro_rec.start_recording(ms, live);
            } else {
                macro_rec.finish_recording(ms);
            }
            record_held = recording;
        }
        macro_rec.record(ms, live);
        if suspended || !configured {
            macro_rec.pause();
        }
        let hid_buttons = live | macro_rec.output(ms);
        ctl.ctl.macro_state = macro_rec.state();

        // --- LEDs
        if ms.is_multiple_of(config::LED_FRAME_MS) {
            let idle_level = idle.level(ms, &ctl.ctl.settings.idle);
            let p = ctl.ctl.settings.profile();
            let frame = Frame {
                colour: p.colour,
                brightness: p.brightness,
                lighting: p.lighting,
                indicators: ctl.ctl.settings.indicators,
                macro_state: macro_rec.state(),
                suspended,
                sensor_missing: !sensor_ok,
                idle_level,
            };
            let colours = lighting.render(ms, &frame);
            ctl.ctl.host_led = lighting.host();
            if leds_ok && colours != shown {
                leds_ok = leds.set_zone_colours(&colours).is_ok();
                shown = colours;
            }
        }

        // --- Save settings
        let due = dirty_since.is_some_and(|t| ms.wrapping_sub(t) >= config::SAVE_DELAY_MS);
        if save_now || due {
            let current = ctl.ctl.settings;
            if last_saved != Some(current) {
                match store.save(&current) {
                    Ok(()) => last_saved = Some(current),
                    Err(_) => defmt::warn!("settings save failed"),
                }
            }
            dirty_since = None;
        }

        // --- Sensor
        if sensor_ok {
            if let Ok(burst) = sensor.read_burst() {
                let (sx, sy) = burst.deltas();
                let (rx, ry) = orient.apply(sx, sy);
                let (dx, dy) = scale.apply(rx, ry);
                motion.add_motion(dx, dy);
                let s = &ctl.ctl.settings;
                idle.motion(ms, dx, dy, s.idle.wake_counts(want.0.max(want.1)));
            }
        }

        // --- Event report (control interface)
        let state_now = ctl.ctl.event_report(0);
        if state_now[2..] != event_state[2..] {
            event_flags |= event::STATE;
            event_state = state_now;
        }
        if ctl.ctl.settings != event_settings {
            event_flags |= event::SETTINGS;
            event_settings = ctl.ctl.settings;
        }
        if !configured {
            event_flags = 0;
        } else if event_flags != 0 {
            // Retried every tick until the host reads the previous one.
            if ctl.send_event(&ctl.ctl.event_report(event_flags)).is_ok() {
                event_flags = 0;
            }
        }

        // --- Report
        if !configured {
            motion.clear();
            sent_buttons = 0;
            continue;
        }
        if motion.is_empty() && hid_buttons == sent_buttons {
            continue;
        }
        if ms.wrapping_sub(last_report) < u32::from(input_cfg.poll_ms) {
            continue; // report rate limit: keep accumulating
        }
        let boot = matches!(hid.get_protocol_mode(), Ok(HidProtocolMode::Boot));
        let (x, y, w) = if boot {
            motion.peek(127, 0)
        } else {
            motion.peek(i16::MAX, 127)
        };
        let report = MouseReport {
            buttons: hid_buttons,
            x,
            y,
            wheel: w,
            pan: 0,
        };
        let res = if boot {
            hid.push_raw_input(&report.to_boot_bytes())
        } else {
            hid.push_raw_input(&report.to_bytes())
        };
        match res {
            Ok(_) => {
                motion.commit(x, y, w);
                if boot {
                    // Boot reports have no wheel; drop it rather than queue.
                    let (_, _, rest) = motion.peek(0, 127);
                    motion.commit(0, 0, rest);
                }
                sent_buttons = hid_buttons;
                last_report = ms;
            }
            Err(UsbError::WouldBlock) => {} // keep accumulating
            Err(_) => {}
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
