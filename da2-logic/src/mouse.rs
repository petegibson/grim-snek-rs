//! The main loop's decisions, independent of the hardware, so the host
//! tests cover them. The firmware (`firmware/src/app.rs`) does the I/O and
//! calls these once per 1 ms tick, in this order:
//!
//! 1. [`Mouse::host`] with the work queued by host writes;
//! 2. [`Mouse::tick`] with the raw button sample: debounce, profile / DPI /
//!    macro actions, DPI shift, the CPI plan ([`Mouse::sensor_cpi`]);
//! 3. [`Mouse::motion`] with the sensor's deltas (and [`Mouse::wheel`]
//!    whenever the wheel steps);
//! 4. [`Mouse::leds`], [`Mouse::event`] and [`Mouse::report`] for what to
//!    send, then [`Mouse::save`] for a settings write.
//!
//! Settings are written when the mouse is idle, not mid-movement: a flash
//! write stalls the loop for a few milliseconds.

use crate::buttons::{self, Function, NUM_INPUTS};
use crate::ctl::{Command, Ctl, Pending, EVENT_LEN};
use crate::debounce::DebounceBank;
use crate::hid::{MouseReport, REPORT_LEN};
use crate::idle::Idle;
use crate::input::InputConfig;
use crate::dither::{Dither, Outputs, DITHER_MS};
use crate::lighting::{Frame, Levels, Lighting, NUM_ZONES};
use crate::macro_rec::Macro;
use crate::motion::MotionAccumulator;
use crate::orient::{self, Orientation, Scale};
use crate::settings::Settings;

/// LED frame period (ms): effects animate at 50 Hz; the LED driver is only
/// written when a colour changes.
pub const LED_FRAME_MS: u32 = 20;
/// A settings change is saved no sooner than this after it (ms), so a burst
/// of DPI clicks costs one flash write.
pub const SAVE_DELAY_MS: u32 = 2000;
/// ... and only once the mouse has been still (no motion, buttons or wheel)
/// this long (ms), so the write does not stall it mid-movement.
pub const SAVE_QUIET_MS: u32 = 1000;
/// ... unless it has not been still for this long after the change (ms).
pub const SAVE_MAX_MS: u32 = 60_000;
/// USB suspend must last this long before the mouse may signal a remote
/// wakeup (ms; the USB 2.0 spec says at least 5).
pub const WAKE_AFTER_SUSPEND_MS: u32 = 10;
/// Suspended this long without remote wakeup allowed: the sensor can be
/// shut down (ms).
pub const SENSOR_SLEEP_MS: u32 = 500;
/// After a resume, the sensor's power-up (which blocks the loop for
/// ~100 ms) waits this long (ms), until the host's resume requests are done.
pub const SENSOR_WAKE_DELAY_MS: u32 = 200;

/// USB device state for this tick.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Usb {
    pub configured: bool,
    pub suspended: bool,
    /// The host allows remote wakeup.
    pub remote_wakeup: bool,
}

/// A mouse report to send ([`Mouse::report`]); pass it back to
/// [`Mouse::report_sent`] once the endpoint took it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Report {
    bytes: [u8; REPORT_LEN],
    len: usize,
    boot: bool,
    report: MouseReport,
}

impl Report {
    pub fn bytes(&self) -> &[u8] {
        &self.bytes[..self.len]
    }
}

pub struct Mouse {
    debounce: DebounceBank<NUM_INPUTS>,
    input: InputConfig,
    orient: Orientation,
    scale: Scale,
    sensor_cpi: (u16, u16),
    wake_counts: u32,
    idle: Idle,
    lighting: Lighting,
    levels: Levels,
    dither: Dither,
    shown: Option<Outputs>,
    macro_rec: Macro,
    record_held: bool,
    motion: MotionAccumulator,
    hid_buttons: u8,
    sent_buttons: u8,
    last_report: u32,
    usb: Usb,
    suspended_since: u32,
    resumed_at: u32,
    wake_pending: bool,
    sensor_asleep: bool,
    // What the last event report covered, and the reasons still to send.
    event_state: [u8; 1 + EVENT_LEN],
    event_settings: Settings,
    event_flags: u8,
    // Saving.
    last_saved: Option<Settings>,
    dirty_since: Option<u32>,
    save_requested: bool,
    last_input: u32,
}

