# Boot graphics

![Screen drawn by the kernel, captured in QEMU](boot-screen.png)

Status: implemented, tested in QEMU/OVMF only. This screen is shown during start-up; the [display server](../desktop/ARCHITECTURE.md) takes the framebuffer afterwards.

- The loader asks GOP for 1280x800 (else keeps the current mode) and passes `FramebufferInfo` (address, size, width, height, stride in pixels, format) in `BootInfo` v2.
- Only linear RGB/BGR modes are used. Bitmask and blit-only modes count as "no display".
- `FramebufferInfo::validate` (in `kernel/core`) checks format, geometry, size, alignment and the 4 GiB mapping limit before any access.
- Drawing (`framebuffer::Canvas`) is integer only, clipped, and unit-tested on the host.
- The kernel draws in a RAM back buffer, then copies it whole. No GPU acceleration, no vsync.
- A component shows OK only after its start-up check passed. A kernel stop paints a magenta band; details are on serial.
- Without a usable display, or below 640x600, the kernel boots on serial only.

Font: `noto-sans-mono-bitmap` (crate: MIT; glyphs: Noto Sans Mono, SIL OFL 1.1). Logo: geometry and colours of `assets/brand/lumina-symbol.svg`.

Not done: resolution changes after boot, GPU drivers, keyboard and mouse, memory above 4 GiB, real hardware.

`make screenshot` boots the image, saves `build/screen.ppm` and checks size and the top bar colour of the desktop.
