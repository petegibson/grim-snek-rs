# RGB lighting — Lumissil IS31FL3206

Board: 12-channel LED driver IC, QFN-20 3×3 mm, marking "3206" (second line;
first line "U3922" is a lot code; digits are hard to read). Three RGB LEDs
(underside D32, palm logo, scroll wheel). Everything below is from the public IS31FL3206 datasheet
except the pin hookup, which is confirmed against firmware behaviour.

On the test mouse the logo and wheel LEDs stayed dark until the firmware
enabled OUT4–OUT9 as well as the bottom LED's channels; see the channel map
below.

## Hookup

| IS31FL3206 | Net / MCU       |
|------------|-----------------|
| 1 AD       | GND → 7-bit address `0x6C` (`11011` + AD`00`) |
| 5 SDA      | P0_26 (Flexcomm 4) |
| 6 SCL      | P0_25 (Flexcomm 4) |
| 20 SDB     | P0_20 (GPIO; low = shutdown) |
| 4 ISET     | resistor → sets IMAX (value [verify]) |
| 7–12, 14–19| OUT1–OUT12; channel map below **[verified on hardware]** |

## Registers (datasheet)

| Addr      | Name            | Notes                                              |
|-----------|-----------------|----------------------------------------------------|
| `00h`     | Shutdown        | D0: 0 = software shutdown, 1 = normal             |
| `04h–0Fh` | PWM OUT1–OUT12  | 8-bit duty                                         |
| `13h`     | Update          | write `0x00` to latch PWM + LED control registers  |
| `17h–22h` | LED control 1–12| bits 5:0 SL: `0x10` IMAX, `0x11` 11/12, `0x12` 9/12, `0x13` 7/12, `0x00` off; other values not allowed (datasheet Rev. C table 5) |
| `26h`     | Global control  | G_EN: 0 = normal, 1 = all LEDs off                 |
| `27h`     | Output freq     | PWM 24 kHz (default) / 3.6 kHz                     |
| `2Fh`     | Reset           | write `0x00` → all registers to default            |

Auto-increment addressing: one I2C write can start at a register and continue.

## Bring-up sequence

1. SDB (P0_20) low ≥ 10 ms, then high, wait ≥ 10 ms.
2. Write `2Fh` = `0x00` (reset).
3. Write `00h` = `0x01` (normal operation).
4. Write LED control `17h–22h` (e.g. `0x10` for full IMAX scaling) for used channels.
5. Write PWM `04h–0Fh`, then `13h` = `0x00` to latch.
6. To turn off: `00h` = `0x00` and/or SDB low.

## Channel map [verified on hardware]

Found by lighting one output at a time on the test mouse:

| LED                        | Red  | Green | Blue |
|----------------------------|------|-------|------|
| Underside D32 (profile)    | OUT1 | OUT2  | OUT3 |
| Logo (palm)                | OUT4 | OUT5  | OUT6 |
| Scroll wheel               | OUT7 | OUT8  | OUT9 |

OUT10–OUT12 light nothing and are treated as unconnected (leave their LED
control registers at 0). Enable only OUT1–OUT9 in step 4.

## Smooth low brightness

The 8-bit PWM makes big steps at the low end (1 → 2 doubles the light).
The firmware keeps every LED at 16 bits and recomputes the lighting every
2 ms (`da2-logic/src/lighting.rs`, `led_levels.rs`):

1. **Current from the peak.** Each LED's current (the LED control register:
   12, 11, 9 or 7 twelfths of IMAX) is the lowest that still fits its
   animation's peak in the PWM, so a dim colour gets more PWM steps (up to
   12/7 ≈ 1.7× as many). It stays put while the animation runs, and is
   the same for an LED's red, green and blue, so the PWM does all the
   fading and colours keep their mix. PWM and current are never combined
   into in-between levels: real LEDs do not follow the nominal current
   ratios exactly, so those levels would not be evenly spaced.
2. **At least 32 PWM steps** (`MIN_STEPS`) at the peak of an animation
   (breathe, the macro pulses): a dimmer one is raised to 32 × 7/12 = 18.7
   of 255, the whole colour together.
3. **A floor of 4 PWM steps** (`FLOOR_STEPS`) at the LED's current for
   animations and the idle fade while it runs: below it every step is 25%
   or more. Breathe dips to that glow; the idle fade then steps once to
   its set level, or off. Steady colours have no minimum.

Breathe and the idle fade follow a square law (gamma 2), so they do not rush
through the dim end.

Tried and dropped: temporal dithering between levels (visible artifacts)
and in-between levels from PWM × current (uneven in practice).

A frame (PWM, LED control when it changed, update) is up to 31 bytes, about
0.7 ms at 400 kHz, the driver's limit. It goes out without blocking
(`I2cMaster::start_write` / `poll`, a byte per main-loop pass), so the 1 ms
tick is not delayed.