impl Mouse {
    /// `saved`: the settings in flash, if any.
    pub fn new(ctl: &Ctl, saved: Option<Settings>, now: u32) -> Self {
        let s = &ctl.settings;
        let mut m = Self {
            debounce: DebounceBank::new(s.input.debounce_modes()),
            input: s.input,
            orient: Orientation::new(s.sensor),
            scale: Scale::new((1, 1, 1)),
            sensor_cpi: (0, 0),
            wake_counts: 0,
            idle: Idle::new(now),
            lighting: Lighting::new(),
            levels: [[0; 3]; NUM_ZONES],
            dither: Dither::new(),
            shown: None,
            macro_rec: Macro::new(),
            record_held: false,
            motion: MotionAccumulator::new(),
            hid_buttons: 0,
            sent_buttons: 0,
            last_report: now,
            usb: Usb::default(),
            suspended_since: now,
            resumed_at: now,
            wake_pending: false,
            sensor_asleep: false,
            event_state: ctl.event_report(0),
            event_settings: *s,
            event_flags: 0,
            last_saved: saved,
            dirty_since: None,
            save_requested: false,
            last_input: now,
        };
        m.plan_cpi(s, false);
        m
    }

    /// Applies the work queued by host writes. For [`Command::Reload`] the
    /// caller loads the saved settings into `ctl.settings` first.
    pub fn host(&mut self, ctl: &mut Ctl, now: u32, p: &Pending) {
        if let Some(led) = p.led {
            self.lighting.set_host(now, led);
        }
        if p.wake {
            self.idle.activity(now);
        }
        let (mut profile, mut changed) = (p.profile_changed, p.settings_changed);
        match p.command {
            Some(Command::Save) => self.save_requested = true,
            Some(Command::Reload) => profile = true,
            Some(Command::Defaults) => {
                ctl.settings = Settings::default();
                profile = true;
                changed = true;
            }
            None => {}
        }
        self.settings_changed(ctl, now, profile, changed);
        if ctl.settings.input != self.input {
            self.input = ctl.settings.input;
            self.debounce.set_modes(self.input.debounce_modes());
        }
        if ctl.settings.sensor != self.orient.config() {
            self.orient = Orientation::new(ctl.settings.sensor);
        }
    }

    /// One tick with the raw button sample (bit i = input i pressed).
    pub fn tick(&mut self, ctl: &mut Ctl, now: u32, raw: u16, usb: Usb) {
        if usb.suspended && !self.usb.suspended {
            self.suspended_since = now;
        }
        if !usb.suspended && self.usb.suspended {
            self.resumed_at = now;
        }
        if !usb.suspended {
            self.wake_pending = false;
        }
        self.usb = usb;

        let (pressed, changed) = self.debounce.update(raw);
        if changed != 0 {
            self.input_activity(now);
            if pressed & changed != 0 {
                self.wake_if_suspended();
            }
            let map = ctl.settings.profile().buttons;
            let act = buttons::actions(&map, pressed, changed);
            if act.profile {
                ctl.settings.next_profile();
                self.settings_changed(ctl, now, true, true);
            } else {
                let p = ctl.settings.profile_mut();
                if (act.dpi_up && p.stage_up()) | (act.dpi_down && p.stage_down()) {
                    let (stage, count) = (p.stage, p.stage_count);
                    if ctl.settings.indicators.dpi {
                        self.lighting.flash_dpi(now, stage, count);
                    }
                    self.settings_changed(ctl, now, false, true);
                }
                if act.macro_toggle {
                    self.macro_rec.toggle(now);
                }
            }
        }

        let map = ctl.settings.profile().buttons;
        let shift = buttons::held(&map, pressed, Function::DpiShift);
        ctl.dpi_shift = shift;
        self.plan_cpi(&ctl.settings, shift);

        let live = buttons::hid_buttons(&map, pressed);
        let recording = buttons::held(&map, pressed, Function::MacroRecord);
        if recording != self.record_held {
            if recording {
                self.macro_rec.start_recording(now, live);
            } else {
                self.macro_rec.finish_recording(now);
            }
            self.record_held = recording;
        }
        self.macro_rec.record(now, live);
        if usb.suspended || !usb.configured {
            self.macro_rec.pause();
        }
        self.hid_buttons = live | self.macro_rec.output(now);
        ctl.macro_state = self.macro_rec.state();
    }

