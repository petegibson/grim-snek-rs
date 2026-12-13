set positional-arguments

target := "thumbv6m-none-eabi"
cargo := "cargo +1.96.0"
dist := justfile_directory() / "target/dist"
bootloader := dist / "grim-snek-bootloader.bin"
app := dist / "grim-snek-app.dfu.bin"
backups := justfile_directory() / "backup"

default:
    @just --list

# Build the bootloader and firmware images into target/dist.
build:
    {{cargo}} xtask dist
    {{cargo}} xtask check {{quote(bootloader)}}

# Host-side tests and lints.
test:
    {{cargo}} test --locked
    {{cargo}} clippy --locked --all-targets -- -D warnings
    {{cargo}} clippy --locked --release --target {{target}} -p grim-snek-bootloader -p da2-firmware -- -D warnings

# Upload a firmware image over DFU (default: the one `just build` made).
flash-app image=app: build
    just dfu -s 0x8000:leave -D {{quote(image)}}

# Save the persistent area (sensor script and settings, 0x3DF00..0x40000)
# over DFU to backup/<time>/persistent.bin, e.g. before reinstalling the
# bootloader. The mouse stays in DFU afterwards.
backup-persistent:
    #!/usr/bin/env bash
    set -euo pipefail
    dir={{quote(backups)}}/$(date +%Y%m%d-%H%M%S)
    mkdir -p -- "$dir"
    just dfu -s 0x3DF00:8448 -U "$dir/persistent.bin"
    echo "Saved $dir/persistent.bin; restore with: just restore-persistent"

# Write a saved persistent area back over DFU (default: the newest backup's)
# and start the app.
restore-persistent file="":
    #!/usr/bin/env bash
    set -euo pipefail
    file=$1
    if [[ -z $file ]]; then
        file=$(ls -1d {{quote(backups)}}/*/persistent.bin 2>/dev/null | tail -n 1)
        [[ -n $file ]] || { echo "No backup/*/persistent.bin: run 'just backup-persistent' first." >&2; exit 1; }
    fi
    [[ $(stat -c %s -- "$file") == 8448 ]] || { echo "$file is not an 8448-byte persistent area." >&2; exit 1; }
    just dfu -s 0x3DF00:leave -D "$file"

# Run dfu-util on the mouse (switching it into the bootloader if needed).
# Uses dfu-util from PATH; without one, falls back to running it with Nix.
[private]
dfu *args:
    #!/usr/bin/env bash
    set -euo pipefail
    dfu=(dfu-util)
    if ! command -v dfu-util >/dev/null; then
        command -v nix >/dev/null || { echo "dfu-util not found: install it (docs/BUILD.md)." >&2; exit 1; }
        dfu=(nix run nixpkgs#dfu-util --)
    fi
    "${dfu[@]}" -d 1209:0001 -E 2 -a 0 "$@"

# Copy the flash of a mouse in NXP ROM USB mode (drive "CRP DISABLD") to
# backup/<time>/firmware.bin and extract the sensor power-up script from it.
backup device:
    #!/usr/bin/env bash
    set -euo pipefail
    device=$(realpath -- "$1")
    if [[ $(lsblk -dn -o TRAN,FSTYPE,LABEL -- "$device" | xargs) != 'usb vfat CRP DISABLD' ]]; then
        echo "Expected a USB FAT device labeled CRP DISABLD at $device (docs/boot-and-flash.md)." >&2
        exit 1
    fi
    if findmnt -n -S "$device" >/dev/null; then
        udisksctl unmount -b "$device"
    fi
    udisksctl mount -b "$device" -o ro
    mountpoint=$(findmnt -n -o TARGET -S "$device")
    dir={{quote(backups)}}/$(date +%Y%m%d-%H%M%S)
    mkdir -p -- "$dir"
    cp -- "$mountpoint/firmware.bin" "$dir/firmware.bin"
    udisksctl unmount -b "$device"
    (cd -- "$dir" && sha256sum firmware.bin | tee firmware.bin.sha256)
    echo "Backup saved to $dir (keep it: it is the only way back to the stock firmware)."
    if python3 -I tools/extract/extract_sensor_init.py "$dir/firmware.bin" "$dir/sensor_init.bin"; then
        echo "After installing, store it with: just sensor-init $dir/sensor_init.bin"
    else
        echo "No sensor script in this backup (not stock firmware?); use a backup taken before installing." >&2
    fi

# Back up the mouse, then install the bootloader via NXP ROM ISP.
install-bootloader device: build
    #!/usr/bin/env bash
    set -euo pipefail
    just backup "$1"
    device=$(realpath -- "$1")
    udisksctl mount -b "$device" -o rw
    mountpoint=$(findmnt -n -o TARGET -S "$device")
    rm -- "$mountpoint/firmware.bin"
    cp -- {{quote(bootloader)}} "$mountpoint/firmware.bin"
    sync -f "$mountpoint"
    udisksctl unmount -b "$device"
    printf '%s\n' 'Reconnect the mouse while holding the wheel click to enter Grim Snek DFU, then run: just flash-app'

# Store the sensor power-up script on the mouse (default: newest backup's).
sensor-init file="":
    #!/usr/bin/env bash
    set -euo pipefail
    file=$1
    if [[ -z $file ]]; then
        file=$(ls -1d {{quote(backups)}}/*/sensor_init.bin 2>/dev/null | tail -n 1)
        [[ -n $file ]] || { echo "No backup/*/sensor_init.bin: run 'just backup' or give a file." >&2; exit 1; }
    fi
    python3 -I tools/da2ctl.py sensor-init write "$file"

# Run the control tool, e.g. `just ctl info`.
ctl *args:
    python3 -I tools/da2ctl.py "$@"
