# Grim Snek

Open-source Rust firmware for the **Razer DeathAdder V2** (wired, RZ01-03210):
NXP LPC51U68, PixArt PAW3399 sensor, IS31FL3206 RGB LED driver. Not affiliated
with or endorsed by Razer.

- Plain USB HID mouse plus a vendor control interface; no driver needed.
- 3 on-board profiles with lighting (per-LED colours, solid / blink /
  breathe / spectrum / fade, optionally offset per LED so they move across
  the LEDs), up to 5 DPI stages with optional separate Y CPI, a
  hold-for-DPI-shift button and button mapping; stored in flash.
- Report rate, button debounce (optionally eager on the mechanical
  buttons), sensor rotation/orientation and the DPI/profile indicators are
  settings too.
- Macro record/playback, host-controlled LEDs, optional LED idle timeout
  (fade to off or a dim glow; ignores desk vibration).
- Scroll wheel decoder that learns the encoder's detent positions
  (configurable for other encoders).
- Recovers by itself: a watchdog, and the sensor and LED driver are
  restarted if they stop answering; a diagnostics report counts what
  happened. A click (or deliberate movement) wakes a sleeping PC.
- USB DFU bootloader: firmware updates with `dfu-util`, with button-chord
  recovery into DFU or the NXP ROM's USB drive. Updates (even a mass
  erase) keep the sensor script and settings; it falls back to DFU if an
  update keeps crashing, and shows DFU mode on the LEDs.
- `tools/da2ctl.py` to configure it all from Linux; the protocol is
  documented and self-describing (capabilities and change events) so
  other configuration tools are easy to write.

**Status:** runs on the author's mouse. Opening the case is needed once, to
install the bootloader. You can lose the stock firmware if you skip the backup.
Use at your own risk.

## Quick start

```sh
nix develop                    # or install rustup, just, a C linker, dfu-util
just build && just test
```

Then follow [`docs/boot-and-flash.md`](docs/boot-and-flash.md):

```sh
just backup /dev/sdX               # mouse in the NXP ROM USB drive: back up and check the stock flash
just install-bootloader /dev/sdX   # backs up again, then asks before installing
just flash-app                     # mouse plugged in holding the wheel click
just sensor-init                   # store your own sensor power-up script
just ctl info
```

The sensor power-up script is Razer/PixArt data: it is not in this repo or in
the firmware image. `just backup` extracts it from your own mouse's stock
firmware, and keeps the backup in `~/.local/share/grim-snek/backups`. Without it, everything except pointer motion works and the logo
blinks red.

Reinstalling the bootloader later (wheel click + DPI or profile at plug-in
opens the ROM drive, no case opening) erases the whole flash: save the
sensor script and settings first with `just backup-persistent`, and put
them back with `just restore-persistent` instead of `just sensor-init`.

**Partly tested:** `just install-bootloader` and the persistent backup /
restore have been run end to end reinstalling over Grim Snek. Backing up and
extracting from *stock* firmware through the recipes, and restoring a stock
backup, have not (`docs/boot-and-flash.md`). Check each step's output.

## USB IDs

Grim Snek uses `1209:0001`, the shared **pid.codes test ID**: anyone may use
it for private testing, so other devices may use it too. The udev rules and
`tools/da2ctl.py` therefore also match the product string or the vendor
usage page. Grim Snek never uses Razer's or NXP's IDs.

Install `udev/70-grim-snek.rules` for access without root.

## Layout

| Crate / folder | What |
|---|---|
| `firmware/` | the mouse firmware (hardware side of the main loop) |
| `da2-logic/` | everything testable on the host: main-loop decisions, settings, control protocol, sensor and LED drivers, wheel decoder |
| `bootloader/`, `grim-boot/` | the DFU bootloader and what it shares with the app (flash layout, image header, RAM mailbox) |
| `lpc51u68-pac/` | peripheral access crate generated with svd2rust from NXP's SVD (`generate.sh` pins the sources and tools) |
| `lpc51u68-hal/` | a minimal HAL: clocks, GPIO, IOCON, I2C and SPI masters, timer, syscon, and a USB device driver for `usb-device` |
| `xtask/`, `tools/`, `udev/` | image packing and checks, `da2ctl.py` and the firmware extractor, udev rules |

The PAC and HAL are written for this mouse and not published, but nothing in
them is mouse-specific, so they may be a useful start for other LPC51U68
projects; the HAL only covers what the firmware uses.

More in [`docs/BUILD.md`](docs/BUILD.md) and [`docs/README.md`](docs/README.md).

## Licence

Licensed under either of [Apache-2.0](LICENSE-APACHE) or [MIT](LICENSE-MIT) at
your option. `lpc51u68-pac/svd/LPC51U68.svd` is NXP's, BSD-3-Clause.