    /// CPI for the sensor's own X and Y resolution registers.
    pub fn sensor_cpi(&self) -> (u16, u16) {
        self.sensor_cpi
    }

    /// Sensor deltas, in the sensor's axes.
    pub fn motion(&mut self, now: u32, sx: i16, sy: i16) {
        if sx == 0 && sy == 0 {
            return;
        }
        self.last_input = now;
        let (rx, ry) = self.orient.apply(sx, sy);
        let (dx, dy) = self.scale.apply(rx, ry);
        self.motion.add_motion(dx, dy);
        // Deliberate movement (not vibration) wakes the LEDs and the host.
        if self.idle.motion(now, dx, dy, self.wake_counts) {
            self.wake_if_suspended();
        }
    }

    /// Wheel detents.
    pub fn wheel(&mut self, now: u32, steps: i8) {
        if steps != 0 {
            self.motion.add_wheel(steps);
            self.input_activity(now);
            self.wake_if_suspended();
        }
    }

    /// LED driver registers to write, when they changed: the lighting is
    /// computed every [`LED_FRAME_MS`] and dithered every [`DITHER_MS`]
    /// (`crate::dither`). Call [`Mouse::leds_lost`] if the write fails.
    pub fn leds(&mut self, ctl: &mut Ctl, now: u32, sensor_missing: bool) -> Option<Outputs> {
        if now.is_multiple_of(LED_FRAME_MS) {
            self.levels = self.render_leds(ctl, now, sensor_missing);
        }
        if !now.is_multiple_of(DITHER_MS) {
            return None;
        }
        let out = self.dither.frame(&self.levels);
        if self.shown == Some(out) {
            return None;
        }
        self.shown = Some(out);
        Some(out)
    }

    fn render_leds(&mut self, ctl: &mut Ctl, now: u32, sensor_missing: bool) -> Levels {
        let idle_level = self.idle.level(now, &ctl.settings.idle);
        let p = ctl.settings.profile();
        let frame = Frame {
            colour: p.colour,
            brightness: p.brightness,
            lighting: p.lighting,
            indicators: ctl.settings.indicators,
            macro_state: self.macro_rec.state(),
            suspended: self.usb.suspended,
            sensor_missing,
            idle_level,
        };
        let levels = self.lighting.render_levels(now, &frame);
        ctl.host_led = self.lighting.host();
        levels
    }

    /// The LED driver lost what it showed (write failed, restarted): send
    /// the next frame in full.
    pub fn leds_lost(&mut self) {
        self.shown = None;
    }

    /// Event report to queue on the control interface, if any; call
    /// [`Mouse::event_sent`] once queued (retry next tick otherwise).
    pub fn event(&mut self, ctl: &Ctl) -> Option<[u8; 1 + EVENT_LEN]> {
        use crate::ctl::event;
        let state = ctl.event_report(0);
        if state[2..] != self.event_state[2..] {
            self.event_flags |= event::STATE;
            self.event_state = state;
        }
        if ctl.settings != self.event_settings {
            self.event_flags |= event::SETTINGS;
            self.event_settings = ctl.settings;
        }
        if !self.usb.configured {
            self.event_flags = 0;
        }
        (self.event_flags != 0).then(|| ctl.event_report(self.event_flags))
    }

    pub fn event_sent(&mut self) {
        self.event_flags = 0;
    }

