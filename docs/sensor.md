# Sensor — PixArt PAW3399

Confirmed PAW3399 by teardown and by its register-script behaviour. No public
datasheet; the **PAW3395** datasheet is the closest public reference (same
register-script style of initialisation, same Motion_Burst layout). Treat PAW3395
register descriptions as a guide and verify on hardware.

## Electrical / bus

See `hardware.md`: Flexcomm 3 SPI master, mode 3, 8 MHz, MSB first; NCS on P0_14
(GPIO, active low); probable NRESET on P0_15 (GPIO, active low).

## Transactions

- **Write**: NCS low → send `reg | 0x80` → short delay (tSWW-ish, few µs) → send
  `value` → short delay → NCS high.
- **Read**: NCS low → send `reg & 0x7F` → delay (tSRAD per datasheet, few µs) →
  clock in 1 byte → NCS high.
- **Motion burst**: NCS low → send `0x16` (Motion_Burst) → delay → clock in 6 bytes
  → NCS high. Layout (PAW3395 family):
  `[0] Motion, [1] Observation, [2] Delta_X_L, [3] Delta_X_H, [4] Delta_Y_L, [5] Delta_Y_H`.
  Deltas are signed 16-bit little-endian. Stock firmware also reads a longer
  (15-byte) burst in one path (likely SQUAL / shutter / pixel stats) — optional.
- Register `0x7F` selects the register **bank**; restore bank 0 after banked writes.

Use the PAW3395 datasheet minimum timings (tSRAD, tSWW, tSRW, tBEXIT). Start
generous (e.g. 20 µs) and tighten later.

## Power-up sequence (stock behaviour)

Followed from the stock firmware's own power-up function (disassembly of the
user's backup), which the driver (`paw3399::Paw3399::power_up`) mirrors:

1. Drive NCS high; pulse P0_15 low then high (probable sensor reset) and wait
   50 ms; Power_Up_Reset `0x3A = 0x5A`, wait 5 ms.
2. Apply the **power-up register script** (below) as a sequence of writes.
3. Poll the init-status register `0x6C` for `0x80`: 1 ms after the script,
   then every 1 ms (on absolute deadlines: the sensor wants 1 ms ± 1%), up
   to 60 times.
