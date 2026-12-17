#!/usr/bin/env python3
"""Configure Grim Snek (DeathAdder V2 open firmware) over its control HID interface.

Linux only (hidraw). Standard library only. Protocol: docs/host-protocol.md.

Examples:
  da2ctl.py info
  da2ctl.py select 2                       # switch to profile 2 (1-based)
  da2ctl.py profile 1 --colour 00ff80 --brightness 40 --cpi 800,1600,3200
  da2ctl.py profile 3 --button back=macro-record --button forward=macro-toggle
  da2ctl.py profile 1 --button forward=dpi-shift --shift-cpi 400   # hold for 400 CPI
  da2ctl.py profile 1 --zones ff0000 00ff00 0000ff --effect breathe --period 3000
  da2ctl.py profile 2 --effect spectrum --period 8000
  da2ctl.py profile 1 --effect breathe --phase 0 0 180  # wheel and logo take turns
  da2ctl.py profile 1 --zones ff0000 00ff00 0000ff --effect fade --phase 0 120 240
  da2ctl.py profile 1 --y-cpi 400,1600,0,0   # per-stage Y CPI (0 = same as X)
  da2ctl.py indicators --dpi off | --dpi-ms 800 | --profile-blink off
  da2ctl.py sensor --rotate -10 | --swap-xy yes --invert-x yes
  da2ctl.py input --rate 500 --press 4 --release 6
  da2ctl.py watch                          # print change notifications
  da2ctl.py motion                         # measure X/Y counts against a ruler
  da2ctl.py caps                           # capabilities report
  da2ctl.py led ff0000 --effect blink --period 500 --timeout 10
  da2ctl.py led ff0000 00ff00 0000ff       # bottom, logo, wheel
  da2ctl.py led release                    # hand the LEDs back to the firmware
  da2ctl.py idle --timeout 600 --brightness 20   # dim the LEDs after 10 min idle
  da2ctl.py idle --timeout 0               # never fade (default)
  da2ctl.py save | reload | defaults
  da2ctl.py wheel-log                      # capture the scroll encoder, detent by detent
  da2ctl.py sensor-init write sensor_init.bin   # store your sensor power-up script
  da2ctl.py sensor-init status | erase
"""

import argparse
import fcntl
import select
import glob
import os
import struct
import sys
import time
import hashlib
import zlib

VID, PID = 0x1209, 0x0001
VENDOR_PAGE = bytes([0x06, 0x00, 0xFF])
MOUSE_PAGE = bytes([0x05, 0x01, 0x09, 0x02])  # Generic Desktop, Mouse
MOUSE_REPORT_LEN = 7  # buttons, x (i16), y (i16), wheel, pan

ID_INFO, ID_STATE, ID_COMMAND, ID_PROFILE, ID_LED = 0x01, 0x02, 0x03, 0x10, 0x20
ID_CAPS, CAPS_LEN, ID_EVENT, EVENT_LEN = 0x04, 36, 0x05, 5
ID_PROFILE_EXT = 0x18
ID_INDICATORS, INDICATORS_LEN = 0x22, 4
ID_SENSOR, SENSOR_LEN = 0x32, 3
ID_INPUT = 0x33
ID_BUILD, BUILD_LEN, ID_DIAG, DIAG_LEN, ID_BOOTLOADER = 0x06, 32, 0x07, 26, 0x08
RESET_CAUSES = ["power-on", "reset pin", "watchdog", "brown-out", "software"]
RATES = {1000: 1, 500: 2, 250: 4, 125: 8}
FEATURES = ["profiles", "profile-ext", "host-led", "led-idle", "indicators", "wheel-log",
            "wheel-config", "sensor", "input", "sensor-init", "events", "xy-cpi", "macros", "screen-y",
            "diagnostics", "eager-debounce", "bootloader-info", "led-phase"]
LEN = {ID_INFO: 7, ID_STATE: 3, ID_COMMAND: 1, ID_LED: 15}
PROFILE_LEN = 24
NUM_PROFILES = 3
MAX_STAGES = 5

INPUTS = ["left", "right", "middle", "back", "forward", "dpi-up", "dpi-down", "profile"]
FUNCTIONS = {
    "none": 0x00, "left": 1, "right": 2, "middle": 3, "back": 4, "forward": 5,
    "dpi-up": 0x10, "dpi-down": 0x11, "profile": 0x12, "dpi-shift": 0x13,
    "macro-record": 0x20, "macro-toggle": 0x21,
}
FUNCTION_NAMES = {v: k for k, v in FUNCTIONS.items()}
EFFECTS = {"solid": 0, "blink": 1, "breathe": 2, "spectrum": 3, "fade": 4}
EFFECT_NAMES = {v: k for k, v in EFFECTS.items()}
MACRO_STATES = ["empty", "recording", "playing", "paused"]
ID_WHEEL, WHEEL_LEN, WHEEL_PER_REPORT = 0x30, 50, 8
ID_WHEEL_CONFIG, WHEEL_CONFIG_LEN = 0x31, 4
ID_LED_IDLE, LED_IDLE_LEN = 0x21, 4
REST_STATES = ["00", "01", "10", "11"]
ID_SENSOR_INIT, SENSOR_INIT_LEN, SENSOR_CHUNK, SENSOR_MAX_BYTES = 0x40, 36, 32, 240
# sha256 of the DeathAdder V2 v1.04.01 script (94 pairs); other versions may work.
KNOWN_SENSOR_SHA256 = "74bba7638171c468b8f69fee478686bc0c87d5942a114b394a481c624b0983ce"