    /// The mouse report to send now, if any (something changed and the
    /// report interval has passed). `boot`: the host selected the boot
    /// protocol.
    pub fn report(&mut self, now: u32, boot: bool) -> Option<Report> {
        if !self.usb.configured {
            self.motion.clear();
            self.sent_buttons = 0;
            return None;
        }
        if self.motion.is_empty() && self.hid_buttons == self.sent_buttons {
            return None;
        }
        if now.wrapping_sub(self.last_report) < u32::from(self.input.poll_ms) {
            return None; // report rate limit: keep accumulating
        }
        let (x, y, wheel) = if boot {
            self.motion.peek(127, 0)
        } else {
            self.motion.peek(i16::MAX, 127)
        };
        let report = MouseReport {
            buttons: self.hid_buttons,
            x,
            y,
            wheel,
            pan: 0,
        };
        let mut bytes = [0u8; REPORT_LEN];
        let len = if boot {
            let b = report.to_boot_bytes();
            bytes[..b.len()].copy_from_slice(&b);
            b.len()
        } else {
            bytes = report.to_bytes();
            REPORT_LEN
        };
        Some(Report {
            bytes,
            len,
            boot,
            report,
        })
    }

    /// `r` was queued on the endpoint at `now`.
    pub fn report_sent(&mut self, now: u32, r: &Report) {
        let m = &r.report;
        self.motion.commit(m.x, m.y, m.wheel);
        if r.boot {
            // Boot reports have no wheel; drop it rather than queue.
            let (_, _, rest) = self.motion.peek(0, 127);
            self.motion.commit(0, 0, rest);
        }
        self.sent_buttons = m.buttons;
        self.last_report = now;
    }

    /// True once if the host should be woken from suspend now (it allows
    /// remote wakeup, and a click, wheel step or deliberate movement came
    /// after the suspend settled).
    pub fn take_wake(&mut self, now: u32) -> bool {
        let ready = now.wrapping_sub(self.suspended_since) >= WAKE_AFTER_SUSPEND_MS;
        if self.wake_pending && ready && self.usb.suspended && self.usb.remote_wakeup {
            self.wake_pending = false;
            return true;
        }
        false
    }

    /// Whether the sensor should be shut down now: from [`SENSOR_SLEEP_MS`]
    /// into a suspend in which the host does not allow remote wakeup (so
    /// motion has nothing to wake) until [`SENSOR_WAKE_DELAY_MS`] after the
    /// resume.
    pub fn sensor_sleep(&mut self, now: u32) -> bool {
        if self.usb.suspended {
            if self.usb.remote_wakeup {
                self.sensor_asleep = false;
            } else if now.wrapping_sub(self.suspended_since) >= SENSOR_SLEEP_MS {
                self.sensor_asleep = true;
            }
        } else if now.wrapping_sub(self.resumed_at) >= SENSOR_WAKE_DELAY_MS {
            self.sensor_asleep = false;
        }
        self.sensor_asleep
    }

    /// Settings to write to flash now, if due: on request, when the USB
    /// suspends, or [`SAVE_DELAY_MS`] after the last change once the mouse
    /// is still. Call [`Mouse::saved`] with the outcome.
    pub fn save(&mut self, ctl: &Ctl, now: u32) -> Option<Settings> {
        let due = self.save_requested
            || self.dirty_since.is_some_and(|t| {
                let dirty = now.wrapping_sub(t);
                let quiet = now.wrapping_sub(self.last_input);
                self.usb.suspended
                    || (dirty >= SAVE_DELAY_MS && (quiet >= SAVE_QUIET_MS || dirty >= SAVE_MAX_MS))
            });
        if !due {
            return None;
        }
        self.save_requested = false;
        self.dirty_since = None;
        (self.last_saved != Some(ctl.settings)).then_some(ctl.settings)
    }

    /// Outcome of writing `s` (from [`Mouse::save`]); a failure retries
    /// after [`SAVE_DELAY_MS`].
    pub fn saved(&mut self, now: u32, s: Settings, ok: bool) {
        if ok {
            self.last_saved = Some(s);
        } else {
            self.dirty_since = Some(now);
        }
    }

    /// Settings not yet in flash (to write before a reset).
    pub fn unsaved(&self, ctl: &Ctl) -> Option<Settings> {
        (self.last_saved != Some(ctl.settings)).then_some(ctl.settings)
    }

