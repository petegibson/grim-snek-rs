# Open questions (verify on hardware)

| # | Question | How to resolve |
|---|----------|----------------|
| 1 | ~~Which of P0_19 / P0_18 / P0_7 is DPI up, DPI down, profile?~~ | **Resolved:** P0_19 DPI up, P0_18 DPI down, P0_7 profile (`hardware.md`) |
| 2 | ~~Is P0_8 middle and which of P0_5 / P0_6 is back / forward?~~ | **Resolved:** P0_8 middle, P0_5 back, P0_6 forward |
| 3 | ~~Which IS31FL3206 outputs drive D32 red / green / blue?~~ | **Resolved:** three RGB LEDs on OUT1–9 (`leds.md` channel map) |
| 4 | Is the 2×5 header SWD (pinout, pitch)? | Meter to MCU pins 39/40/48 (LQFP48); VTref 3.3 V |
| 5 | Flash protection state (CRP word at `0x2FC`) | SWD connect / USB ISP drive label |
| 6 | Purpose of P1_5 (high), P0_0/P0_4/P0_31 (low); the circuit behind P0_1 (must be low to read left/right) | Trace on board; keep the levels in `hardware.md` meanwhile |
| 7 | Is P0_15 the sensor NRESET? | Trace to sensor |
| 8 | Regulators `1K811` / `1KP7E`: output voltages | Meter |
| 9 | ~~Sensor axis orientation and sign; wheel direction sign~~ | **Resolved:** no swap or inversion on the DeathAdder V2; orientation and wheel direction are settings (`host-protocol.md`) |
| 10 | PAW3399 resolution/lift registers match PAW3395? Separate Y resolution (0x4A/0x4B) now used for per-stage Y CPI | Partly resolved (see `sensor.md` "Register facts and sources"): two independent MIT drivers (one for PAW3399) agree on resolution 0x47–0x4B = CPI/50. Separate X/Y resolution verified on hardware (Y CPI changes vertical speed independently). Lift config (banked 0x4E) not used. Still to do: measure that the CPI matches (e.g. 100 mm reads 100 mm with `da2ctl.py motion`) |
| 11 | ISET resistor value (sets LED IMAX) | Read resistor; keep scaling conservative until known |
| 12 | ~~Exact USB-ISP `firmware.bin` write semantics on LPC51U68~~ | **Resolved:** delete `firmware.bin`, then copy the new file (`just install-bootloader`) |

## Added during the first implementation

The firmware now runs on the test mouse (USB, buttons, wheel, sensor, LEDs,
settings, DFU); the items below are kept until each is checked explicitly.

Code locations are marked `// VERIFY:` with the item number.

| # | Question | How to resolve |
|---|----------|----------------|
| 13 | 96 MHz core clock: the core-regulator levels are set through the SDK's `POWER` block at `0x4002_0000` (`VDCTRL`, from `fsl_power.c`), not documented in UM11071 rev 1.1 as available here. Does the chip run stably at 96 MHz with these settings? | First boot; if unstable, run the core at 48 MHz (fro_hf / 2 via AHBCLKDIV, VD1/VD8 = V1100, FLASHTIM = 2) |
| 14 | Flexcomm 3 is clocked from fro_hf (96 MHz) to get exactly 8 MHz SCK (12 MHz FRO cannot divide to 8 MHz, so the stock "12 MHz + 8 MHz SPI" pairing in `hardware.md` is inconsistent). Is a 96 MHz Flexcomm function clock within UM11071 limits, and does SPI master clock data with all four hardware SSELs deasserted (we use GPIO NCS)? | UM11071 ch. 25 / logic analyser on P0_11..14 |
| 15 | PAW3399 register facts without a PixArt register map. **Now cross-checked** against the PMW3360 datasheet (conventions) and two MIT drivers (PAW3399, PAW3395): 0x3A = 0x5A Power_Up_Reset, 0x6C == 0x80 ready, Motion bit 7 MOT / bit 3 Lift_Stat, 0x3B = 0xB6 shutdown, burst 0x16 without pre-write. **Corrected**: resolution encoding is CPI/50 (was CPI/50 − 1), max 20 000 CPI. **Still open**: (a) whether the stock script already contains Power_Up_Reset (the driver adds one if not); (b) the open drivers apply a 3-write banked recovery when 0x6C never reads 0x80 — not implemented, only logged; (c) does the stock script include writes the open drivers do *after* the 0x6C poll (we poll after the whole script, per `sensor.md`)? | First boot logs (`ready`, polls); DPI changes visibly change speed; `SENSOR_APPLY_CPI` disables the CPI writes |
| 16 | Is the sensor's MOTION output (PAW3395 pin 9) wired to the MCU (P0_10?) | Continuity check; would allow motion-triggered reads |
| 17 | USB0 controller DMA from SRAM0: endpoint list and buffers are in `.bss` (SRAM0, DATABUFSTART = `0x2000_0000`). Confirm USB0 can master SRAM0 on LPC51U68 (no dedicated USB RAM is used) | First enumeration |
| 18 | I2C pull-ups on SCL/SDA (P0_25/P0_26 are true open-drain I2C pads without internal pull-ups) | Meter; LED init failure is logged and non-fatal |
| 19 | P0_1: held high, driven low for 100 µs before each button sample [verified: left/right work only this way] | Trace the circuit |
| 20 | Scroll wheel: sampled every 250 µs; is that enough to avoid both missed transitions and contact bounce on the encoder? | `evtest` with fast spins; adjust `WHEEL_SAMPLE_US` |
| 21 | USB ISP on this board: P0_31 is driven **low** by our firmware as a stock-level output. The ROM samples it only at reset (where the pin is back to its pull-up), so normal boot is unaffected — confirm | First reflash cycle |
| 22 | Debounce values (left/right immediate with 1 ms lockout; others 3 ms press / 5 ms release) | Scope a mechanical switch; the values are settings now (`da2ctl.py input`), so only the defaults in `da2-logic/src/input.rs` need tuning |

Reference documents that could not be fetched automatically (NXP's site
redirects scripted downloads): **UM11071** LPC51U68 user manual rev 1.1
(`https://www.nxp.com/docs/en/user-guide/UM11071.pdf`). Register bits in the
HAL were cross-checked against the SVD and the SDK headers instead
(`PERI_USB.h`, `fsl_clock.c`, `fsl_power.c`). Also wanted: a PAW3395 datasheet
**with** the register map (item 15) and the IS31FL3206 datasheet (to confirm
the LED-control register bit layout used per `leds.md`).