def drain_wheel(dev):
    """All logged wheel events: list of (t_us, state, learnt, step), dropped count."""
    events, dropped = [], 0
    while True:
        r = dev.get(ID_WHEEL, WHEEL_LEN)
        n, dropped = r[0], dropped + r[1]
        for i in range(n):
            t_us, flags, step = struct.unpack_from("<IBb", r, 2 + 6 * i)
            events.append((t_us, flags & 3, bool(flags & 0x80), step))
        if n < WHEEL_PER_REPORT:
            return events, dropped


def wheel_log(dev, out):
    drain_wheel(dev)  # discard anything from before
    print("Scroll ONE detent, then press Enter. Optionally type a note first")
    print("(e.g. 'double' or 'missed'). Ctrl-D or 'q' to finish.")
    print("State is A B (raw contacts); '*' marks positions the decoder has learnt")
    print("as a shifted detent. Steps are sent after 0.75 ms of debouncing.\n")
    with open(out, "w") as f:
        f.write("detent,note,t_us,dt_us,a,b,learnt,step\n")
        n = 0
        while True:
            try:
                note = input(f"detent {n + 1}> ").strip()
            except (EOFError, KeyboardInterrupt):
                print()
                break
            if note == "q":
                break
            events, dropped = drain_wheel(dev)
            n += 1
            if dropped:
                print(f"  ({dropped} events dropped: log was full)")
            if not events:
                print("  no encoder change")
            prev = events[0][0] if events else 0
            for t_us, state, learnt, step in events:
                dt = (t_us - prev) & 0xFFFFFFFF
                prev = t_us
                a, b = state >> 1, state & 1
                mark = "*" if learnt else " "
                fired = f"  step {step:+d}" if step else ""
                print(f"  +{dt / 1000:8.3f} ms  {a} {b}{mark}{fired}")
                f.write(f"{n},{note},{t_us},{dt},{a},{b},{int(learnt)},{step}\n")
            steps = sum(e[3] for e in events)
            print(f"  {len(events)} events, wheel steps sent: {steps:+d}" + (f"  [{note}]" if note else ""))
            f.flush()
    print(f"saved {out}")


def _ioc(nr, size):
    return (3 << 30) | (size << 16) | (ord("H") << 8) | nr


def find_device(quiet=False, page=VENDOR_PAGE):
    for node in sorted(glob.glob("/sys/class/hidraw/hidraw*")):
        try:
            with open(os.path.join(node, "device/uevent")) as f:
                uevent = f.read()
            with open(os.path.join(node, "device/report_descriptor"), "rb") as f:
                desc = f.read()
        except OSError:
            continue
        if f"HID_ID=0003:{VID:08X}:{PID:08X}" in uevent and desc.startswith(page):
            return "/dev/" + os.path.basename(node)
    if quiet:
        raise LookupError("control interface not found")
    sys.exit("control interface not found (is the open firmware running?)")


class Device:
    def __init__(self, path):
        try:
            self.fd = os.open(path, os.O_RDWR)
        except PermissionError:
            sys.exit(f"no permission for {path}: add a udev rule (docs/host-protocol.md)")

    def get(self, rid, length):
        buf = bytearray([rid]) + bytearray(length)
        n = fcntl.ioctl(self.fd, _ioc(0x07, len(buf)), buf)
        if n != len(buf):
            sys.exit(f"short read of report {rid:#x}")
        return bytes(buf[1:])

    def set(self, rid, body):
        buf = bytearray([rid]) + bytearray(body)
        try:
            fcntl.ioctl(self.fd, _ioc(0x06, len(buf)), buf)
        except OSError as e:
            sys.exit(f"device rejected report {rid:#x}: {e}")


def colour(s):
    s = s.lstrip("#")
    if len(s) != 6:
        raise argparse.ArgumentTypeError("colour must be RRGGBB")
    return bytes.fromhex(s)


def profile_index(s):
    n = int(s)
    if not 1 <= n <= NUM_PROFILES:
        raise argparse.ArgumentTypeError(f"profile must be 1..{NUM_PROFILES}")
    return n - 1