    fn settings_changed(&mut self, ctl: &Ctl, now: u32, profile: bool, settings: bool) {
        if profile {
            self.macro_rec.pause();
            if ctl.settings.indicators.profile_blink {
                self.lighting.flash_profile(now);
            }
        }
        if profile || settings {
            self.dirty_since = Some(now);
        }
    }

    fn input_activity(&mut self, now: u32) {
        self.idle.activity(now);
        self.last_input = now;
    }

    fn wake_if_suspended(&mut self) {
        if self.usb.suspended {
            self.wake_pending = true;
        }
    }

    fn plan_cpi(&mut self, s: &Settings, shift: bool) {
        let p = s.profile();
        let (cx, cy) = if shift {
            (p.shift_cpi, p.shift_cpi)
        } else {
            p.current_cpi_xy()
        };
        let plan = orient::cpi_plan(&s.sensor, cx, cy);
        self.sensor_cpi = plan.sensor;
        if self.scale.params() != plan.scale {
            self.scale = Scale::new(plan.scale);
        }
        self.wake_counts = s.idle.wake_counts(plan.sensor.0.max(plan.sensor.1));
    }
}

#[cfg(test)]
mod tests {
    use crate::dpi::Rgb;
    use super::*;
    use crate::ctl::event;

    const UP: Usb = Usb {
        configured: true,
        suspended: false,
        remote_wakeup: false,
    };
    const LEFT: u16 = 1 << 0;
    const DPI_UP: u16 = 1 << 5;

    struct T {
        ctl: Ctl,
        m: Mouse,
        now: u32,
        sent: Vec<Report>,
    }

    impl T {
        fn new() -> Self {
            let ctl = Ctl::new(Settings::default(), [0, 1, 0]);
            let m = Mouse::new(&ctl, Some(Settings::default()), 0);
            Self {
                ctl,
                m,
                now: 0,
                sent: vec![],
            }
        }

        /// Runs `ms` ticks with `raw` buttons and sensor deltas `(sx, sy)`
        /// each tick, sending every report.
        fn run(&mut self, ms: u32, raw: u16, (sx, sy): (i16, i16), usb: Usb) {
            for _ in 0..ms {
                self.now += 1;
                let p = self.ctl.take_pending();
                self.m.host(&mut self.ctl, self.now, &p);
                self.m.tick(&mut self.ctl, self.now, raw, usb);
                self.m.motion(self.now, sx, sy);
                if let Some(r) = self.m.report(self.now, false) {
                    self.m.report_sent(self.now, &r);
                    self.sent.push(r);
                }
            }
        }

        /// A settings change, as the host would make it.
        fn change(&mut self, brightness: u8) {
            self.ctl.settings.profiles[0].brightness = brightness;
            let p = Pending {
                settings_changed: true,
                ..Pending::default()
            };
            self.m.host(&mut self.ctl, self.now, &p);
        }

        fn save(&mut self) -> Option<Settings> {
            let s = self.m.save(&self.ctl, self.now);
            if let Some(s) = s {
                self.m.saved(self.now, s, true);
            }
            s
        }
    }

    #[test]
    fn left_click_reports_on_the_first_sample() {
        let mut t = T::new();
        t.run(1, LEFT, (0, 0), UP);
        assert_eq!(t.sent.len(), 1);
        assert_eq!(t.sent[0].bytes()[0], 1);
        t.run(5, LEFT, (0, 0), UP);
        assert_eq!(t.sent.len(), 1); // nothing new
        t.run(1, 0, (0, 0), UP);
        assert_eq!(t.sent[1].bytes()[0], 0);
    }

    #[test]
    fn motion_is_rate_limited_and_accumulated() {
        let mut t = T::new();
        t.ctl.settings.input.poll_ms = 4;
        t.run(1, 0, (0, 0), UP); // apply the input setting
        // Ticks 2..=9 move; reports at 4 (ticks 2-4) and 8 (ticks 5-8).
        t.run(8, 0, (3, -2), UP);
        let x: Vec<i16> = t.sent.iter().map(|r| r.report.x).collect();
        assert_eq!(x, [9, 12]);
        assert_eq!(t.sent[1].report.y, -8);
    }

