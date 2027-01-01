# Desktop architecture

Status: a first **display server** is implemented and tested in QEMU. Everything else is planned.

![Static desktop drawn by the display server](first-desktop.png)

`display.elf` (boot program 1) calls `SYS_DISPLAY_MAP` once: the kernel maps the framebuffer and a private back buffer into it and stops drawing (except the failure band). The right is tied to boot program 1 by the kernel; it is not a transferable capability. The scene (top bar, desktop icons, menu, widgets, dock) is static: no client surfaces, no input, nothing can be opened; clock (RTC, UTC) and free RAM are read once when the display is mapped. Icons: Lucide 0.460.0 (ISC, `userspace/init/src/icons.LICENSE`), regenerated with `tools/build/icons.py`. No client surfaces, and the server exits on `quit`, leaving its last frame on screen. The web prototype and the native desktop share design tokens only.

All of it runs in user space; the kernel provides memory, IPC and interrupts.

| Service | Role | Needs first |
| --- | --- | --- |
| Display server | Owns the framebuffer | Shared memory, framebuffer capability |
| Compositor | Blends client surfaces | Display server, capability transfer |
| Window manager | Placement, snapping, workspaces | Compositor, input |
| Input service | Keyboard, mouse | User-space interrupts and port access |
| Font and theme services | Shared assets | Filesystem |
| Accessibility service | Semantic tree of windows | Toolkit protocol |

Order: ~~spawn system call~~ (done), ~~shared memory, capability transfer~~ (done), input, display server, compositor, window manager, shell (top bar, dock, menu).

Design tokens: violet `#8B20F5`, blue `#365BFF`, cyan `#00C8F0`, black `#080A12`, night `#151A2E`, white `#F5F7FF`. The brand SVG uses different stops (`#35C8FF`, `#5575FF`, `#A45BFF`); one of the two should become the reference.
