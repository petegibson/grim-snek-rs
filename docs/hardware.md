# Hardware

Razer DeathAdder V2, wired, RZ01-03210. Stock USB ID 1532:0084 (do not reuse).

Confidence tags: **[confirmed]** = datasheet + firmware behaviour + teardown agree;
**[firmware]** = derived from stock firmware behaviour only; **[verify]** = needs
a meter / logic analyser on real hardware.

## MCU — NXP LPC51U68, LQFP48 [confirmed]

- Cortex-M0+ (`thumbv6m-none-eabi`): no hardware divide, no atomic RMW
  (use `critical-section` / `portable-atomic`).
- Memory (UM11071 ch. 2):
  - Flash 256 KB at `0x0000_0000` (sector/page layout in UM11071 §4).
  - SRAMX 32 KB at `0x0400_0000`; SRAM0 64 KB at `0x2000_0000` (96 KB total).
  - ROM IAP flash commands use the **top 32 bytes of SRAM0** — keep them free if
    you ever call IAP.
- Package is LQFP48: the MCU is marked LPC51U68 JBD48 [confirmed: board photo].
- Peripheral bases (UM11071): SYSCON `0x4000_0000`, IOCON `0x4000_1000`,
  PINT `0x4000_4000`, INPUTMUX `0x4000_5000`, DMA `0x4008_2000`,
  USB0 FS device `0x4008_4000`, Flexcomm0..4 `0x4008_6000..0x4008_A000`,
  GPIO `0x4008_C000`, Flexcomm5..7 `0x4009_6000..0x4009_8000`.

## Clocks [firmware + UM11071]

- USB is **crystal-less**: run USB from the FRO high-frequency output (96 MHz FRO
  as main/USB source per SDK) and set **FROCTRL.USBCLKADJ (bit 24)** so the FRO
  trims itself from USB SOF packets (UM11071 Table 142). Wait on USBMODCHG before
  reading FREQTRIM. Follow the SDK clock-init sequence for the exact steps.
- Flexcomm 3 (sensor SPI) and Flexcomm 4 (LED I2C) are clocked from the 12 MHz FRO
  in stock firmware [firmware]; any source giving 8 MHz SPI / 400 kHz I2C is fine.

## Pin map

IOCON value notation: FUNC in bits 2:0, MODE bits 4:3 (`0x10` = pull-up),
DIGIMODE bit 7, I2C/filter bits as UM11071 ch. 9. Reset value of all pins below
is `0x0190`-ish (pull-up, digital) per UM11071.

### Buttons — GPIO input, pull-up, digital, **active low** [firmware]

| Pin   | Button                                   | Notes                         |
|-------|------------------------------------------|-------------------------------|
| P0_29 | Left (Razer optical switch)              | also routed to PINT2          |
| P0_30 | Right (Razer optical switch)             |                               |
| P0_8  | Middle (wheel click) [verified]          |                               |
| P0_5  | Side back (rear, nearest user) [verified]|                               |
| P0_6  | Side forward [verified]                  |                               |
| P0_19 | DPI up [verified]                        |                               |
| P0_18 | DPI down [verified]                      |                               |
| P0_7  | Profile (underside) [verified]           |                               |

Physical buttons: left, right, middle (wheel click), two side buttons, DPI up and
DPI down (top, behind wheel), profile (underside) = 8, one per pin above.

The two side buttons and both DPI buttons share the top-cover daughterboard
cable. With that cable unplugged, the wheel click and the underside profile
button are still available for a boot chord while the case is open.

Left and right click (optical) read correctly only while **P0_1 is low**
[verified: with P0_1 held high they never changed; with P0_1 driven low for
100 µs before each sample, then restored high, both work]. The firmware
lowers it 100 µs before each 1 ms tick, while the loop is otherwise idle,
so sampling never waits. The circuit behind P0_1 is not traced.

Debounce: stock firmware debounces press and release separately with
configurable times and has a faster path for left/right. Left/right are **optical**
switches (no mechanical bounce); the rest are mechanical (Changfeng MS11 side
switches per teardown). A ~2–5 ms debounce on mechanical inputs and immediate
reporting on left/right is a reasonable starting point; the firmware uses
1 ms lockout (left/right) and 3 ms press / 5 ms release (others) by
default, adjustable with `da2ctl.py input` (`host-protocol.md`), which can
also make the mechanical buttons eager (report at once, then lock out).

P0_10: configured as input + pull-up, never read [firmware]. Treat as spare.

### Scroll wheel — mechanical quadrature encoder [confirmed]

The test mouse's encoder is marked "TTC" / "14". A published teardown
reported a Kailh EN97, so the part probably varies between production runs.

| Pin  | Signal | Notes                               |
|------|--------|-------------------------------------|
| P1_7 | A      | GPIO in, pull-up; stock uses PINT0  |
| P1_8 | B      | GPIO in, pull-up; stock uses PINT1  |

Standard quadrature: state = (A << 1) | B; decode on gray-code transitions.
2 quadrature transitions per detent [verified: with 4, evtest showed one
event per two bumps]. Direction: inverted relative to the decoder's "+"
sequence [verified]. Transitions per detent, detents per turn, rest state
and direction are settings (`docs/host-protocol.md`, scroll wheel), with
this wheel's values as defaults.

