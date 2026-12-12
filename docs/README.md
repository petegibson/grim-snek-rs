# Documentation

1. [`hardware.md`](hardware.md): MCU, every pin, peripherals, power.
2. [`sensor.md`](sensor.md): PixArt PAW3399 interface, bring-up and the power-up script.
3. [`leds.md`](leds.md): IS31FL3206 RGB LED driver.
4. [`boot-and-flash.md`](boot-and-flash.md): flash layout, backup, installing, recovery.
5. [`BUILD.md`](BUILD.md): workspace, building, testing.
6. [`host-protocol.md`](host-protocol.md): profiles, LEDs (including the idle
   timeout), macros, the wheel, settings storage and the control protocol
   (`tools/da2ctl.py`).
7. [`open-questions.md`](open-questions.md): things still to verify on hardware.

## Sources and contribution rules

The hardware descriptions come from public datasheets and manuals, the board
itself, and observing the stock firmware's behaviour. The code is written from
these docs and public references only.

- Do not copy code, tables, constants, USB descriptors or byte sequences from
  the stock firmware, and do not add any Razer data to the repo (`vendor/` and
  `backup/` are gitignored for local copies).
- **The one exception is the sensor power-up script.** PixArt does not publish
  it. It is neither in the repo nor in the firmware image: each user extracts
  it from a backup of their own mouse (`just backup`) and stores it on the
  mouse (`just sensor-init`); see `sensor.md`.
- Use the project's own USB IDs, never Razer's.

## Public references

- NXP **UM11071** LPC51U68 User Manual rev 1.1 (memory map, IOCON, Flexcomm,
  USB, ROM ISP/IAP, CRP).
- NXP **LPC51U68** datasheet (pinout).
- NXP MCUXpresso SDK for LPC51U68 (clock setup, USB device driver reference).
- Lumissil/ISSI **IS31FL3206** datasheet (LED driver).
- PixArt **PAW3395** datasheet (closest publicly circulated relative of the
  PAW3399) and the open drivers listed in `sensor.md`.
- epicpc.com.au DeathAdder V2 teardown (2020-03-20): confirms LPC51U68 and PAW3399.
