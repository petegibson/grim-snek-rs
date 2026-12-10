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
| `17h–22h` | LED control 1–12| bits 5:0 SL current scaling; `0x10` = IMAX; other bits per datasheet (channel enable) |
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
