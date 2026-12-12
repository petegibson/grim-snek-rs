# Profiles, LEDs, macros and the host control protocol

## Behaviour on the mouse

**Profiles.** Three profiles, each with its own LED colour and brightness,
DPI stages (1–5) and button map. The underside profile button cycles
1 → 2 → 3 and all LEDs blink the new profile's colour three times. The
profile button always cycles profiles (it cannot be remapped), so a
profile can never lock you in.

| Default | Colour | DPI stages | Buttons |
|---|---|---|---|
| 1 desktop | green | 800 / **1600** / 3200 / 6400 | standard |
| 2 gaming | red | 400 / **800** / 1600 / 3200 | standard |
| 3 macro | orange | 800 / **1600** / 3200 / 6400 | rear side = record macro, front side = pause/resume |

**DPI.** DPI up/down step through the profile's stages (no wrap). The
wheel LED shows the new stage for 1.5 s: blue for the lowest stage, fading
to white for the highest.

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
DPI flash (wheel only) → macro pulse → host colours → profile colour.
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
* the host writing LED colours, a profile, the active profile/stage or the
  idle setting (`0x20`, `0x10`–`0x12`, `0x02`, `0x21`), reload or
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

**Saving.** Settings (all profiles, the active profile, each profile's
current DPI stage, the wheel settings, the LED idle setting) are written to flash 2 s after the last change, only if
they differ from what is saved. Storage is a ring of 32 × 256-byte pages
at `0x3E000–0x3FFFF` (last 8 KiB); each save writes the next page with a
CRC and sequence number, so a power cut mid-write falls back to the
previous save. Saves from before the wheel settings existed (page format
1) or the LED idle setting (format 2) still load, with the defaults for
the missing settings. App updates over DFU only erase the sectors the image
covers and leave settings alone; a DFU mass erase resets them to defaults.

## USB

The device is composite: interface 0 mouse (report protocol), interface 1
DFU runtime, interface 2 **control**: HID, vendor usage page `0xFF00`,
feature reports only (the interrupt IN endpoint the HID spec requires is
never used). On Linux it appears as `/dev/hidrawN`; `tools/da2ctl.py`
finds it by VID/PID and the vendor usage page.

Access without root needs a udev rule: `udev/70-grim-snek.rules`.

## Feature reports

Every report starts with its report ID. Read with GET_REPORT
(`HIDIOCGFEATURE`), write with SET_REPORT (`HIDIOCSFEATURE`). An invalid
write is stalled and changes nothing. Multi-byte values are little-endian.
Indices are 0-based on the wire (`da2ctl.py` shows them 1-based).

| ID | Bytes after ID | Access | Contents |
|---|---|---|---|
| `0x01` info | 7 | get | protocol version (4), profiles (3), max DPI stages (5), LEDs (3), firmware major, minor, patch |
| `0x02` state | 3 | get/set | active profile, its DPI stage (set: `0xFF` = keep), macro state (get only: 0 empty, 1 recording, 2 playing, 3 paused) |
| `0x03` command | 1 | set | 1 save now, 2 reload saved settings, 3 restore defaults |
| `0x10`–`0x12` profile 0–2 | 24 | get/set | see below |
| `0x20` LEDs | 15 | get/set | see below |
| `0x21` LED idle | 4 | get/set | u16 idle timeout in s (0 = never, the default), wake distance in mm (0 = any motion; default 5), idle brightness 0–255 scaling the LED output (0 = off; default 10). Saved like the profiles. Added in protocol version 4. |
| `0x30` wheel log | 50 | get | diagnostics: event count (0–8), events dropped since last read, then 8 × 6-byte events: u32 timestamp µs, flags (bits 0–1 raw encoder state A<<1\|B, bit 7 position is a learnt shifted detent), i8 wheel step sent. An event is logged for every pin change and every sample that sent a step. Reading removes the events. `da2ctl.py wheel-log` uses it. |
| `0x31` wheel config | 4 | get/set | transitions per detent (2 or 4), detents per turn (0 = no learning), rest state (A<<1\|B, 0–3), invert (0/1). Saved like the profiles. Added in protocol version 2. |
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
next profile, `0x20` macro record (hold), `0x21` macro pause/resume. The
profile input (offset 23) must be `0x12`.

**LEDs** (15 bytes):

| Offset | Size | Field |
|---|---|---|
| 0 | 1 | mode: 0 = firmware controls the LEDs (release), 1 = host colours |
| 1 | 1 | effect: 0 solid, 1 blink (on for the first half of each period), 2 breathe |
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