def show_profile(i, p, active, ext=None):
    count, stage = p[4], p[5]
    cpi = struct.unpack("<5H", p[6:16])[:count]
    cpi_y = struct.unpack("<5H", ext[15:25])[:count] if ext else [0] * count
    def fmt(x, y):
        return str(x) if y == 0 else f"{x}x{y}"
    stages = ", ".join(f"[{fmt(c, y)}]" if n == stage else fmt(c, y)
                       for n, (c, y) in enumerate(zip(cpi, cpi_y)))
    mark = " (active)" if active else ""
    print(f"profile {i + 1}{mark}: colour {p[0:3].hex()} brightness {p[3]}")
    print(f"  cpi: {stages}")
    buttons = (f"{INPUTS[n]}={FUNCTION_NAMES.get(code, hex(code))}" for n, code in enumerate(p[16:24]))
    print("  buttons: " + " ".join(buttons))
    if ext:
        zones = " ".join(ext[1 + 3 * z:4 + 3 * z].hex() for z in range(3)) if ext[0] & 1 else "profile colour"
        effect = EFFECT_NAMES.get(ext[10], hex(ext[10]))
        period = struct.unpack_from("<H", ext, 11)[0]
        shift = struct.unpack_from("<H", ext, 13)[0]
        phase = ""
        if len(ext) > 25 and any(ext[25:28]) and ext[10]:
            phase = ", phase " + "/".join(str(round(b * 360 / 256)) for b in ext[25:28]) + " degrees"
        print(f"  lighting: {zones}, {effect}" + (f" {period} ms" if ext[10] else "") + phase
              + f"; dpi shift {shift}")


def show_indicators(r):
    dpi, ms, blink = r[0], struct.unpack_from("<H", r, 1)[0], r[3]
    print(f"indicators: dpi {'on, ' + str(ms) + ' ms' if dpi else 'off'}, profile blink {'on' if blink else 'off'}")


def show_sensor_cfg(r):
    flags, rot = r[0], struct.unpack_from("<h", r, 1)[0]
    names = [n for b, n in [(1, "swap-xy"), (2, "invert-x"), (4, "invert-y")] if flags & b]
    yaxis = "screen vertical" if flags & 8 else "mouse forward/back"
    print(f"sensor: orientation {', '.join(names) or 'normal'}, rotation {rot} degrees, Y CPI along {yaxis}")


def protocol(dev):
    return dev.get(ID_INFO, LEN[ID_INFO])[0]


def ext_len(proto):
    """The profile extension gained the LED phases in protocol 8."""
    return 28 if proto >= 8 else 25


def input_len(dev):
    """Report 0x33 gained a flags byte in protocol 6."""
    return 5 if protocol(dev) >= 6 else 4


def show_input(r):
    rate = {v: k for k, v in RATES.items()}.get(r[0], f"{r[0]} ms")
    eager = len(r) > 4 and r[4] & 1
    mech = (f"eager (lockout {r[2]} ms after press, {r[3]} ms after release)" if eager
            else f"stable for {r[2]} ms to press, {r[3]} ms to release")
    print(f"input: {rate} Hz reports; optical buttons: lockout {r[1]} ms; "
          f"mechanical buttons: {mech}")


def builds(dev):
    """(firmware build, bootloader build) text; protocol 6 and 7."""
    text = lambda r: dev.get(r, BUILD_LEN).rstrip(b"\0").decode(errors="replace")
    proto = protocol(dev)
    fw = text(ID_BUILD) if proto >= 6 else "?"
    boot = (text(ID_BOOTLOADER) or "older, no version") if proto >= 7 else "?"
    return fw, boot


def show_diag(build, d):
    cause = ", ".join(n for b, n in enumerate(RESET_CAUSES) if d[0] >> b & 1) or "unknown"
    up = struct.unpack_from("<I", d, 4)[0]
    (s_err, s_restart, l_err, l_restart, saves, save_fail, max_tick, long_ticks,
     wakeups) = struct.unpack_from("<9H", d, 8)
    flag = lambda bit: "yes" if d[1] & bit else "no"
    print(f"build {build[0]}, bootloader {build[1]}")
    print(f"up {up // 3600}h{up // 60 % 60:02}m{up % 60:02}s; last reset: {cause}; "
          f"failed starts before this run: {d[3]}")
    print(f"sensor: running {flag(1)}, product ID 0x{d[2]:02x}, {s_err} errors, {s_restart} restarts")
    print(f"LED driver: running {flag(2)}, {l_err} errors, {l_restart} restarts")
    print(f"settings: {saves} saves, {save_fail} failed")
    print(f"main loop: longest tick {max_tick} µs, {long_ticks} ticks over 1 ms")
    print(f"remote wakeup: allowed by host {flag(4)}, {wakeups} signalled")