    #[test]
    fn unconfigured_drops_motion() {
        let mut t = T::new();
        t.run(3, 0, (5, 5), Usb::default());
        assert!(t.sent.is_empty());
        t.run(1, 0, (1, 0), UP);
        assert_eq!(t.sent[0].report.x, 1);
    }

    #[test]
    fn dpi_click_changes_cpi_and_saves_once_still() {
        let mut t = T::new();
        let cpi0 = t.m.sensor_cpi();
        t.run(5, DPI_UP, (0, 0), UP); // mechanical: 3 ms debounce
        t.run(10, 0, (0, 0), UP);
        assert_ne!(t.m.sensor_cpi(), cpi0);
        // Moving: not saved even after the delay...
        t.run(SAVE_DELAY_MS + 500, 0, (1, 0), UP);
        assert_eq!(t.save(), None);
        // ... until the mouse has been still for a while.
        t.run(SAVE_QUIET_MS - 1, 0, (0, 0), UP);
        assert_eq!(t.save(), None);
        t.run(1, 0, (0, 0), UP);
        let s = t.save().expect("due");
        assert_eq!(s.profile().stage, Settings::default().profile().stage + 1);
        assert_eq!(t.save(), None);
        assert_eq!(t.m.unsaved(&t.ctl), None);
    }

    #[test]
    fn save_cap_suspend_request_and_failure() {
        // Continuous motion: saved anyway after SAVE_MAX_MS.
        let mut t = T::new();
        t.change(7);
        t.run(SAVE_MAX_MS - 1, 0, (1, 0), UP);
        assert_eq!(t.save(), None);
        t.run(1, 0, (1, 0), UP);
        assert!(t.save().is_some());
        // Suspend saves at once.
        t.change(8);
        t.run(1, 0, (0, 0), UP);
        assert_eq!(t.save(), None);
        t.run(1, 0, (0, 0), Usb { suspended: true, ..UP });
        assert!(t.save().is_some());
        // An explicit save request, even with nothing new: nothing to write.
        t.ctl.set_report(crate::ctl::id::COMMAND, &[crate::ctl::id::COMMAND, 1]);
        t.run(1, 0, (0, 0), UP);
        assert_eq!(t.save(), None);
        // A failed write retries later.
        t.ctl.settings.profiles[0].brightness = 9;
        t.ctl.set_report(crate::ctl::id::COMMAND, &[crate::ctl::id::COMMAND, 1]);
        t.run(1, 0, (0, 0), UP);
        let s = t.m.save(&t.ctl, t.now).unwrap();
        t.m.saved(t.now, s, false);
        assert_eq!(t.save(), None);
        t.run(SAVE_DELAY_MS, 0, (0, 0), UP);
        assert!(t.save().is_some());
    }

    #[test]
    fn remote_wakeup_on_click_wheel_or_deliberate_motion() {
        let mut t = T::new();
        let sus = Usb {
            configured: false,
            suspended: true,
            remote_wakeup: true,
        };
        t.run(1, 0, (0, 0), sus);
        // A click right after the suspend waits for it to settle.
        t.run(1, LEFT, (0, 0), sus);
        assert!(!t.m.take_wake(t.now));
        t.run(WAKE_AFTER_SUSPEND_MS, LEFT, (0, 0), sus);
        assert!(t.m.take_wake(t.now));
        assert!(!t.m.take_wake(t.now));
        // Vibration does not wake; deliberate movement does.
        t.run(1, 0, (0, 0), UP);
        t.run(20, 0, (0, 0), sus);
        t.run(50, 0, (1, -1), sus);
        t.run(50, 0, (-1, 1), sus);
        assert!(!t.m.take_wake(t.now));
        t.run(10, 0, (100, 0), sus);
        assert!(t.m.take_wake(t.now));
        // Wheel.
        t.m.wheel(t.now, 1);
        t.now += 1;
        assert!(t.m.take_wake(t.now));
        // Not allowed by the host: no wake, and the sensor may sleep.
        let no = Usb { remote_wakeup: false, ..sus };
        t.run(1, 0, (0, 0), UP);
        t.run(SENSOR_SLEEP_MS - 1, 0, (0, 0), no);
        assert!(!t.m.sensor_sleep(t.now));
        t.run(2, LEFT, (0, 0), no);
        assert!(!t.m.take_wake(t.now));
        assert!(t.m.sensor_sleep(t.now));
        // Stays off until a while after the resume.
        t.run(SENSOR_WAKE_DELAY_MS, 0, (0, 0), UP); // resumed at the first
        assert!(t.m.sensor_sleep(t.now));
        t.run(1, 0, (0, 0), UP);
        assert!(!t.m.sensor_sleep(t.now));
        assert!(!Mouse::new(&t.ctl, None, 0).sensor_sleep(1000));
    }

