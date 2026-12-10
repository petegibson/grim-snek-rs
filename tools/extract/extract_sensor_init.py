#!/usr/bin/env python3
"""Extract the PAW3399 power-up register script from your own mouse's stock
firmware, for `da2ctl.py sensor-init write` (`just backup` / `just sensor-init`).

The script is Razer/PixArt data and must never be committed or redistributed:
every user extracts it locally, from either

* a flash backup of their own mouse taken while it still runs the stock
  firmware (`firmware.bin` from the NXP ROM USB drive; `just backup`), or
* their own copy of Razer's official updater
  (DeathAdder V2_FirmwareUpdater_v1.04.01_r1.exe).

The script is found as the longest run of back-to-back "write register"
calls in the firmware's code (`find_init_script`).

Output: a binary file of N (register, value) byte pairs, in write order.
Each write is an SPI transfer [register | 0x80, value]; register 0x7F selects
the register bank.

Usage:
    python3 -I tools/extract/extract_sensor_init.py <firmware.bin | updater.exe> [out.bin]

Default output: sensor_init.bin in the current directory.
Only the Python standard library is used. Nothing is executed.
"""
import hashlib
import io
import os
import struct
import sys
import zipfile

# SHA-256 of the reassembled application image from updater v1.04.01_r1.
KNOWN_IMAGE_SHA256 = {
    "be0f59ff6d96dba4ea4ab3447ac85442d1d3c6681ae267add80e7b5da493b24d": "1.04.01",
}
# SHA-256 of the extracted v1.04.01 script (94 pairs).
KNOWN_SCRIPT_SHA256 = {
    "74bba7638171c468b8f69fee478686bc0c87d5942a114b394a481c624b0983ce": "1.04.01",
}
IMAGE_BASE = 0x2000_0000
MIN_RUN = 64  # the init script is the longest straight-line run of writes


def read_7bit(b, o):
    v = s = 0
    while True:
        c = b[o]
        o += 1
        v |= (c & 0x7F) << s
        s += 7
        if c < 0x80:
            return v, o


def resources_strings(blob):
    """Return {name: str} for string entries of a .NET .resources file."""
    magic, _ver, skip = struct.unpack_from("<III", blob, 0)
    if magic != 0xBEEFCACE:
        raise ValueError("not a .NET resources file")
    o = 12 + skip
    _rver, nres, ntypes = struct.unpack_from("<III", blob, o)
    o += 12
    for _ in range(ntypes):
        ln, o = read_7bit(blob, o)
        o += ln
    o = (o + 7) & ~7
    o += 4 * nres  # name hashes
    positions = struct.unpack_from("<%dI" % nres, blob, o)
    o += 4 * nres
    (data_section,) = struct.unpack_from("<I", blob, o)
    o += 4
    out = {}
    for p in positions:
        q = o + p
        ln, q = read_7bit(blob, q)
        name = blob[q:q + ln].decode("utf-16le")
        q += ln
        (doff,) = struct.unpack_from("<I", blob, q)
        tc, r = read_7bit(blob, data_section + doff)
        if tc == 0x01:  # string
            ln, r = read_7bit(blob, r)
            out[name] = blob[r:r + ln].decode("utf-8")
    return out


def firmware_image(updater_path):
    raw = open(updater_path, "rb").read()
    # The updater is a self-extracting zip; zipfile copes with the PE prefix.
    with zipfile.ZipFile(io.BytesIO(raw)) as z:
        res = z.read("DeviceUpdater.resources")
    strings = resources_strings(res)
    keys = sorted((k for k in strings if k.startswith("DevFWLine")),
                  key=lambda k: int(k[len("DevFWLine"):]))
    if not keys:
        raise ValueError("no firmware lines found in DeviceUpdater.resources")
    mem, base = {}, 0
    for k in keys:
        line = strings[k].strip()
        rec = bytes.fromhex(line[1:])
        if sum(rec) & 0xFF:
            raise ValueError("bad Intel HEX checksum in " + k)
        n, addr, typ = rec[0], (rec[1] << 8) | rec[2], rec[3]
        data = rec[4:4 + n]
        if typ == 0:
            for i, x in enumerate(data):
                mem[base + addr + i] = x
        elif typ == 4:
            base = int.from_bytes(data, "big") << 16
    lo, hi = min(mem), max(mem)
    if lo != IMAGE_BASE:
        raise ValueError("unexpected image base %#x" % lo)
    return bytes(mem.get(a, 0xFF) for a in range(lo, hi + 1)), strings.get("DevFWVer")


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
    to a single function, and return its (reg, val) pairs (r0 = reg, r1 = val)."""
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
            t = bl_target(IMAGE_BASE + pc, hw, hw2)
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
    raw = open(sys.argv[1], "rb").read()
    if zipfile.is_zipfile(io.BytesIO(raw)):
        img, ver = firmware_image(sys.argv[1])
        source = "updater firmware %s" % ver
        if hashlib.sha256(img).hexdigest() not in KNOWN_IMAGE_SHA256:
            print("warning: unknown updater firmware image (version %s)" % ver, file=sys.stderr)
    else:
        img, source = raw, "flash backup"
    try:
        pairs = find_init_script(img)
    except ValueError as e:
        sys.exit("%s: %s - is this the stock firmware? (a mouse already running "
                 "Grim Snek has no script to extract)" % (sys.argv[1], e))
    blob = bytes(x for p in pairs for x in p)
    digest = hashlib.sha256(blob).hexdigest()
    known = KNOWN_SCRIPT_SHA256.get(digest)
    d = os.path.dirname(os.path.abspath(out))
    os.makedirs(d, exist_ok=True)
    with open(out, "wb") as f:
        f.write(blob)
    print("%s: wrote %d register writes to %s (%s)" % (
        source, len(pairs), out,
        "matches the known v%s script" % known if known else "UNVERIFIED: sha256 %s" % digest))


if __name__ == "__main__":
    main()