4. If it never became ready, the script's *recovery* writes; then, always,
   its *tail* writes (both after the script's marker, below).
5. Set bit 7 (AWAKE: no rest modes) of Performance `0x40`, as the stock
   firmware does (the tail clears the register).
6. Read registers `0x02`, `0x03`, `0x04`, `0x05`, `0x06` once to clear motion.
7. Apply run-time settings (resolution/DPI).

## Power-up register script (not in repo)

PixArt does not publish it; it is Razer/PixArt data, so it is neither in the
repo nor in the firmware image. Each user extracts it from their own mouse and
stores it on the mouse:

```sh
just backup /dev/sdX          # stock firmware still installed: backup + extraction
just sensor-init              # after installing Grim Snek: store the newest one
```

`tools/extract/extract_sensor_init.py` reads a flash backup (`firmware.bin`
from the ROM USB drive) taken while the stock firmware is installed. It finds
the script as the longest run of back-to-back register-write calls in the
firmware code. Stock firmware v1.04.01
gives 94 pairs (188 bytes), sha256
`74bba7638171c468b8f69fee478686bc0c87d5942a114b394a481c624b0983ce`.

Format: pairs of bytes `(register, value)`; apply in order as SPI writes.
It contains its own bank switches (`0x7F`). The extractor also finds the
writes the stock firmware makes after its init-status poll and appends them
after a marker pair `[0xFF, n]` (registers are 7-bit, so `0xFF` is never
one): the `n` pairs after the marker are the recovery, written only if the
sensor never reported ready, the rest the tail, always written after the
poll. A script without the marker (from an older extractor) is written
entirely before the poll, as before; re-extract and `just sensor-init` to
get the tail. v1.04.01 gives 94 pairs before the poll and 3 + 4 after
(204 bytes with the marker). Firmware older than this format would write the
marker as a register: do not store a marked script on it.

Storage: the 256-byte flash page at `0x3DF00`, just below the settings ring
(`grim_boot` has the flash layout; format in `da2_logic::sensor_page`): magic
`GSSI`, version 1, pair count, two reserved bytes, the pairs, CRC-32. The host
uploads it with feature report `0x40` (`host-protocol.md`); the firmware writes
the page with the ROM IAP page commands and restarts. DFU updates of the
application never touch the page; a mass erase (ROM ISP) does.

Without a valid page the firmware skips sensor bring-up and logs it; buttons,
wheel, LEDs and USB work, there is no pointer motion, and the logo LED blinks
red once a second.

## Run-time settings

Stock firmware writes a handful of registers at run time with computed values
(resolution, lift-off distance, power modes). Implement these from the **PAW3395
datasheet**: resolution X/Y registers, `SET_RESOLUTION` latch, lift config, and
rest-mode / run-mode registers. Do not guess from stock behaviour.

Target defaults: 800 / 1600 / 3200 / 6400 CPI DPI stages, 1000 Hz report rate.

## Motion reporting

- Poll Motion_Burst every 1 ms (or on the sensor's motion interrupt if one is
  found — no MOTION pin was identified; P0_10 is a spare input [verify]).
- Accumulate ΔX/ΔY between USB reports; clamp to the HID report range.
- Axis orientation / sign: none needed on the DeathAdder V2; settable
  (swap, invert, rotation) for other boards (`host-protocol.md`).

## Register facts and sources (cross-check, implementation phase)

No PixArt register map for the PAW3395/PAW3399 is available (NDA). The driver
(`da2-logic/src/paw3399.rs`) uses the facts below. Only individual register
addresses, values and bit meanings were taken from these sources; no
power-up/init tables were copied (ours come from the user's own data).

Sources:

- **[DS3395]** PixArt PAW3395DM-T6QU General Product Datasheet v1.2 (2022),
  public: SPI timings, fSCLK, tMOT-RST. No register map.
- **[DS3360]** PixArt PMW3360DM-T2QU Product Datasheet R1.50 (2016),
  `docs/ref/PMW3360-datasheet-R1.50.pdf`: older family member, used for
  conventions only (it has different addresses for burst/resolution/lift and
  uses an SROM upload, which ours does not).
- **[AIALRA]** github.com/AIALRA-0/NRF52_Tri_Mode_Wireless_Mouse @
  `ad2afe4f88aeb004fca357934b4eb9f5e7225191`, MIT — a **PAW3399** driver
  (`examples/peripheral/gm_mouse/pca10056/blank/arm5_no_packs/Drives/paw3399.c`).
- **[KIRL]** github.com/kirltrz/PAW3395_Arduino_ESP32 @
  `5bbdf16b27f7b327d7dbc5d1a06d70d99485b8e5`, MIT — a PAW3395 driver.
- Not usable: github.com/badjeff/zmk-paw3395-driver @ `bffa6176` (MIT glue, but
  the register logic is in a prebuilt `libpaw3395.a`).

| Parameter | Value used | Source / confidence |
|-----------|-----------|---------------------|
| SPI mode, bit order | mode 3, MSB first | DS3395 + KIRL/ZMK (CPOL=CPHA=1) — confirmed |
| fSCLK | 8 MHz (max 10) | DS3395 — confirmed |
| Read/write framing | addr\|0x80 + data / addr&0x7F, tSRAD, data | DS3395, AIALRA, KIRL — confirmed |
| tSWW / tSWR | 20 µs used (DS 5 µs) | DS3395 (PMW3360: 180 µs, older part) — confirmed, generous |
| tSRW / tSRR, tSRAD | 20 µs used (DS 2 µs) | DS3395 — confirmed, generous |
| tNCS-SCLK | 200 ns used (DS 120 ns) | DS3395, DS3360 — confirmed |
| tSCLK-NCS | 1 µs used: 1 µs after a write's last clock, 120 ns after a read's | PAW3399 timing (was 200 ns, which the 1 µs-granular delay rounded up to ≥ 1 µs anyway) |
| tBEXIT | 1 µs used (DS 500 ns) | DS3395, DS3360 — confirmed |
| Reset | NRESET low 1 ms, then 50 ms | AIALRA (1 ms / 50 ms); DS3360 ≥100 ns; tMOT-RST 50 ms — confirmed (pin assignment P0_15 still open-questions #7) |
| Power_Up_Reset | 0x3A = 0x5A, then 5 ms; driver issues it unless the script already contains a 0x3A write | DS3360 §7 (0x3A/0x5A or NRESET), AIALRA + KIRL (5 ms) — confirmed |
| Init status | reg 0x6C, ready = 0x80, ≤ 60 polls on 1 ms deadlines, the first 1 ms after the script | stock firmware, AIALRA, KIRL — confirmed |
| Not-ready recovery and tail | from the user's script, after its marker (above) | stock firmware's power-up function (3 + 4 writes) |
| Performance | 0x40 bit 7 AWAKE (rest modes off), set after the tail | stock firmware (read-modify-write after power-up) |
| Clear motion after init | read 0x02..0x06 once | DS3360 §7, AIALRA, KIRL — confirmed |
| Motion_Burst | reg 0x16, no pre-write; tSRAD then read; 6 of 12 bytes read | AIALRA, KIRL (DS3360's "write Motion_Burst first" step is PMW336x-only) — confirmed |
| Burst layout | Motion, Observation, ΔX_L, ΔX_H, ΔY_L, ΔY_H, SQUAL, RawSum, RawMax, RawMin, Shutter_U, Shutter_L | DS3360, AIALRA — confirmed |
| Motion bits | bit 7 MOT, bit 3 Lift_Stat, bits 1:0 OP_Mode | DS3360, AIALRA — confirmed for PAW3399 |
| Resolution | 0x48/0x49 X lo/hi, 0x4A/0x4B Y lo/hi, value = CPI/50 − 1 (0 = 50 CPI), latch 0x47 = 0x01 | Register addresses: AIALRA + KIRL agree. The −1 is what the stock firmware writes (disassembly of the user's own backup); the MIT drivers' CPI/50 runs 50 CPI fast. **Verified on hardware:** the Y registers set Y on their own (Y 400 vs X 1600 visibly slows vertical motion); exact CPI accuracy not yet measured (`da2ctl.py motion`) |
| RES_Mod | MOTION_CTRL 0x5C bit 1: 0 = X value used for both axes; the power-up script does not write 0x5C, and separate X/Y works on hardware | AIALRA, KIRL — likely; we write X and Y either way |
| CPI range | 50..20 000 (PAW3399) | AIALRA range check — likely |
| Ripple control | 0x5A bit 7, enabled ≥ 9000 CPI by AIALRA | not implemented (stages ≤ 6400) |
| Lift cut-off | bank 0x0C reg 0x4E bits (1/2/3 mm) per AIALRA | not implemented; script default kept |
| Shutdown | 0x3B = 0xB6; wake needs reset + full init | DS3360, AIALRA, DS3395 note — confirmed; driver method only, unused |
| Product ID | reg 0x00: 0x4F on the test mouse [verified, diagnostics report]; checked twice a second to detect a sensor that reset | DS3360, AIALRA — confirmed address |

The stock power-up writes are PixArt/Razer data and stay out of the repo;
the user's own backup supplies them (`just backup`, `just sensor-init`).