24 detents and 48 transitions per revolution [verified: wheel-log captures].
Most detents rest in 00/11. On the test mouse 3 detents per revolution sit
half a transition early, on the switch point between an odd and an even
state [verified: captures in `da2-logic/tests/data/`]:

* scrolling down, the wheel stops in the odd state, one transition short, so
  a decoder that steps on arriving at 00/11 misses the step;
* scrolling up, contact A chatters between the two states for up to ~90 ms;
* elsewhere the contacts bounce for 0.25–2 ms when the wheel snaps into a
  detent. Genuine states last ≥ 1.08 ms even in fast flicks.

The decoder (`da2-logic/src/detent.rs`) debounces for 0.75 ms, tracks the
position around the turn, steps on arriving at a detent, and learns the
shifted detents from where the wheel comes to rest. After power-up the first
pass over each shifted detent still behaves like a plain arrival decoder.

### Sensor SPI — PixArt PAW3399 [confirmed]

| Pin   | Signal  | Config                                                     |
|-------|---------|------------------------------------------------------------|
| P0_11 | SCK     | IOCON FUNC1 (Flexcomm 3), digital, filter off              |
| P0_12 | MOSI    | IOCON FUNC1                                                |
| P0_13 | MISO    | IOCON FUNC1                                                |
| P0_14 | NCS     | **GPIO** output, idle high (driven manually, not FC3 SSEL) |
| P0_15 | NRESET? | GPIO output, idle high; pulsed low at sensor power-up [verify] |

Flexcomm 3 as SPI master, **mode 3** (CPOL=1, CPHA=1), 8 MHz, 8-bit, MSB first.
Protocol in `sensor.md`.

### LED driver I2C — Lumissil IS31FL3206 [confirmed]

| Pin   | Signal | IS31FL3206 pin | Config                                      |
|-------|--------|----------------|---------------------------------------------|
| P0_25 | SCL    | 6              | IOCON FUNC1 (Flexcomm 4), I2C pad mode      |
| P0_26 | SDA    | 5              | IOCON FUNC1                                 |
| P0_20 | SDB    | 20             | GPIO output; low = driver hardware shutdown |

Flexcomm 4 as I2C master, 400 kHz. Driver address 7-bit `0x6C` (AD tied to GND).
Details in `leds.md`.

### USB [confirmed]

- USB0_DP / USB0_DM: dedicated pins (no IOCON).
- P1_6: IOCON FUNC7 = **USB0_VBUS** (also the ROM ISP VBUS sense pin).

### Boot / debug pins [confirmed, UM11071 Table 2 + datasheet]

| Pin   | LQFP48 pin | Role                                       |
|-------|------------|--------------------------------------------|
| P0_31 | 9          | **ISP0** boot strap (low at reset → ISP)   |
| P0_4  | 27         | **ISP1** boot strap                        |
| P1_6  | 20         | VBUS (ISP mode select)                     |
| P0_16 | 39         | SWCLK (default function)                   |
| P0_17 | 40         | SWDIO (default function)                   |
| RESETN| 48         | reset                                      |
| P0_0 / P0_1 | — / — | ROM USART ISP RXD / TXD                  |

Leave P0_16/P0_17 as SWD in the firmware so the debugger keeps working.

The board has an unpopulated **2×5 header**, probably the ARM 10-pin Cortex Debug
connector (1: VTref, 2: SWDIO, 4: SWCLK, 10: nRESET, 3/5/9: GND) [verify].

### Other outputs — purpose unknown, **replicate stock levels at boot** [firmware]

| Pin   | Stock level after init | Notes                                         |
|-------|------------------------|-----------------------------------------------|
| P1_5  | **high**               | possibly a power/regulator enable [verify]    |
| P0_0  | low                    | also ROM USART RXD                            |
| P0_1  | high; pulsed low while sampling left/right (see Buttons) | also ROM USART TXD |
| P0_4  | low                    | ISP1 strap (only sampled at reset)            |
| P0_31 | low                    | ISP0 strap (only sampled at reset)            |
| P1_17 | low                    | no package lead on LQFP48; harmless           |

Until their purpose is known, drive these exactly as listed, as early as possible
after reset.

## Power [verify]

Two 5-pin (SOT-23-5) parts near the MCU, markings `1K811` and `1KP7E`, probably
LDOs (expected: 3.3 V for MCU/LED driver/sensor IO, and a lower rail, e.g. 1.8 V,
for the sensor core). Measure.

## Peripheral summary

| Function        | Block             | Settings                        |
|-----------------|-------------------|---------------------------------|
| Sensor          | Flexcomm 3 SPI    | master, mode 3, 8 MHz           |
| LED driver      | Flexcomm 4 I2C    | master, 400 kHz (stock uses DMA; polling is fine) |
| Scroll / buttons| GPIO + PINT/INPUTMUX | edge interrupts or polling   |
| USB             | USB0 FS device    | crystal-less, FRO + USBCLKADJ   |
| Timing          | any CTIMER/SysTick| 1 kHz report loop               |
