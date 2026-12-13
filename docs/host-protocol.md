# Profiles, LEDs, macros and the host control protocol

## Behaviour on the mouse

**Profiles.** Three profiles, each with its own lighting (colour,
brightness, optional per-LED colours and effect), DPI stages (1–5, each
with optional separate Y CPI), DPI-shift CPI and button map. The
underside profile button cycles 1 → 2 → 3 and all LEDs blink the new
profile's colour three times (can be turned off). The profile button
always cycles profiles (it cannot be remapped), so a profile can never
lock you in.

| Default | Colour | DPI stages | Buttons |
|---|---|---|---|
| 1 desktop | green | 800 / **1600** / 3200 / 6400 | standard |
| 2 gaming | red | 400 / **800** / 1600 / 3200 | standard |
| 3 macro | orange | 800 / **1600** / 3200 / 6400 | rear side = record macro, front side = pause/resume |

**DPI.** DPI up/down step through the profile's stages (no wrap). The
wheel LED shows the new stage for 1.5 s: blue for the lowest stage, fading
to white for the highest. The indicator can be turned off or its duration
changed (report `0x22`, `da2ctl.py indicators`).

* **Separate X/Y CPI:** each stage can have its own Y CPI (0 = same as X).
  With profile 1's default stages (800 / 1600 / 3200 / 6400), `da2ctl.py
  profile 1 --y-cpi 400,1200` makes stage 1 800 × 400 (X × Y) and stage 2
  1600 × 1200, and leaves stages 3 and 4 equal. X and Y are the
  pointer's axes; with *swap X/Y* (below) the firmware writes them to the
  swapped sensor registers. By default the sensor applies them along the
  mouse's own axes and rotation then turns the motion, so with a rotation
  "Y" is the mouse's forward/back direction. With *Y along the screen*
  (`da2ctl.py sensor --y-axis screen`) it is the pointer's vertical at any
  rotation instead: the sensor runs at the higher of the two CPIs and the
  firmware scales the other screen axis down after rotating, carrying the
  remainder so no movement is lost (it never scales up, so motion is never
  coarser than the sensor measured). Without rotation the two are the same.
  To check it, `da2ctl.py motion` adds up the counts the mouse
  sends and converts them to mm at the current X and Y CPI: move the
  mouse along a ruler and both axes should read the distance moved.
* **DPI shift:** map a button to *dpi-shift* (`0x13`) and, while it is
  held, both axes use the profile's shift CPI (default 400): `da2ctl.py
  profile 1 --button forward=dpi-shift --shift-cpi 400`. Releasing it
  returns to the current stage. It does not change the saved stage.

**Lighting.** Each profile's LEDs show its colour at its brightness, or,
with per-LED colours, one colour each for bottom, logo and wheel. An
effect animates them: solid, blink (on for the first half of each
period), breathe (fade up and down once per period), spectrum (the whole
colour wheel once per period; colours are ignored) or fade (through the
bottom, logo and wheel colours in turn, once per period). Effect periods
are at least 100 ms.

Each LED can run behind the others by part of a period, so effects move
across the LEDs: logo and wheel taking turns, a rainbow spread over them,
or colours flowing from one to the next (protocol 8).

```sh
da2ctl.py profile 1 --zones ff0000 00ff00 0000ff --effect breathe --period 3000
da2ctl.py profile 2 --effect spectrum --period 8000
da2ctl.py profile 1 --effect breathe --phase 0 0 180   # logo and wheel take turns
da2ctl.py profile 2 --effect spectrum --phase 0 120 240
da2ctl.py profile 3 --zones ff0000 ff00ff 0000ff --effect fade --period 6000 --phase 0 0 120
da2ctl.py profile 1 --zones off --effect solid  # back to the profile colour
```

**Sensor orientation and rotation.** A device-wide setting (report
`0x32`, `da2ctl.py sensor`): swap X/Y, invert X, invert Y, applied in that
order, then a rotation of −180 to 180 degrees. Positive rotation turns the
pointer's motion clockwise on screen: if moving the mouse straight away
from you sends the pointer up and to the left, rotate by a positive angle.
Orientation is for porting to boards that mount the sensor differently;
the default (none) is right for the DeathAdder V2. Rotation keeps the
fractions between reports, so slow movement stays smooth.

**Report rate and debounce.** A device-wide setting (report `0x33`,
`da2ctl.py input`). Report rate 1000 (default), 500, 250 or 125 Hz: the
firmware sends at most one mouse report per interval and accumulates
motion in between, so nothing is lost. Debounce: the left and right
buttons are optical and report at once, then ignore changes for the
*lockout* (default 1 ms, 0–30). The other buttons are mechanical: a
press must be stable for *press* ms (default 3) and a release for
*release* ms (default 5), each 1–30. Raise them if a worn switch
double-clicks; each ms adds that much latency. Alternatively the
mechanical buttons can be **eager** (`da2ctl.py input --mechanical
eager`, protocol 6): they report the first edge at once, like the optical
ones, and then ignore changes for *press* ms after a press and *release*
ms after a release while the contacts bounce. That removes the delay, but
a single noise spike counts as a click.

**Macro (profile 3).**
* Hold the rear side button and click: left, right, middle and the side
  buttons as mapped are recorded with their timing (and still sent to
  the PC). All LEDs pulse red while recording.
* Release the rear side button: the recording loops continuously. The loop
  length is the whole time the button was held, so pauses before the first
  and after the last click are kept. LEDs pulse faint green while playing.
* Front side button: pause / resume (resume restarts the loop).
* Tap the rear side button without clicking: stop and clear.
* Playback also stops when you switch profile, the PC suspends, or USB
  resets. Recordings live in RAM only (lost on unplug); up to 256 button
  changes and 10 minutes.

**Scroll wheel.** The encoder geometry and direction are device-wide
settings (report `0x31`, `da2ctl.py wheel`), so the firmware can drive
other wheel encoders:

| Setting | Default (test mouse) | Meaning |
|---|---|---|
| transitions per detent | 2 | quadrature transitions per bump: 2 or 4 |
| detents per turn | 24 | bumps per revolution; lets the decoder learn detents that sit off the usual position. 0 = unknown: no learning (plain one step per detent) |
| rest state | 00 | encoder state (A B) the wheel rests in; with 2 per detent the opposite state (11) too |
| invert | yes | reverse the scroll direction |

`detents × transitions per detent` must be at most 240. A change takes
effect immediately and clears what the decoder has learnt. `da2ctl.py
wheel-log` shows the raw states: the state(s) shown when the wheel is at
rest are the rest states, and the transitions between two rests are the
transitions per detent.

**LED priority** (highest first): PC suspended (off) → profile blink →
DPI flash (wheel only) → macro pulse → host colours → profile lighting.
After the idle timeout (below) the result is dimmed to the idle
brightness.

**LED idle timeout.** Off by default. With a timeout set, after that many
seconds without activity the LEDs fade over 2 s down to the idle
brightness, whatever they were showing. The idle brightness scales the
normal output: 0 turns the LEDs off, the default 10 leaves a faint glow
(10/255 of normal), 255 changes nothing. Waking is instant, at full
brightness. A device-wide setting (report `0x21`), saved with the
profiles:

```sh
da2ctl.py idle --timeout 1800            # fade after 30 min idle
da2ctl.py idle --brightness 0            # ... to off instead of a glow
da2ctl.py idle --wake 10                 # need 10 mm of movement to wake
da2ctl.py idle --timeout 0               # never fade (default)
```

Activity is:

* any button press or release, or a wheel step: wakes at once;
* the host writing LED colours, a profile or profile extension, the
  active profile/stage, the idle setting or the indicators (`0x20`,
  `0x10`–`0x12`, `0x18`–`0x1A`, `0x02`, `0x21`, `0x22`), reload or
  defaults: wakes at once and restarts the timeout, so a status daemon
  that sets colours keeps the LEDs lit;
* mouse movement, but only a deliberate one: the net movement within one
  second must reach the wake distance (default 5 mm, at the active DPI
  stage's CPI). Vibration from people walking past or a bumped desk
  makes the sensor report a few counts back and forth (which cancel) or a
  small one-off shift: that neither wakes the LEDs nor keeps them awake.

Macro playback is not activity: a looping macro's LEDs fade like any
other. Only the LEDs sleep: pointer motion and clicks (including macro
clicks) always reach the PC.

**Saving.** Settings (all profiles with their extensions, the active
profile, each profile's current DPI stage, and the wheel, LED idle,
indicator, sensor and input settings) are written to flash at least 2 s
after the last change, once the mouse has been still (no motion, clicks
or scrolling) for 1 s, so the few milliseconds the write takes never stall
it mid-movement; after 60 s of constant use they are written anyway. They
are also written at once when the PC suspends the mouse or a host sends
*save now*, and only if they differ from what is saved. Storage is a ring of 32 × 256-byte pages
at `0x3E000–0x3FFFF` (last 8 KiB); each save writes the next page with a
CRC and sequence number, so a power cut mid-write falls back to the
previous save. Saves from older firmware still load, with defaults for
what they lack: page format 1 has no wheel settings, format 2 no LED idle
setting, format 3 no profile extensions, indicators, sensor or input
settings (the profile lighting then follows the profile colour), format 4
no input flags, format 5 no LED phases. App updates over DFU, even a mass
erase, leave settings alone (`boot-and-flash.md`, persistent area).

## USB

The device is composite: interface 0 mouse (report protocol), interface 1
DFU runtime, interface 2 **control**: HID, vendor usage page `0xFF00`,
feature reports plus one input report, the event report `0x05`, on its
interrupt IN endpoint (10 ms interval). On Linux it appears as
`/dev/hidrawN`; `tools/da2ctl.py` finds it by VID/PID and the vendor
usage page.

Access without root needs a udev rule: `udev/70-grim-snek.rules`.

**Suspend and remote wakeup.** The mouse supports USB remote wakeup: when
the PC allows it, a click, a wheel step or deliberate movement (beyond the
LED idle *wake distance*, so vibration does not count) wakes a sleeping
PC, or a mouse that the OS suspended to save power. While suspended the
LEDs are off; if the PC does not allow wakeup, the sensor is shut down
too, and powers up again 0.2 s after the resume. On Linux, wakeup from
system sleep follows `/sys/bus/usb/devices/<dev>/power/wakeup`.

**Self-recovery.** A watchdog resets the mouse if its main loop ever
stops (about 1 s). The sensor's product ID is checked twice a second and
the LED driver is pinged; one that stops answering is restarted, first
after 1 s and then backing off to 32 s. The diagnostics report `0x07`
(`da2ctl.py diag`) counts errors, restarts and saves, the longest
main-loop pass and the last reset cause.

## Writing a configuration tool

1. Find the control interface: VID/PID `1209:0001` is the shared pid.codes
   test ID, so also check the product string (`DeathAdder V2 (open
   firmware)`) and that the report descriptor starts with usage page
   `0xFF00` (`06 00 FF`).
2. Read `0x01` info (and `0x06` for the exact build, protocol 6). Protocol version 5 or later has `0x04`
   capabilities: build the UI from its feature bits and ranges instead of
   hard-coding them, and leave out anything whose bit is clear.
3. Read the settings you show. Write a whole report back with your
   changes: keep any bytes you do not understand as you read them. A
   rejected write (a stall, `EPIPE` on Linux) changes nothing.
4. To stay in sync without polling, read input reports from the device
   (a hidraw `read()`): an event report `0x05` arrives whenever the active
   profile, DPI stage, macro state or DPI shift changes, or any setting
   changes (by the mouse's buttons or another program). Re-read what you
   show when its *settings* flag is set. Events are hints: only the
   latest state matters, and one that was queued while nobody read the
   interface may be stale.

`da2ctl.py` is a complete example in plain Python.

## Feature reports

Every report starts with its report ID. Read with GET_REPORT
(`HIDIOCGFEATURE`), write with SET_REPORT (`HIDIOCSFEATURE`). An invalid
write is stalled and changes nothing. Multi-byte values are little-endian.
Indices are 0-based on the wire (`da2ctl.py` shows them 1-based).

| ID | Bytes after ID | Access | Contents |
|---|---|---|---|
| `0x01` info | 7 | get | protocol version (7), profiles (3), max DPI stages (5), LEDs (3), firmware major, minor, patch |
| `0x02` state | 3 | get/set | active profile, its DPI stage (set: `0xFF` = keep), macro state (get only: 0 empty, 1 recording, 2 playing, 3 paused) |
| `0x03` command | 1 | set | 1 save now, 2 reload saved settings, 3 restore defaults |
| `0x04` capabilities | 36 | get | features and ranges; see below. Added in protocol version 5. |
| `0x05` event | 5 | get, input | see below; sent on the interrupt endpoint on changes, GET returns the current state with no flags. Added in protocol version 5. |
| `0x06` build | 32 | get | the firmware's `git describe --tags --dirty` text, e.g. `v0.2.0-3-g1a2b3c4-dirty`, NUL padded. Added in protocol version 6. |
| `0x08` bootloader | 32 | get | the bootloader's build (`git describe` text), NUL padded; empty for a bootloader too old to record it. Added in protocol version 7. |
| `0x07` diagnostics | 26 | get/set | health and error counters since power-up; see below. A set (any 26 bytes) zeroes the counters. Added in protocol version 6. |
| `0x10`–`0x12` profile 0–2 | 24 | get/set | see below |
| `0x18`–`0x1A` profile 0–2 extension | 28 | get/set | lighting, DPI shift, Y CPI, LED phases; see below. Writing `0x10`–`0x12` keeps the extension and vice versa. Added in protocol version 5 with 25 bytes; the LED phases were added in protocol version 8, and a 25-byte set still works (it keeps the phases). |
| `0x20` LEDs | 15 | get/set | see below |
| `0x21` LED idle | 4 | get/set | u16 idle timeout in s (0 = never, the default), wake distance in mm (0 = any motion; default 5), idle brightness 0–255 scaling the LED output (0 = off; default 10). Saved like the profiles. Added in protocol version 4. |
| `0x22` indicators | 4 | get/set | DPI indicator (0/1, default 1), its duration (u16 ms, default 1500), profile blink (0/1, default 1). Added in protocol version 5. |
| `0x30` wheel log | 50 | get | diagnostics: event count (0–8), events dropped since last read, then 8 × 6-byte events: u32 timestamp µs, flags (bits 0–1 raw encoder state A<<1\|B, bit 7 position is a learnt shifted detent), i8 wheel step sent. An event is logged for every pin change and every sample that sent a step. Reading removes the events. `da2ctl.py wheel-log` uses it. |
| `0x31` wheel config | 4 | get/set | transitions per detent (2 or 4), detents per turn (0 = no learning), rest state (A<<1\|B, 0–3), invert (0/1). Saved like the profiles. Added in protocol version 2. |
| `0x32` sensor | 3 | get/set | flags (bit 0 swap X/Y, bit 1 invert X, bit 2 invert Y, bit 3 separate Y CPI along the screen's vertical instead of the mouse's forward/back axis), i16 rotation in degrees (−180–180, positive = clockwise on screen). Default all 0. Added in protocol version 5. |
| `0x33` input | 5 | get/set | report interval in ms (1, 2, 4 or 8 = 1000, 500, 250, 125 Hz; default 1), optical lockout ms (0–30, default 1), mechanical press ms (1–30, default 3), mechanical release ms (1–30, default 5), flags (bit 0: mechanical buttons eager, default 0). Added in protocol version 5 with 4 bytes; the flags byte was added in protocol version 6. |
| `0x40` sensor init | 36 | get/set | the sensor power-up script (`sensor.md`); see below. Added in protocol version 3. |

**Profile** (24 bytes):

| Offset | Size | Field |
|---|---|---|
| 0 | 3 | colour R, G, B |
| 3 | 1 | brightness 0–255 |
| 4 | 1 | stage count 1–5 |
| 5 | 1 | current stage (< count) |
| 6 | 10 | 5 × u16 CPI, 50–20000 in steps of 50; only the first *count* are used and checked |
| 16 | 8 | button functions, inputs in order left, right, middle, rear side, front side, DPI up, DPI down, profile |

Button function codes: `0x00` none, `0x01`–`0x05` HID buttons 1–5 (left,
right, middle, back, forward), `0x10` DPI up, `0x11` DPI down, `0x12`
next profile, `0x13` DPI shift (hold; protocol 5), `0x20` macro record
(hold), `0x21` macro pause/resume. The profile input (offset 23) must be
`0x12`.

**Profile extension** (28 bytes):

| Offset | Size | Field |
|---|---|---|
| 0 | 1 | flags: bit 0 = use the per-LED colours below instead of the profile colour |
| 1 | 9 | R, G, B for bottom, logo, wheel |
| 10 | 1 | effect: 0 solid, 1 blink, 2 breathe, 3 spectrum, 4 fade (protocol 8) |
| 11 | 2 | effect period, ms (100–65535) |
| 13 | 2 | DPI-shift CPI (50–20000, steps of 50; default 400) |
| 15 | 10 | 5 × u16 Y CPI per stage: 0 = same as X, otherwise like the CPI field; only the first *count* are checked |
| 25 | 3 | LED phases, bottom, logo, wheel: how far each runs behind in the effect, in 256ths of its period (default 0; protocol 8) |

**Capabilities** (36 bytes):

| Offset | Size | Field |
|---|---|---|
| 0 | 1 | protocol version |
| 1 | 4 | feature bits: 0 profiles + state, 1 profile extension, 2 host LEDs, 3 LED idle, 4 indicators, 5 wheel log, 6 wheel config, 7 sensor orientation, 8 input timing, 9 sensor init, 10 event reports, 11 separate X/Y CPI, 12 macros, 13 screen-relative Y (sensor flag bit 3), 14 build and diagnostics reports, 15 eager mechanical debounce (input flag bit 0), 16 bootloader build report, 17 LED phases and the fade effect |
| 5 | 1 | profiles |
| 6 | 1 | max DPI stages |
| 7 | 6 | CPI minimum, maximum, step (u16 each) |
| 13 | 1 | LEDs |
| 14 | 1 | effects: bit *n* = effect code *n* supported |
| 15 | 1 | report intervals: bit *n* = 2*ⁿ* ms supported |
| 16 | 1 | max debounce, ms |
| 17 | 2 | max rotation magnitude, degrees |
| 19 | 1 | button inputs |
| 20 | 1 | the input that is always the profile button |
| 21 | 15 | supported button function codes, padded with `0xFF` |

**Diagnostics** (26 bytes; counters saturate at 65535):

| Offset | Size | Field |
|---|---|---|
| 0 | 1 | last reset cause: bit 0 power-on, 1 reset pin, 2 watchdog, 3 brown-out, 4 software (DFU, sensor script change, crash) |
| 1 | 1 | status: bit 0 sensor running, 1 LED driver running, 2 the PC allows remote wakeup |
| 2 | 1 | sensor product ID read at its last power-up |
| 3 | 1 | app starts that failed (crash or watchdog) before this run proved healthy (after 5 s); 0 with an older bootloader |
| 4 | 4 | uptime, seconds |
| 8 | 2 | sensor errors (failed checks and reads) |
| 10 | 2 | sensor restarts |
| 12 | 2 | LED driver errors |
| 14 | 2 | LED driver restarts |
| 16 | 2 | settings saves |
| 18 | 2 | failed saves |
| 20 | 2 | longest main-loop tick, µs (from its scheduled start) |
| 22 | 2 | ticks that took over 1 ms |
| 24 | 2 | remote wakeups signalled |

**Event** (5 bytes): why (bit 0 state changed: active profile, DPI stage,
macro or DPI shift; bit 1 a setting changed), active profile, its DPI
stage, macro state (as in `0x02`), DPI shift held (0/1). `da2ctl.py watch`
prints them.

**LEDs** (15 bytes):

| Offset | Size | Field |
|---|---|---|
| 0 | 1 | mode: 0 = firmware controls the LEDs (release), 1 = host colours |
| 1 | 1 | effect: 0 solid, 1 blink (on for the first half of each period), 2 breathe, 3 spectrum (protocol 5), 4 fade (protocol 8) |
| 2 | 2 | effect period, ms |
| 4 | 1 | timeout, s: return control to the firmware this long after the write (0 = never) |
| 5 | 1 | brightness 0–255 |
| 6 | 9 | R, G, B for bottom, logo, wheel |

**Sensor init** (36 bytes). Set: `[op, a, b, 0, data × 32]`:

| op | Meaning |
|---|---|
| 1 | upload: copy `data[..b]` (b ≤ 32) to offset `a` of a 240-byte buffer |
| 2 | commit: store the first `a` pairs (1–120) of the buffer in flash, then restart |
| 3 | erase the stored script, then restart |

The restart follows about 100 ms after the commit, so the sensor powers up
with the new script; unsaved settings are saved first. Get: stored (0/1),
pair count, u32 CRC-32 of the stored script bytes, running (1 if the sensor
powered up with it at boot), then zeros. `da2ctl.py sensor-init` uploads in
32-byte chunks, commits, waits for the mouse to come back and checks the CRC.

Host colours sit below the profile blink, DPI flash and macro indication,
so those still show while the host is in control. Send the report again to
refresh the timeout (a status daemon can use a timeout so the LEDs go back
to normal if it dies).
