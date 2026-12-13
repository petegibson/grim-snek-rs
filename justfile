set positional-arguments

target := "thumbv6m-none-eabi"
cargo := "cargo +1.96.0"
dist := justfile_directory() / "target/dist"
bootloader := dist / "grim-snek-bootloader.bin"
app := dist / "grim-snek-app.dfu.bin"
# Outside the checkout, so they survive deleting it (or a worktree).
backups := env("GRIM_SNEK_BACKUPS", data_directory() / "grim-snek" / "backups")
# `just force=1 install-bootloader ...` skips the backup checks.
force := ""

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

# Over DFU, to <backups>/<time>/persistent.bin, e.g. before reinstalling
# the bootloader. The mouse stays in DFU afterwards.
# Save the persistent area (sensor script and settings).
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
        [[ -n $file ]] || { echo "No {{backups}}/*/persistent.bin: run 'just backup-persistent' first." >&2; exit 1; }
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

# Reads it twice and checks it (tools/extract/check_backup.py, result in
# check.txt); a stock image also gives sensor_init.bin.
# Back up the flash of a mouse in NXP ROM USB mode to <backups>/<time>/.
backup device:
    #!/usr/bin/env bash
    set -euo pipefail
    device=$(realpath -- "$1")
    if [[ $(lsblk -dn -o TRAN,FSTYPE,LABEL -- "$device" | xargs) != 'usb vfat CRP DISABLD' ]]; then
        echo "Expected a USB FAT device labeled CRP DISABLD at $device (docs/boot-and-flash.md)." >&2
        exit 1
    fi
    copy() {
        if findmnt -n -S "$device" >/dev/null; then udisksctl unmount -b "$device" >/dev/null; fi
        udisksctl mount -b "$device" -o ro >/dev/null
        cp -- "$(findmnt -n -o TARGET -S "$device")/firmware.bin" "$1"
        udisksctl unmount -b "$device" >/dev/null
    }
    dir={{quote(backups)}}/$(date +%Y%m%d-%H%M%S)
    mkdir -p -- "$dir"
    trap '[[ -s $dir/check.txt ]] || rm -rf -- "$dir"' EXIT
    copy "$dir/firmware.bin"
    copy "$dir/firmware.bin.again"
    if ! cmp -s -- "$dir/firmware.bin" "$dir/firmware.bin.again"; then
        echo "Two reads of the flash differ: check the cable and try again." >&2
        exit 1
    fi
    rm -- "$dir/firmware.bin.again"
    (cd -- "$dir" && sha256sum firmware.bin > firmware.bin.sha256)
    status=0
    python3 -I tools/extract/check_backup.py "$dir/firmware.bin" "$dir/sensor_init.bin" \
        | tee "$dir/check.txt" || status=${PIPESTATUS[0]}
    case $status in
        0) echo stock >> "$dir/check.txt"
           echo "Backup saved to $dir; keep it (and a copy elsewhere): it is the only way back to the stock firmware."
           echo "After installing, store the sensor script with: just sensor-init" ;;
        2) echo grim-snek >> "$dir/check.txt"
           echo "Backup saved to $dir (Grim Snek; your stock backup is an earlier one)." ;;
        *) echo bad >> "$dir/check.txt"
           echo "Backup in $dir FAILED its checks (above)." >&2
           exit 1 ;;
    esac

# Takes a checked backup first (just backup); over stock firmware it asks
# before overwriting it. `just force=1 install-bootloader ...` installs even
# if the backup checks fail, without asking.
# Install the bootloader via the NXP ROM USB drive.
install-bootloader device: build
    #!/usr/bin/env bash
    set -euo pipefail
    force={{quote(force)}}
    if ! just backup "$1"; then
        [[ -n $force ]] || { echo "Not installing. To install anyway: just force=1 install-bootloader $1" >&2; exit 1; }
        echo "force=1: installing anyway." >&2
    fi
    newest=$(ls -1d {{quote(backups)}}/*/check.txt 2>/dev/null | tail -n 1)
    if [[ -z $force && $(tail -n 1 -- "$newest") == stock ]]; then
        echo
        echo "This replaces the stock firmware. Your backup: $(dirname -- "$newest")"
        read -r -p "Type yes to install Grim Snek's bootloader: " answer
        [[ $answer == yes ]] || { echo "Not installing." >&2; exit 1; }
    fi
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
        [[ -n $file ]] || { echo "No {{backups}}/*/sensor_init.bin: run 'just backup' or give a file." >&2; exit 1; }
    fi
    python3 -I tools/da2ctl.py sensor-init write "$file"

# Run the control tool, e.g. `just ctl info`.
ctl *args:
    python3 -I tools/da2ctl.py "$@"
