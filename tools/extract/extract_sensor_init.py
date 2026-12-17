#!/usr/bin/env python3
"""Extract the PAW3399 power-up register script from a flash backup of your
own mouse, for `da2ctl.py sensor-init write` (`just backup` / `just sensor-init`).

The script is Razer/PixArt data and must never be committed or redistributed:
every user extracts it locally from a backup of their own mouse, taken while
it still runs the stock firmware (`firmware.bin` from the NXP ROM USB drive;
`just backup` does this).

The script is found as the longest run of back-to-back "write register"
calls in the firmware's code (`find_init_script`).

Output: a binary file of (register, value) byte pairs, in write order.
Each write is an SPI transfer [register | 0x80, value]; register 0x7F selects
the register bank. If the firmware's writes after its init-status poll are
found (`find_after_poll`), they follow a marker pair [0xFF, n]: the n pairs
after it are written only if the sensor never reports ready, the rest
always (`paw3399::SCRIPT_MARK` in the firmware).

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
INIT_STATUS = 0x6C  # register polled after the script (see paw3399.rs)
SCRIPT_MARK = 0xFF
AFTER_POLL_SCAN = 0x60  # bytes of code searched after the poll read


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
    """The init script's (reg, val) pairs."""
    return find_init(img)[0]


def find_init(img):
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
    return [(c[2], c[3]) for c in best], best[0][1]


def find_after_poll(img, write_fn):
    """The writes the firmware makes after polling INIT_STATUS: (recovery,
    tail) pair lists, or None if not found exactly once.

    Looks for `movs r0, #INIT_STATUS; bl read` (any function but `write_fn`)
    and, in the code after it, `movs r1/r0, #imm; bl write_fn` calls up to the
    next other call or return. A forward conditional branch before the first
    of them that lands among them skips the recovery: writes before its
    target are the recovery, the rest the tail. Nothing is executed."""
    found = []
    n = len(img) & ~1
    for pc in range(0, n - 4, 2):
        hw = struct.unpack_from("<H", img, pc)[0]
        if hw != 0x2000 | INIT_STATUS:  # movs r0, #INIT_STATUS
            continue
        t = bl_target(pc + 2, *struct.unpack_from("<HH", img, pc + 2)) if pc + 6 <= n else None
        if t is None or t == write_fn:
            continue
        writes, branches, regs = [], [], {}
        q = pc + 6
        while q < min(n - 4, pc + 6 + AFTER_POLL_SCAN):
            hw = struct.unpack_from("<H", img, q)[0]
            if (hw & 0xF800) == 0x2000 and (hw >> 8) & 7 in (0, 1):
                regs[(hw >> 8) & 7] = hw & 0xFF
                q += 2
                continue
            t = bl_target(q, hw, struct.unpack_from("<H", img, q + 2)[0])
            if t is not None:
                if t != write_fn:
                    break
                if 0 not in regs or 1 not in regs or regs[0] >= 0x80:
                    writes = None
                    break
                writes.append((q, regs[0], regs[1]))
                regs = {}
                q += 4
                continue
            if (hw & 0xF000) == 0xD000 and (hw >> 8) & 0xF < 0xE:  # b<cond>
                off = hw & 0xFF
                off = off - 0x100 if off & 0x80 else off
                branches.append((q, q + 4 + 2 * off))
            elif (hw & 0xFF00) == 0xBD00 or hw == 0x4770:  # pop {.., pc} / bx lr
                break
            regs = {}
            q += 2
        if writes:
            found.append((writes, branches))
    if len(found) != 1:
        return None
    writes, branches = found[0]
    first, last = writes[0][0], writes[-1][0]
    skip = [t for b, t in branches if b < first and first < t <= last + 4]
    split = skip[-1] if skip else first
    recovery = [(r, v) for q, r, v in writes if q < split]
    tail = [(r, v) for q, r, v in writes if q >= split]
    return recovery, tail


def build_script(img):
    """(script bytes, init pairs, recovery pairs, tail pairs); the tail
    parts empty (and no marker) if the after-poll writes are not found."""
    pairs, write_fn = find_init(img)
    after = find_after_poll(img, write_fn)
    recovery, tail = after if after else ([], [])
    blob = bytes(x for p in pairs for x in p)
    if after:
        blob += bytes([SCRIPT_MARK, len(recovery)])
        blob += bytes(x for p in recovery + tail for x in p)
    return blob, pairs, recovery, tail


def main():
    if len(sys.argv) not in (2, 3):
        sys.exit(__doc__)
    out = sys.argv[2] if len(sys.argv) == 3 else "sensor_init.bin"
    img = open(sys.argv[1], "rb").read()
    try:
        blob, pairs, recovery, tail = build_script(img[:0x40000])
    except ValueError as e:
        sys.exit("%s: %s - is this a backup of the stock firmware? (a mouse already "
                 "running Grim Snek has no script to extract)" % (sys.argv[1], e))
    # The known hash covers the writes before the poll.
    digest = hashlib.sha256(bytes(x for p in pairs for x in p)).hexdigest()
    known = KNOWN_SCRIPT_SHA256.get(digest)
    os.makedirs(os.path.dirname(os.path.abspath(out)), exist_ok=True)
    with open(out, "wb") as f:
        f.write(blob)
    after = ("%d after the init-status poll (%d only if it fails)" % (len(recovery) + len(tail), len(recovery))
             if recovery or tail else "after-poll writes NOT found")
    print("%s: wrote %d register writes + %s to %s (%s)" % (
        sys.argv[1], len(pairs), after, out,
        "matches the known v%s script" % known if known else "UNVERIFIED: sha256 %s" % digest))

if __name__ == "__main__":
    main()