def show_caps(c):
    feats = struct.unpack_from("<I", c, 1)[0]
    print(f"protocol {c[0]}; features: " + " ".join(n for b, n in enumerate(FEATURES) if feats >> b & 1))
    cmin, cmax, cstep = struct.unpack_from("<3H", c, 7)
    effects = [n for v, n in EFFECT_NAMES.items() if c[14] >> v & 1]
    rates = [str(r) for r, ms in RATES.items() if c[15] & ms]
    rot = struct.unpack_from("<H", c, 17)[0]
    print(f"profiles {c[5]}, stages {c[6]}, CPI {cmin}-{cmax} step {cstep}, LEDs {c[13]} "
          f"({', '.join(effects)}), rates {'/'.join(rates)} Hz, debounce <= {c[16]} ms, rotation +-{rot}")
    funcs = [FUNCTION_NAMES.get(f, hex(f)) for f in c[21:] if f != 0xFF]
    print(f"{c[19]} inputs (input {c[20] + 1} is always profile); functions: {' '.join(funcs)}")


def current_cpi(dev):
    """(x, y) CPI the active stage (or a held DPI shift) is using."""
    active, stage, _ = dev.get(ID_STATE, LEN[ID_STATE])
    p = dev.get(ID_PROFILE + active, PROFILE_LEN)
    x = struct.unpack_from("<H", p, 6 + 2 * stage)[0]
    if dev.get(ID_INFO, LEN[ID_INFO])[0] < 5:
        return x, x
    e = dev.get(ID_PROFILE_EXT + active, 25)  # Y CPI only
    if dev.get(ID_EVENT, EVENT_LEN)[4]:
        shift = struct.unpack_from("<H", e, 13)[0]
        return shift, shift
    y = struct.unpack_from("<H", e, 15 + 2 * stage)[0]
    return x, y or x


def motion(dev):
    path = find_device(page=MOUSE_PAGE)
    try:
        fd = os.open(path, os.O_RDONLY)
    except PermissionError:
        sys.exit(f"no permission for {path}: add the udev rule (docs/host-protocol.md)")
    cx, cy = current_cpi(dev)
    sensor = dev.get(ID_SENSOR, SENSOR_LEN) if dev.get(ID_INFO, LEN[ID_INFO])[0] >= 5 else bytes(3)
    rot = struct.unpack_from("<h", sensor, 1)[0]
    print(f"CPI x {cx}, y {cy}" + (f"  (rotation {rot} degrees mixes the axes: set it to 0 to measure)" if rot else ""))
    print("Move the mouse a known distance along a ruler (e.g. 100 mm straight towards")
    print("you), then compare. Enter = print and reset, Ctrl-C = quit.")
    print("The pointer moves too; the desktop's pointer speed does not affect the counts.\n")
    x = y = 0
    inputs = [fd, sys.stdin]
    def show(end):
        mx, my = x * 25.4 / cx, y * 25.4 / cy
        print(f"\r  x {x:+7d} counts = {mx:+8.1f} mm    y {y:+7d} counts = {my:+8.1f} mm   ", end=end, flush=True)
    try:
        while True:
            r, _, _ = select.select(inputs, [], [], 0.2)
            if sys.stdin in r:
                if not sys.stdin.readline():
                    inputs.remove(sys.stdin)  # no terminal: just keep counting
                    continue
                show("\n")
                x = y = 0
            if fd in r:
                rep = os.read(fd, 64)
                if len(rep) == MOUSE_REPORT_LEN:
                    dx, dy = struct.unpack_from("<hh", rep, 1)
                    x, y = x + dx, y + dy
                    show("")
    except KeyboardInterrupt:
        show("\n")
    finally:
        os.close(fd)


def watch(dev):
    print("waiting for events (Ctrl-C to stop)")
    try:
        while True:
            r = os.read(dev.fd, 64)
            if not r or r[0] != ID_EVENT:
                continue
            flags, active, stage, macro, shift = r[1:6]
            why = "+".join(n for b, n in [(1, "state"), (2, "settings")] if flags & b)
            print(f"{time.strftime('%H:%M:%S')} {why}: profile {active + 1}, stage {stage + 1}, "
                  f"macro {MACRO_STATES[macro]}, dpi shift {'held' if shift else 'off'}", flush=True)
    except KeyboardInterrupt:
        print()


def show_wheel(w):
    per, detents, rest, invert = w
    learn = f"{detents} detents per turn" if detents else "detents per turn unknown (no learning)"
    print(f"wheel: {per} transitions per detent, {learn}, rests at {REST_STATES[rest]}"
          f"{' and ' + REST_STATES[3 - rest] if per == 2 else ''}, direction {'inverted' if invert else 'normal'}")


def show_idle(r):
    timeout, wake_mm, brightness = struct.unpack("<HBB", r)
    if not timeout:
        print("led idle: off (LEDs never fade)")
        return
    level = "off" if brightness == 0 else f"brightness {brightness}/255"
    print(f"led idle: after {timeout} s fade to {level}; wake on buttons, wheel, host LED writes "
          f"or {'any motion' if wake_mm == 0 else f'{wake_mm} mm of motion'}")


