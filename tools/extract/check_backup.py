#!/usr/bin/env python3
"""Check a flash backup (`firmware.bin` from the NXP ROM USB drive) before
the flash is overwritten (`just backup`, `just install-bootloader`).

The checks are about the image, not one firmware version: any stock
version should pass, and the sensor script only has to be found and look
like register writes (its bytes are not compared with anything).

Usage:
    python3 -I tools/extract/check_backup.py <firmware.bin> [sensor_init.bin]

Writes the sensor script to the second path if it is found. Prints a
summary; exit status 0 = a usable stock backup, 2 = a valid image of Grim
Snek (nothing to restore stock from), 1 = not usable.
Only the Python standard library is used. Nothing is executed.
"""
import os
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import extract_sensor_init  # noqa: E402

FLASH_LEN = 0x40000
CRP_OFFSET = 0x2FC
# NXP code read protection values (UM11071): restoring an image with one
# of these would lock the ROM drive, NO_ISP and CRP3 for good.
CRP_VALUES = {
    0x12345678: "CRP1",
    0x87654321: "CRP2",
    0x43218765: "CRP3",
    0x4E697370: "NO_ISP",
}
RAM = [(0x0400_0000, 0x0400_8000), (0x2000_0000, 0x2001_8000)]  # SRAMX, SRAM0+1


def check(img):
    """Return (problems, notes, is_grim_snek, script or None); script is
    (init pairs, script bytes, number of after-poll writes)."""
    problems, notes = [], []
    if len(img) < FLASH_LEN:
        problems.append("only %d bytes: expected at least %d (256 KiB)" % (len(img), FLASH_LEN))
        return problems, notes, False, None
    flash, tail = img[:FLASH_LEN], img[FLASH_LEN:]
    if tail and any(tail):
        notes.append("%d bytes after the flash are not zero (unexpected, kept as is)" % len(tail))
    if flash.count(0xFF) == FLASH_LEN or flash.count(0) == FLASH_LEN:
        problems.append("the flash is blank")
        return problems, notes, False, None

    words = struct.unpack_from("<8I", flash)
    sp, reset = words[0], words[1]
    if not any(lo < sp <= hi for lo, hi in RAM):
        problems.append("initial stack pointer %#010x is not in RAM" % sp)
    if not (reset & 1 and reset < FLASH_LEN):
        problems.append("reset vector %#010x is not Thumb code in flash" % reset)
    if sum(words) & 0xFFFF_FFFF:
        problems.append("vector table checksum is wrong: the ROM would not boot it")

    crp = struct.unpack_from("<I", flash, CRP_OFFSET)[0]
    if crp in CRP_VALUES:
        problems.append("code read protection %s is set: restoring it would lock the "
                        "ROM drive" % CRP_VALUES[crp])

    grim = b"GRIMBOOT" in flash[:0x8000]
    pairs = None
    if grim:
        notes.append("this is Grim Snek, not the stock firmware")
    else:
        try:
            blob, pairs, recovery, tail = extract_sensor_init.build_script(flash)
        except ValueError as e:
            problems.append("sensor power-up script not found (%s)" % e)
        else:
            if any(reg >= 0x80 for reg, _ in pairs):
                problems.append("sensor script has register numbers above 0x7f")
                pairs = None
            elif not any(reg == 0x7F for reg, _ in pairs):
                notes.append("sensor script never selects a register bank (unusual)")
            if pairs is not None and not (recovery or tail):
                notes.append("writes after the init-status poll not found (the script still works)")
            if pairs is not None:
                pairs = (pairs, blob, len(recovery) + len(tail))
    return problems, notes, grim, pairs


def main():
    if len(sys.argv) not in (2, 3):
        sys.exit(__doc__)
    img = open(sys.argv[1], "rb").read()
    problems, notes, grim, pairs = check(img)
    for n in notes:
        print("note: " + n)
    for p in problems:
        print("PROBLEM: " + p)
    if problems:
        print("%s: NOT a usable backup" % sys.argv[1])
        return 1
    if grim:
        print("%s: valid image of Grim Snek (no stock firmware to keep)" % sys.argv[1])
        return 2
    if len(sys.argv) == 3:
        with open(sys.argv[2], "wb") as f:
            f.write(pairs[1])
    print("%s: looks like a complete stock image (vectors, checksum, CRP off, "
          "sensor script with %d register writes + %d after the poll)" % (sys.argv[1], len(pairs[0]), pairs[2]))
    return 0


if __name__ == "__main__":
    sys.exit(main())
