#!/usr/bin/env python3
"""Extract the PAW3399 power-up register script from a flash backup of your
own mouse, for `da2ctl.py sensor-init write` (`just backup` / `just sensor-init`).

The script is Razer/PixArt data and must never be committed or redistributed:
every user extracts it locally from a backup of their own mouse, taken while
it still runs the stock firmware (`firmware.bin` from the NXP ROM USB drive;
`just backup` does this).

The script is found as the longest run of back-to-back "write register"
calls in the firmware's code (`find_init_script`).

Output: a binary file of N (register, value) byte pairs, in write order.
Each write is an SPI transfer [register | 0x80, value]; register 0x7F selects
the register bank.

Usage:
    python3 -I tools/extract/extract_sensor_init.py <firmware.bin> [out.bin]

Default output: sensor_init.bin in the current directory.
Only the Python standard library is used. Nothing is executed.
"""
import hashlib
import os
import struct
import sys

# SHA-256 of the script from stock firmware v1.04.01 (94 pairs).
KNOWN_SCRIPT_SHA256 = {
    "74bba7638171c468b8f69fee478686bc0c87d5942a114b394a481c624b0983ce": "1.04.01",
}
MIN_RUN = 64  # the init script is the longest straight-line run of writes


def bl_target(pc, hw1, hw2):
    """Decode a Thumb BL (T1) at pc; return target or None."""
    if (hw1 & 0xF800) != 0xF000 or (hw2 & 0xD000) != 0xD000:
        return None
    s = (hw1 >> 10) & 1
    imm10 = hw1 & 0x3FF
    j1 = (hw2 >> 13) & 1
    j2 = (hw2 >> 11) & 1
    imm11 = hw2 & 0x7FF
    i1 = 1 - (j1 ^ s)
    i2 = 1 - (j2 ^ s)
    off = (s << 24) | (i1 << 23) | (i2 << 22) | (imm10 << 12) | (imm11 << 1)
    if s:
        off -= 1 << 25
    return pc + 4 + off


def find_init_script(img):
    """Find the longest run of back-to-back `movs r0/r1,#imm; movs; bl f` calls
    to a single function, and return its (reg, val) pairs (r0 = reg, r1 = val).

    Call targets are only compared with each other, so offsets in the file
    serve as addresses wherever the code is loaded."""
    calls = []  # (pc_of_bl, target, r0, r1)
    regs = {}
    pc = 0
    n = len(img) & ~1
    while pc + 2 <= n:
        hw = struct.unpack_from("<H", img, pc)[0]
        if (hw & 0xF800) == 0x2000:  # movs rd, #imm8
            rd = (hw >> 8) & 7
            if rd in (0, 1):
                regs[rd] = hw & 0xFF
            else:
                regs = {}
            pc += 2
            continue
        if pc + 4 <= n:
            hw2 = struct.unpack_from("<H", img, pc + 2)[0]
            t = bl_target(pc, hw, hw2)
            if t is not None:
                calls.append((pc, t, regs.get(0), regs.get(1)))
                regs = {}
                pc += 4
                continue
        regs = {}
        pc += 2
    best, run = [], []
    for c in calls:
        ok = (run and c[1] == run[-1][1] and c[0] - run[-1][0] == 8
              and c[2] is not None and c[3] is not None)
        if ok:
            run.append(c)
        else:
            if len(run) > len(best):
                best = run
            run = [c] if c[2] is not None and c[3] is not None else []
    if len(run) > len(best):
        best = run
    if len(best) < MIN_RUN:
        raise ValueError("init script not found (longest run %d)" % len(best))
    return [(c[2], c[3]) for c in best]


def main():
    if len(sys.argv) not in (2, 3):
        sys.exit(__doc__)
    out = sys.argv[2] if len(sys.argv) == 3 else "sensor_init.bin"
    img = open(sys.argv[1], "rb").read()
    try:
        pairs = find_init_script(img)
    except ValueError as e:
        sys.exit("%s: %s - is this a backup of the stock firmware? (a mouse already "
                 "running Grim Snek has no script to extract)" % (sys.argv[1], e))
    blob = bytes(x for p in pairs for x in p)
    digest = hashlib.sha256(blob).hexdigest()
    known = KNOWN_SCRIPT_SHA256.get(digest)
    os.makedirs(os.path.dirname(os.path.abspath(out)), exist_ok=True)
    with open(out, "wb") as f:
        f.write(blob)
    print("%s: wrote %d register writes to %s (%s)" % (
        sys.argv[1], len(pairs), out,
        "matches the known v%s script" % known if known else "UNVERIFIED: sha256 %s" % digest))


if __name__ == "__main__":
    main()
