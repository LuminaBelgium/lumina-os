#!/usr/bin/env python3
"""usage: screenshot.py IMAGE OUT.ppm - boots IMAGE, saves the display and checks it."""
import os, pathlib, subprocess, sys, time

image, out = sys.argv[1], pathlib.Path(sys.argv[2]).resolve()
serial = out.with_suffix(".serial.log")
out.unlink(missing_ok=True)
guest = pathlib.Path(f"{serial}.guest")
# A log left by a previous run would trigger the capture before this kernel boots.
guest.unlink(missing_ok=True)
with serial.open("wb") as log:
    qemu = subprocess.Popen(
        ["sh", str(pathlib.Path(__file__).with_name("qemu.sh")), image,
         ],
        env={**os.environ, "QEMU_CONSOLE": f"-serial file:{serial}.guest -monitor stdio"},
        stdin=subprocess.PIPE, stdout=log, stderr=log)
    try:
        deadline = time.time() + 90
        while not (guest.exists() and b"Kernel initialized" in guest.read_bytes()):
            if time.time() > deadline or qemu.poll() is not None:
                sys.exit(f"FAIL screenshot: kernel did not finish (see {guest})")
            time.sleep(0.2)
        time.sleep(1)
        qemu.stdin.write(f"screendump {out}\nquit\n".encode())
        qemu.stdin.flush()
        qemu.wait(timeout=30)
    finally:
        qemu.kill()

magic, size, _, pixels = out.read_bytes().split(b"\n", 3)
width, height = map(int, size.split())
colours = {pixels[i:i + 3] for i in range(0, len(pixels), 3)}
# Top centre is untouched background: #080A12 proves format and channel order.
top = pixels[(width // 2) * 3:(width // 2) * 3 + 3]
assert magic == b"P6" and (width, height) == (1280, 800), (magic, width, height)
assert top == bytes((0x08, 0x0A, 0x12)), f"background is {top.hex()}"
assert len(colours) > 500, f"only {len(colours)} colours"
print(f"PASS screenshot {width}x{height}, background #080A12, {len(colours)} colours")
