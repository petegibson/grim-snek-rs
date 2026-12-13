# Boot, backup, flashing and recovery

## Flash layout

| Range | Contents | Written by |
|---|---|---|
| `0x00000–0x07FFF` | Grim Snek bootloader (sector 0) | ROM USB ISP (`just install-bootloader`) |
| `0x08000–0x080FF` | app header: `GRIMAPP1`, length, CRC-32 | DFU |
| `0x08100–0x3DEFF` | application (vector table first) | DFU |
| `0x3DF00–0x3DFFF` | sensor power-up script (`sensor.md`) | the app, on request (`just sensor-init`) |
| `0x3E000–0x3FFFF` | settings ring, 32 × 256 B (`host-protocol.md`) | the app |

The constants live in `grim-boot/src/lib.rs`, shared by the bootloader, the
firmware and `xtask`.

`0x3DF00–0x3FFFF` is the bootloader's **persistent area**: data the app
keeps across updates. The bootloader's DFU memory map lists sectors 1–6 as
32 KiB blocks and the last sector as 256-byte pages
(`@Application Flash/0x00008000/06*032Kg,95*256Bg,33*256Bg`), so `dfu-util`
erases only what a download covers, and a mass erase stops before the
persistent area. A download addressed to it replaces it: that is how
`just backup-persistent` / `just restore-persistent` save and restore the
sensor script and settings. Another app for this bootloader can use the
area for its own data or ignore it.

