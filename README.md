# Grim Snek

Open-source Rust firmware for the **Razer DeathAdder V2** (wired, RZ01-03210):
NXP LPC51U68, PixArt PAW3399 sensor, IS31FL3206 RGB LED driver. Not affiliated
with or endorsed by Razer.

- Plain USB HID mouse plus a vendor control interface; no driver needed.
- 3 on-board profiles with colour, brightness, up to 5 DPI stages and button
  mapping; stored in flash.
- Macro record/playback, host-controlled LEDs.
- Scroll wheel decoder that learns the encoder's detent positions
  (configurable for other encoders).
- USB DFU bootloader: firmware updates with `dfu-util`, with button-chord
  recovery into DFU or the NXP ROM's USB drive.
- `tools/da2ctl.py` to configure it all from Linux.

**Status:** runs on the author's mouse. Opening the case is needed once, to
install the bootloader. You can lose the stock firmware if you skip the backup.
Use at your own risk.

## Quick start

```sh
nix-shell -p gcc just          # or install rustup, just, a C linker, dfu-util
just build && just test
```

Then follow [`docs/boot-and-flash.md`](docs/boot-and-flash.md):

```sh
just install-bootloader /dev/sdX   # backs up the stock flash first, then installs
just flash-app                     # mouse plugged in holding the wheel click
just sensor-init                   # store your own sensor power-up script
just ctl info
```

The sensor power-up script is Razer/PixArt data: it is not in this repo or in
the firmware image. `just backup` extracts it from your own mouse's stock
firmware (or use your copy of Razer's updater, `tools/extract/`). Without it,
everything except pointer motion works and the logo blinks red.

Install `udev/70-grim-snek.rules` for access without root.

## Layout

See [`docs/BUILD.md`](docs/BUILD.md) and [`docs/README.md`](docs/README.md).

## Licence

Licensed under either of [Apache-2.0](LICENSE-APACHE) or [MIT](LICENSE-MIT) at
your option. `lpc51u68-pac/svd/LPC51U68.svd` is NXP's, BSD-3-Clause.