    #[test]
    fn events_for_profile_switch_and_host_settings() {
        let mut t = T::new();
        t.run(1, 0, (0, 0), UP);
        assert_eq!(t.m.event(&t.ctl), None);
        t.run(1, 1 << 7, (0, 0), UP); // profile button (needs debounce)
        t.run(5, 1 << 7, (0, 0), UP);
        let e = t.m.event(&t.ctl).unwrap();
        assert_eq!(e[1], event::STATE | event::SETTINGS);
        assert_eq!(e[2], 1);
        // Not taken: still pending next tick.
        assert!(t.m.event(&t.ctl).is_some());
        t.m.event_sent();
        assert_eq!(t.m.event(&t.ctl), None);
    }

    #[test]
    fn leds_written_only_on_change_and_after_loss() {
        let mut t = T::new();
        t.run(19, 0, (0, 0), UP);
        assert_eq!(t.now, 19);
        assert!(t.m.leds(&mut t.ctl, 19, false).is_none()); // not a dither tick
        assert!(t.m.leds(&mut t.ctl, 20, false).is_some());
        assert!(t.m.leds(&mut t.ctl, 22, false).is_none()); // unchanged
        assert!(t.m.leds(&mut t.ctl, 40, false).is_none());
        t.m.leds_lost();
        assert!(t.m.leds(&mut t.ctl, 60, false).is_some());
    }

    #[test]
    fn dim_leds_dither_between_frames() {
        let mut t = T::new();
        t.run(19, 0, (0, 0), UP);
        // Brightness 3 of green 0xA0: 1.88 PWM steps, between 2 × 11/12 and 2.
        let p = &mut t.ctl.settings.profiles[0];
        p.colour = Rgb::new(0, 0xA0, 0);
        p.lighting = crate::lighting::ProfileLighting::uniform(p.colour);
        p.brightness = 3;
        let writes = (20..60).step_by(2).filter(|&ms| t.m.leds(&mut t.ctl, ms, false).is_some()).count();
        assert!(writes >= 10, "{writes} writes");
    }

    #[test]
    fn screen_y_scales_after_rotation() {
        let mut t = T::new();
        let p = &mut t.ctl.settings.profiles[0];
        p.cpi_y[p.stage as usize] = 400;
        let x = p.current_cpi();
        t.ctl.settings.sensor.rotation_deg = 90;
        t.ctl.settings.sensor.screen_y = true;
        t.run(1, 0, (0, 0), UP);
        assert_eq!(t.m.sensor_cpi(), (x, x));
        let n = t.sent.len();
        t.run(1, 0, (i16::try_from(x).unwrap(), 0), UP); // sideways = screen vertical
        assert_eq!((t.sent[n].report.x, t.sent[n].report.y), (0, 400));
    }

    #[test]
    fn eager_mechanical_debounce_takes_effect() {
        let mut t = T::new();
        t.ctl.settings.input.mech_eager = true;
        t.run(1, 0, (0, 0), UP);
        let n = t.sent.len();
        t.run(1, 1 << 3, (0, 0), UP); // side button: no 3 ms wait
        assert_eq!(t.sent[n].bytes()[0], 1 << 3);
    }
}