Every erase takes about 100 ms, a 32 KiB sector or a 256-byte page alike,
so a mass erase skips blocks that are already blank (normally the whole
paged last sector) and asks the host to wait for the worst case (about
6 s, then dfu-util's 5 s transfer timeout). Verified on the mouse: `dfu-util -s
0x8000:mass-erase:force:leave -D …` reinstalls the app and leaves the
sensor script and settings in place.

## Boot sequence

The LPC51U68 ROM checks two straps at reset (UM11071 §3, Table 2):

| ISP0 (P0_31, pin 9) | ISP1 (P0_4, pin 27) | VBUS (P1_6) | Mode |
|---|---|---|---|
| 1 | x | x | boot flash (normal) |
| 0 | 0 | x | I2C/SPI ISP |
| 0 | 1 | 0 | USART ISP |
| 0 | 1 | 1 | **USB mass storage** |

ISP0/ISP1 have internal pull-ups, so normally the ROM boots the bootloader,
which checks the buttons held at plug-in:

| Held at plug-in | Result |
|---|---|
| nothing | start the app if its header and CRC are valid, else Grim Snek DFU; also DFU after the app failed to start 3 times in a row (below) |
| wheel click | **Grim Snek DFU** (`1209:0001`, "Grim Snek DFU") |
| wheel click + one of profile / DPI up / DPI down | **ROM USB mass storage** (drive "CRP DISABLD") |

The running firmware also offers a DFU runtime interface, so `dfu-util`
switches it into the bootloader without any buttons (`just flash-app`).

In Grim Snek DFU all LEDs breathe **blue**, or **red** when it is there
because the app kept failing to start (crash-loop fallback, below). The
ROM's USB mass storage mode leaves them off.

## Before installing: back up the stock firmware

> `just install-bootloader` (with its `just backup`) and
> `just backup-persistent` / `restore-persistent` have been run end to end
> reinstalling the bootloader over Grim Snek [verified]. A backup of the
> *stock* firmware through these recipes has not; check each step's output.

The stock firmware is the only way back, and your own sensor power-up script
comes out of it. Get the mouse into ROM USB mass storage: unplug it, hold
**P0_31 (LQFP48 pin 9) to GND** (case open, fine wire to a GND pad), plug in
USB, release once the drive appears. Then:

```sh
lsblk -o NAME,TRAN,FSTYPE,LABEL     # find the "CRP DISABLD" drive, e.g. /dev/sdX
just backup /dev/sdX
```

This mounts the drive read-only and copies `firmware.bin` (the whole flash)
twice, comparing the two reads, to `~/.local/share/grim-snek/backups/<time>/`
(set `GRIM_SNEK_BACKUPS` to change it) with its sha256. Then
`tools/extract/check_backup.py` checks it and writes the result to
`check.txt`:

- the file holds all 256 KiB of flash and is not blank;
- the vector table is sane (stack pointer in RAM, reset vector Thumb code in
  flash) and its checksum holds, so the ROM would boot it if restored;
- no code read protection value is set (restoring CRP3 or NO_ISP would lock
  the ROM drive for good);
- the sensor power-up script is found and looks like register writes; it
  is saved as `sensor_init.bin`.

The checks are about the image, not one firmware version, so other stock
versions should pass; the script is not compared with a known copy. A
backup of Grim Snek itself is recognised and reported as such.

Take the backup as its own step first, check its output and keep a copy of
the folder somewhere else too: **never commit or share it**. `just
install-bootloader` takes another backup anyway; it refuses to install if
that backup fails the checks, and asks before replacing stock firmware.
`just force=1 install-bootloader /dev/sdX` skips both.

## Installing

Installing (or reinstalling) the bootloader through the ROM drive erases
the **whole** flash, including the sensor script and settings. If Grim Snek
is already installed, save them first and restore them afterwards:

```sh
just backup-persistent              # -> <backups>/<time>/persistent.bin
# ... install the bootloader and flash the app as below, then:
just restore-persistent             # instead of just sensor-init
```

```sh
just install-bootloader /dev/sdX    # mouse in ROM USB mass storage, as above
# unplug, plug in holding the wheel click -> Grim Snek DFU
just flash-app                      # builds and downloads the firmware
just sensor-init                    # stores the newest backup's sensor_init.bin
just ctl info
```

The ROM drive accepts a new image as "delete `firmware.bin`, then copy the new
file"; the recipe checks the drive label first and refuses anything else.

From then on `just flash-app` updates the firmware over USB; the sensor script
and settings stay in place.

## Image checks

- Bootloader image: the ROM requires vector words 0–7 to sum to 0; `xtask`
  patches word 7. The word at `0x2FC` is the CRP word: the bootloader's
  `memory.x` reserves it as `0xFFFFFFFF` and `xtask` refuses to write an image
  where it holds anything else (CRP1–3 or NO_ISP would lock out SWD and/or ISP).
- App package (`xtask pack`): a 256-byte header page (`GRIMAPP1`, length,
  CRC-32 of the app) followed by the app linked at `0x8100`. The bootloader
  starts the app only if the header, CRC and initial vectors check out.

## Crash-loop fallback

An update can pass the CRC and still crash or hang at start-up, which
resets the mouse over and over (the watchdog catches a hang in about 1 s).
The bootloader counts app starts in reserved RAM, which survives every
reset but power-on; the app reports itself healthy after running 5 s. If
the app is about to start a 4th time without that, the bootloader stays in
Grim Snek DFU instead, ready for `just flash-app` (it forgets the count, so
unplugging tries the app again). `da2ctl.py diag` shows how many starts
failed before the current run.

## Brown-out

The bootloader (in DFU) and the app enable the chip's brown-out reset at
2.3 V, so a flash erase or write never continues on a collapsing supply,
e.g. when the cable is pulled mid-update. USB needs at least 3.0 V, so a
working mouse never trips it. It is enabled after the bootloader's button
check, so the ROM USB chord works regardless. An interrupted app update is
still caught by the app CRC, and the settings ring by its page CRCs.

## Recovery

- Bad firmware: plug in holding the wheel click and `just flash-app` a good one.
  The bootloader checks the buttons before anything that can fail, and resets
  instead of hanging on a fault.
- Bad bootloader: hold P0_31 to GND at plug-in for the ROM drive (the ROM checks
  it on every reset, and Grim Snek never sets CRP), then install again. A blank
  or invalid image also falls into the ROM's USB ISP.
- Back to stock: in ROM USB mass storage, delete `firmware.bin` and copy your
  backup's `firmware.bin` onto the drive. [untested: the drive's file is
  260 KiB, more than the 256 KiB of flash; check how the ROM handles writing
  it back before relying on this.]
- SWD (P0_16 SWCLK / P0_17 SWDIO, left as SWD by the firmware) is an
  alternative for all of these if the 2×5 header is wired for it
  (`open-questions.md` #4).