def sensor_status(dev):
    r = dev.get(ID_SENSOR_INIT, SENSOR_INIT_LEN)
    stored, pairs, crc, running = r[0], r[1], struct.unpack_from("<I", r, 2)[0], r[6]
    return (pairs, crc) if stored else None, bool(running)


def show_sensor(dev):
    stored, running = sensor_status(dev)
    if stored:
        state = "sensor running" if running else "SENSOR NOT RUNNING (power-up failed)"
        print(f"sensor init: {stored[0]} register writes stored (crc32 {stored[1]:08x}), {state}")
    else:
        print("sensor init: none stored - no pointer motion until you run `just sensor-init`")


def reopen(timeout=8.0):
    """Wait for the mouse to come back after a restart."""
    deadline = time.time() + timeout
    time.sleep(0.5)
    while time.time() < deadline:
        try:
            return Device(find_device(quiet=True))
        except (OSError, LookupError):
            time.sleep(0.25)
    sys.exit("the mouse did not come back after restarting")


def sensor_init(dev, args):
    if args.action == "status":
        show_sensor(dev)
        return
    if args.action == "erase":
        body = bytearray(SENSOR_INIT_LEN)
        body[0] = 3
        dev.set(ID_SENSOR_INIT, body)
        print("erased; the mouse restarts without its sensor")
        show_sensor(reopen())
        return
    if not args.file:
        sys.exit("give the script file: sensor-init write FILE")
    data = open(args.file, "rb").read()
    if not data or len(data) % 2 or len(data) > SENSOR_MAX_BYTES:
        sys.exit(f"{args.file}: expected 2..{SENSOR_MAX_BYTES} bytes of (register, value) pairs, got {len(data)}")
    pairs = [data[i:i + 2] for i in range(0, len(data), 2)]
    mark = next((i for i, p in enumerate(pairs) if p[0] == 0xFF), len(pairs))
    after = len(pairs) - mark - 1
    if mark < len(pairs) and (pairs[mark][1] > after or any(p[0] == 0xFF for p in pairs[mark + 1:])):
        sys.exit(f"{args.file}: malformed after-poll marker")
    # The known hash covers the writes before the init-status poll.
    digest = hashlib.sha256(b"".join(pairs[:mark])).hexdigest()
    what = (f"{mark} register writes" + (f" + {after} after the init-status poll" if after >= 0 and mark < len(pairs)
                                          else " (no after-poll writes: re-extract with the current extractor)"))
    if digest == KNOWN_SENSOR_SHA256:
        print(f"{args.file}: {what} (DeathAdder V2 v1.04.01 script)")
    else:
        print(f"{args.file}: {what}, sha256 {digest} (not the known v1.04.01 script; using it anyway)")
    stored, _ = sensor_status(dev)
    if stored == (len(data) // 2, zlib.crc32(data)) and not args.force:
        print("already stored")
        show_sensor(dev)
        return
    for off in range(0, len(data), SENSOR_CHUNK):
        chunk = data[off:off + SENSOR_CHUNK]
        body = bytearray(SENSOR_INIT_LEN)
        body[0:3] = bytes([1, off, len(chunk)])
        body[4:4 + len(chunk)] = chunk
        dev.set(ID_SENSOR_INIT, body)
    body = bytearray(SENSOR_INIT_LEN)
    body[0:2] = bytes([2, len(data) // 2])
    dev.set(ID_SENSOR_INIT, body)
    print("stored; the mouse restarts to power the sensor up with it")
    dev = reopen()
    stored, running = sensor_status(dev)
    if stored != (len(data) // 2, zlib.crc32(data)):
        sys.exit("verification failed: the stored script does not match the file")
    show_sensor(dev)
    if not running:
        sys.exit(1)


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--device", help="hidraw node (default: auto-detect)")
    sub = ap.add_subparsers(dest="cmd", required=True)
    sub.add_parser("info", help="firmware, state and all profiles")
    sp = sub.add_parser("select", help="switch the active profile")
    sp.add_argument("profile", type=profile_index)
    sp.add_argument("--stage", type=int, help="DPI stage (1-based)")
    sp = sub.add_parser("profile", help="show or change a profile")
    sp.add_argument("profile", type=profile_index)
    sp.add_argument("--colour", type=colour)
    sp.add_argument("--brightness", type=int)
    sp.add_argument("--cpi", help="comma-separated stages, e.g. 800,1600,3200")
    sp.add_argument("--stage", type=int, help="current DPI stage (1-based)")
    sp.add_argument("--button", action="append", default=[], metavar="INPUT=FUNCTION",
                    help=f"inputs: {', '.join(INPUTS)}; functions: {', '.join(FUNCTIONS)}")
    sp.add_argument("--y-cpi", help="comma-separated Y CPI per stage, 0 = same as X")
    sp.add_argument("--shift-cpi", type=int, help="CPI while a dpi-shift button is held")
    sp.add_argument("--zones", nargs="+", metavar="RRGGBB",
                    help="three colours (bottom logo wheel) instead of the profile colour, or 'off'")
    sp.add_argument("--effect", choices=EFFECTS, help="lighting effect")
    sp.add_argument("--period", type=int, help="effect period in ms (>= 100)")
    sp.add_argument("--phase", nargs=3, type=float, metavar="DEG",
                    help="how far each LED (bottom logo wheel) runs behind in the effect, in degrees of its period")
    sp = sub.add_parser("led", help="set the LEDs from the host, or release them")
    sp.add_argument("colours", nargs="+", help="'release', one RRGGBB for all, or three (bottom logo wheel)")
    sp.add_argument("--effect", choices=EFFECTS, default="solid")
    sp.add_argument("--period", type=int, default=1000, help="effect period in ms")
    sp.add_argument("--timeout", type=int, default=0, help="seconds until the firmware takes over again (0 = never)")
    sp.add_argument("--brightness", type=int, default=64)
    for name, help_ in [("save", "write settings to flash now"),
                        ("reload", "discard unsaved changes"),
                        ("defaults", "restore default settings")]:
        sub.add_parser(name, help=help_)
    sp = sub.add_parser("wheel", help="show or change the scroll wheel encoder settings")
    sp.add_argument("--per-detent", type=int, choices=[2, 4], help="quadrature transitions per detent")
    sp.add_argument("--detents", type=int, help="detents per turn (0 = unknown: no learning of shifted detents)")
    sp.add_argument("--rest", choices=REST_STATES, help="encoder state (A B) the wheel rests in")
    sp.add_argument("--invert", choices=["yes", "no"], help="reverse the scroll direction")
    sp = sub.add_parser("idle", help="show or change the LED idle timeout")
    sp.add_argument("--timeout", type=int, help="seconds without activity before the LEDs fade (0 = never, the default; max 65535)")
    sp.add_argument("--wake", type=int, help="mm of mouse movement that wakes the LEDs (0 = any motion; default 5)")
    sp.add_argument("--brightness", type=int,
                    help="idle brightness 0-255, scaling the normal LED output (0 = off; default 10)")
    sp = sub.add_parser("indicators", help="show or change the DPI indicator and profile blink")
    sp.add_argument("--dpi", choices=["on", "off"], help="show the DPI stage on the wheel LED")
    sp.add_argument("--dpi-ms", type=int, help="how long the DPI stage shows (ms)")
    sp.add_argument("--profile-blink", choices=["on", "off"], help="blink the colour on a profile switch")
    sp = sub.add_parser("sensor", help="show or change the sensor orientation and rotation")
    sp.add_argument("--swap-xy", choices=["yes", "no"])
    sp.add_argument("--invert-x", choices=["yes", "no"])
    sp.add_argument("--invert-y", choices=["yes", "no"])
    sp.add_argument("--rotate", type=int, help="degrees, -180..180; positive turns pointer motion clockwise")
    sp.add_argument("--y-axis", choices=["mouse", "screen"],
                    help="separate Y CPI along the mouse's forward/back axis (default) or the screen's vertical")
    sp = sub.add_parser("input", help="show or change the report rate and button debounce")
    sp.add_argument("--rate", type=int, choices=sorted(RATES), help="report rate in Hz")
    sp.add_argument("--lockout", type=int, help="left/right (optical) lockout ms, 0-30")
    sp.add_argument("--press", type=int, help="other buttons: press debounce ms, 1-30")
    sp.add_argument("--release", type=int, help="other buttons: release debounce ms, 1-30")
    sp.add_argument("--mechanical", choices=["stable", "eager"],
                    help="other buttons: report once stable (default), or at once then lock out "
                         "for the press/release time (faster, but a noise spike counts as a click)")
    sp = sub.add_parser("diag", help="show the firmware build, health and error counters")
    sp.add_argument("--clear", action="store_true", help="zero the counters first")
    sub.add_parser("caps", help="show the capabilities report")
    sub.add_parser("watch", help="print change notifications from the mouse")
    sub.add_parser("motion", help="add up pointer counts, in mm at the current CPI, to check X/Y sensitivity")
    sp = sub.add_parser("sensor-init", help="store, check or erase the sensor power-up script")
    sp.add_argument("action", choices=["status", "write", "erase"])
    sp.add_argument("file", nargs="?", help="script file for write (from `just backup` or the extractor)")
    sp.add_argument("--force", action="store_true", help="write even if the same script is stored")
    sp = sub.add_parser("wheel-log", help="capture scroll encoder changes, one detent at a time")
    sp.add_argument("--out", default=time.strftime("wheel-log-%Y%m%d-%H%M%S.csv"), help="CSV file to write")
    args = ap.parse_args()

    dev = Device(args.device or find_device())

    if args.cmd == "info":
        info = dev.get(ID_INFO, LEN[ID_INFO])
        active, stage, macro = dev.get(ID_STATE, LEN[ID_STATE])
        fw, boot = builds(dev)
        build = f" ({fw}; bootloader {boot})" if info[0] >= 6 else ""
        print(f"firmware {info[4]}.{info[5]}.{info[6]}{build}, protocol {info[0]}, macro {MACRO_STATES[macro]}")
        for i in range(info[1]):
            ext = dev.get(ID_PROFILE_EXT + i, ext_len(info[0])) if info[0] >= 5 else None
            show_profile(i, dev.get(ID_PROFILE + i, PROFILE_LEN), i == active, ext)
        if info[0] >= 2:
            show_wheel(dev.get(ID_WHEEL_CONFIG, WHEEL_CONFIG_LEN))
        if info[0] >= 4:
            show_idle(dev.get(ID_LED_IDLE, LED_IDLE_LEN))
        if info[0] >= 5:
            show_indicators(dev.get(ID_INDICATORS, INDICATORS_LEN))
            show_sensor_cfg(dev.get(ID_SENSOR, SENSOR_LEN))
            show_input(dev.get(ID_INPUT, 5 if info[0] >= 6 else 4))
        if info[0] >= 3:
            show_sensor(dev)
    elif args.cmd == "select":
        stage = 0xFF if args.stage is None else args.stage - 1
        dev.set(ID_STATE, [args.profile, stage, 0])
    elif args.cmd == "profile":
        p = bytearray(dev.get(ID_PROFILE + args.profile, PROFILE_LEN))
        changed = False
        if args.colour:
            p[0:3] = args.colour
            changed = True
        if args.brightness is not None:
            p[3] = args.brightness
            changed = True
        if args.cpi:
            cpi = [int(c) for c in args.cpi.split(",")]
            if not 1 <= len(cpi) <= MAX_STAGES:
                sys.exit(f"1..{MAX_STAGES} CPI stages")
            p[4] = len(cpi)
            p[5] = min(p[5], len(cpi) - 1)
            p[6:16] = struct.pack("<5H", *(cpi + [cpi[-1]] * (MAX_STAGES - len(cpi))))
            changed = True
        if args.stage is not None:
            p[5] = args.stage - 1
            changed = True
        for b in args.button:
            name, _, func = b.partition("=")
            if name not in INPUTS or func not in FUNCTIONS:
                sys.exit(f"bad --button {b!r}")
            p[16 + INPUTS.index(name)] = FUNCTIONS[func]
            changed = True
        if changed:
            dev.set(ID_PROFILE + args.profile, p)
        wants_ext = any(v is not None for v in
                        (args.y_cpi, args.shift_cpi, args.zones, args.effect, args.period, args.phase))
        proto = protocol(dev)
        new_fw = proto >= 5
        if wants_ext and not new_fw:
            sys.exit("lighting, dpi shift and Y CPI need firmware with protocol 5")
        if (args.phase or args.effect == "fade") and proto < 8:
            sys.exit("--phase and the fade effect need firmware with protocol 8")
        if new_fw:
            e = bytearray(dev.get(ID_PROFILE_EXT + args.profile, ext_len(proto)))
            if args.zones == ["off"]:
                e[0] = 0
            elif args.zones:
                if len(args.zones) != 3:
                    sys.exit("give three --zones colours (bottom logo wheel) or 'off'")
                e[0] = 1
                e[1:10] = b"".join(colour(z) for z in args.zones)
            if args.effect:
                e[10] = EFFECTS[args.effect]
            if args.period is not None:
                e[11:13] = struct.pack("<H", args.period)
            if args.shift_cpi is not None:
                e[13:15] = struct.pack("<H", args.shift_cpi)
            if args.y_cpi:
                ys = [int(c) for c in args.y_cpi.split(",")]
                if len(ys) > MAX_STAGES:
                    sys.exit(f"at most {MAX_STAGES} Y CPI values")
                e[15:25] = struct.pack("<5H", *(ys + [0] * (MAX_STAGES - len(ys))))
            if args.phase:
                e[25:28] = bytes(round(d % 360 * 256 / 360) % 256 for d in args.phase)
            if wants_ext:
                dev.set(ID_PROFILE_EXT + args.profile, e)
        active = dev.get(ID_STATE, LEN[ID_STATE])[0]
        ext = dev.get(ID_PROFILE_EXT + args.profile, ext_len(proto)) if new_fw else None
        show_profile(args.profile, dev.get(ID_PROFILE + args.profile, PROFILE_LEN), args.profile == active, ext)
    elif args.cmd == "led":
        if args.colours == ["release"]:
            dev.set(ID_LED, bytes(LEN[ID_LED]))
            return
        cols = [colour(c) for c in args.colours]
        if len(cols) == 1:
            cols *= 3
        if len(cols) != 3:
            sys.exit("give one colour or three (bottom logo wheel)")
        body = bytes([1, EFFECTS[args.effect]]) + struct.pack("<H", args.period)
        body += bytes([args.timeout, args.brightness]) + b"".join(cols)
        dev.set(ID_LED, body)
    elif args.cmd == "wheel":
        w = bytearray(dev.get(ID_WHEEL_CONFIG, WHEEL_CONFIG_LEN))
        new = bytearray(w)
        if args.per_detent is not None:
            new[0] = args.per_detent
        if args.detents is not None:
            new[1] = args.detents
        if args.rest is not None:
            new[2] = REST_STATES.index(args.rest)
        if args.invert is not None:
            new[3] = int(args.invert == "yes")
        if new != w:
            if new[1] * new[0] > 240:
                sys.exit("detents x transitions per detent must be at most 240")
            dev.set(ID_WHEEL_CONFIG, new)
            print("changed (saved to flash after 2 s)")
        show_wheel(dev.get(ID_WHEEL_CONFIG, WHEEL_CONFIG_LEN))
    elif args.cmd == "idle":
        if dev.get(ID_INFO, LEN[ID_INFO])[0] < 4:
            sys.exit("the firmware is too old for the LED idle timeout (protocol 4)")
        r = dev.get(ID_LED_IDLE, LED_IDLE_LEN)
        timeout, wake_mm, brightness = struct.unpack("<HBB", r)
        for name, val, top in [("timeout", args.timeout, 65535), ("wake", args.wake, 255),
                               ("brightness", args.brightness, 255)]:
            if val is not None and not 0 <= val <= top:
                sys.exit(f"--{name} must be 0..{top}")
        new = struct.pack("<HBB",
                          timeout if args.timeout is None else args.timeout,
                          wake_mm if args.wake is None else args.wake,
                          brightness if args.brightness is None else args.brightness)
        if new != r:
            dev.set(ID_LED_IDLE, new)
            print("changed (saved to flash after 2 s)")
        show_idle(dev.get(ID_LED_IDLE, LED_IDLE_LEN))
    elif args.cmd == "motion":
        motion(dev)
    elif args.cmd == "diag":
        if protocol(dev) < 6:
            sys.exit("diag needs firmware with protocol 6")
        if args.clear:
            dev.set(ID_DIAG, bytes(DIAG_LEN))
        show_diag(builds(dev), dev.get(ID_DIAG, DIAG_LEN))
    elif args.cmd in ("indicators", "sensor", "input", "caps", "watch"):
        if dev.get(ID_INFO, LEN[ID_INFO])[0] < 5:
            sys.exit(f"{args.cmd} needs firmware with protocol 5")
        if args.cmd == "caps":
            show_caps(dev.get(ID_CAPS, CAPS_LEN))
        elif args.cmd == "watch":
            watch(dev)
        elif args.cmd == "indicators":
            r = bytearray(dev.get(ID_INDICATORS, INDICATORS_LEN))
            new = bytearray(r)
            if args.dpi:
                new[0] = int(args.dpi == "on")
            if args.dpi_ms is not None:
                new[1:3] = struct.pack("<H", args.dpi_ms)
            if args.profile_blink:
                new[3] = int(args.profile_blink == "on")
            if new != r:
                dev.set(ID_INDICATORS, new)
            show_indicators(dev.get(ID_INDICATORS, INDICATORS_LEN))
        elif args.cmd == "sensor":
            r = bytearray(dev.get(ID_SENSOR, SENSOR_LEN))
            new = bytearray(r)
            for bit, val in [(1, args.swap_xy), (2, args.invert_x), (4, args.invert_y),
                             (8, {"screen": "yes", "mouse": "no"}.get(args.y_axis))]:
                if val:
                    new[0] = new[0] | bit if val == "yes" else new[0] & ~bit
            if args.rotate is not None:
                new[1:3] = struct.pack("<h", args.rotate)
            if new != r:
                dev.set(ID_SENSOR, new)
            show_sensor_cfg(dev.get(ID_SENSOR, SENSOR_LEN))
        else:
            n = input_len(dev)
            r = bytearray(dev.get(ID_INPUT, n))
            new = bytearray(r)
            if args.rate:
                new[0] = RATES[args.rate]
            for i, val in [(1, args.lockout), (2, args.press), (3, args.release)]:
                if val is not None:
                    new[i] = val
            if args.mechanical:
                if n < 5:
                    sys.exit("--mechanical needs firmware with protocol 6")
                new[4] = new[4] | 1 if args.mechanical == "eager" else new[4] & ~1
            if new != r:
                dev.set(ID_INPUT, new)
            show_input(dev.get(ID_INPUT, n))
    elif args.cmd == "sensor-init":
        sensor_init(dev, args)
    elif args.cmd == "wheel-log":
        wheel_log(dev, args.out)
    else:
        dev.set(ID_COMMAND, [{"save": 1, "reload": 2, "defaults": 3}[args.cmd]])


if __name__ == "__main__":
    main()
