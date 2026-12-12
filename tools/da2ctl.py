#!/usr/bin/env python3
"""Configure Grim Snek (DeathAdder V2 open firmware) over its control HID interface.

Linux only (hidraw). Standard library only. Protocol: docs/host-protocol.md.

Examples:
  da2ctl.py info
  da2ctl.py select 2                       # switch to profile 2 (1-based)
  da2ctl.py profile 1 --colour 00ff80 --brightness 40 --cpi 800,1600,3200
  da2ctl.py profile 3 --button back=macro-record --button forward=macro-toggle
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
import glob
import os
import struct
import sys
import time
import hashlib
import zlib

VID, PID = 0x1209, 0x0001
VENDOR_PAGE = bytes([0x06, 0x00, 0xFF])

ID_INFO, ID_STATE, ID_COMMAND, ID_PROFILE, ID_LED = 0x01, 0x02, 0x03, 0x10, 0x20
LEN = {ID_INFO: 7, ID_STATE: 3, ID_COMMAND: 1, ID_LED: 15}
PROFILE_LEN = 24
NUM_PROFILES = 3
MAX_STAGES = 5

INPUTS = ["left", "right", "middle", "back", "forward", "dpi-up", "dpi-down", "profile"]
FUNCTIONS = {
    "none": 0x00, "left": 1, "right": 2, "middle": 3, "back": 4, "forward": 5,
    "dpi-up": 0x10, "dpi-down": 0x11, "profile": 0x12,
    "macro-record": 0x20, "macro-toggle": 0x21,
}
FUNCTION_NAMES = {v: k for k, v in FUNCTIONS.items()}
EFFECTS = {"solid": 0, "blink": 1, "breathe": 2}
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


def find_device(quiet=False):
    for node in sorted(glob.glob("/sys/class/hidraw/hidraw*")):
        try:
            with open(os.path.join(node, "device/uevent")) as f:
                uevent = f.read()
            with open(os.path.join(node, "device/report_descriptor"), "rb") as f:
                desc = f.read()
        except OSError:
            continue
        if f"HID_ID=0003:{VID:08X}:{PID:08X}" in uevent and desc.startswith(VENDOR_PAGE):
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


def show_profile(i, p, active):
    count, stage = p[4], p[5]
    cpi = struct.unpack("<5H", p[6:16])[:count]
    stages = ", ".join(f"[{c}]" if n == stage else str(c) for n, c in enumerate(cpi))
    mark = " (active)" if active else ""
    print(f"profile {i + 1}{mark}: colour {p[0:3].hex()} brightness {p[3]}")
    print(f"  cpi: {stages}")
    buttons = (f"{INPUTS[n]}={FUNCTION_NAMES.get(code, hex(code))}" for n, code in enumerate(p[16:24]))
    print("  buttons: " + " ".join(buttons))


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
    digest = hashlib.sha256(data).hexdigest()
    if digest == KNOWN_SENSOR_SHA256:
        print(f"{args.file}: {len(data) // 2} register writes (DeathAdder V2 v1.04.01 script)")
    else:
        print(f"{args.file}: {len(data) // 2} register writes, sha256 {digest} "
              "(not the known v1.04.01 script; using it anyway)")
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
        print(f"firmware {info[4]}.{info[5]}.{info[6]}, protocol {info[0]}, macro {MACRO_STATES[macro]}")
        for i in range(info[1]):
            show_profile(i, dev.get(ID_PROFILE + i, PROFILE_LEN), i == active)
        if info[0] >= 2:
            show_wheel(dev.get(ID_WHEEL_CONFIG, WHEEL_CONFIG_LEN))
        if info[0] >= 4:
            show_idle(dev.get(ID_LED_IDLE, LED_IDLE_LEN))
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
        active = dev.get(ID_STATE, LEN[ID_STATE])[0]
        show_profile(args.profile, dev.get(ID_PROFILE + args.profile, PROFILE_LEN), args.profile == active)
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
    elif args.cmd == "sensor-init":
        sensor_init(dev, args)
    elif args.cmd == "wheel-log":
        wheel_log(dev, args.out)
    else:
        dev.set(ID_COMMAND, [{"save": 1, "reload": 2, "defaults": 3}[args.cmd]])


if __name__ == "__main__":
    main()
