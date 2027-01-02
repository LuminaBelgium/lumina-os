#!/usr/bin/env python3
"""usage: ui-test.py IMAGE OUTDIR - boots the desktop, uses it through emulated PS/2
devices, checks what it reports on serial and saves screenshots as PNG (needs Pillow)."""
import os, pathlib, subprocess, sys, time
from PIL import Image

image, out = sys.argv[1], pathlib.Path(sys.argv[2]).resolve()
out.mkdir(parents=True, exist_ok=True)
serial = out / "serial.log"
serial.unlink(missing_ok=True)
qemu = subprocess.Popen(
    ["sh", str(pathlib.Path(__file__).with_name("qemu.sh")), image],
    env={**os.environ, "QEMU_CONSOLE": f"-serial file:{serial} -monitor stdio"},
    stdin=subprocess.PIPE, stdout=subprocess.DEVNULL, stderr=subprocess.STDOUT)
pointer = [640, 400]
passed = 0


def hmp(command, pause=0.05):
    qemu.stdin.write((command + "\n").encode())
    qemu.stdin.flush()
    time.sleep(pause)


def expect(text, timeout=30):
    global passed
    deadline = time.time() + timeout
    while text.encode() not in (serial.read_bytes() if serial.exists() else b""):
        if time.time() > deadline or qemu.poll() is not None:
            shot("failure")
            sys.exit(f"FAIL ui: never saw {text!r} (see {serial})")
        time.sleep(0.1)
    passed += 1
    print(f"PASS ui: {text}")


def shot(name):
    ppm = out / f"{name}.ppm"
    time.sleep(1.2)
    hmp(f"screendump {ppm}", 0.8)
    Image.open(ppm).save(out / f"{name}.png")
    ppm.unlink()


def move(x, y):
    while pointer != [x, y]:
        dx = max(-100, min(100, x - pointer[0]))
        dy = max(-100, min(100, y - pointer[1]))
        hmp(f"mouse_move {dx} {dy}")
        pointer[0] += dx
        pointer[1] += dy
    time.sleep(0.4)


def button(state):
    hmp(f"mouse_button {state}", 0.3)


def click(x, y):
    move(x, y)
    button(1)
    button(0)


# The desktop starts with a Belgian AZERTY layout: QEMU sends key positions.
POSITIONS = {"a": "q", "q": "a", "z": "w", "w": "z", "m": "semicolon", " ": "spc"}


def type_text(text):
    for c in text:
        key = POSITIONS.get(c, c)
        hmp(f"sendkey {'shift-' if c.isdigit() else ''}{key}", 0.15)


def key(name):
    hmp(f"sendkey {name}", 0.4)


try:
    expect("desktop: ready", 120)
    shot("01-bureau")
    key("meta_l")
    expect("ui: launcher open")
    shot("02-menu")
    type_text("term")
    shot("03-recherche")
    key("ret")
    expect("wm: open Terminal")
    type_text("help")
    key("ret")
    type_text("mem")
    key("ret")
    type_text("open notes")
    key("ret")
    expect("wm: open Notes")
    type_text("une fenêtre".replace("ê", "e"))
    shot("04-fenetres")
    # Notes opens at 328,143 (560x440): drag it by its title bar, then resize it.
    move(500, 162)
    button(1)
    move(860, 182)
    button(0)
    expect("wm: Notes at 688,163 size 560x440")
    move(688 + 554, 163 + 434)
    button(1)
    move(688 + 514, 163 + 374)
    button(0)
    expect("wm: Notes at 688,163 size 520x380")
    shot("05-deplacement")
    key("ctrl-left")
    key("alt-tab")
    key("ctrl-right")
    shot("06-ancrage")
    key("ctrl-alt-right")
    expect("wm: workspace 2")
    # Dock: the monitor is the ninth tile (launcher first).
    click(843, 761)
    expect("wm: open Moniteur")
    time.sleep(3)
    shot("07-moniteur")
    click(1280 - 163, 18)
    shot("08-controle")
    key("esc")
    key("ctrl-spc")
    type_text("reglages")
    key("esc")
    click(901, 761)
    expect("wm: open Réglages")
    shot("09-reglages")
    key("ctrl-w")
    key("ctrl-w")
    move(300, 300)
    button(2)
    button(0)
    shot("10-menu-contextuel")
    click(340, 320)
    expect("ui: wallpaper Nuit")
    click(1280 - 163, 18)
    # Last tile of the control centre.
    move(1280 - 332 + 16 + 148 + 70, 44 + 52 + 124 + 26)
    # The machine powers off on the press: there is no release to send.
    hmp("mouse_button 1")
    expect("desktop: shutdown")
    expect("Kernel initialized")
    qemu.wait(timeout=30)
    assert qemu.returncode == 33, f"QEMU exit {qemu.returncode}"
    print(f"PASS ui-test: {passed} checks, screenshots in {out}")
finally:
    qemu.kill()
