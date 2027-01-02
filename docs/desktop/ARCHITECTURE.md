# Desktop architecture

Status: an interactive desktop runs natively and is tested in QEMU (`make ui-test`).

![Windows on the native desktop, captured in QEMU](screenshots/05-deplacement.png)

| Layer | Where | Today |
| --- | --- | --- |
| Kernel | `kernel/` | Memory, processes, IPC; forwards raw PS/2 bytes (`SYS_INPUT_READ`), `SYS_STATUS` |
| Input driver | `userspace/wm/src/input.rs` | PS/2 mouse, scancodes, Belgian AZERTY and US QWERTY |
| Graphics server | `userspace/init/src/display.rs`, `desktop/gfx.rs` | Owns the framebuffer; fonts, icons, shapes, glass |
| Compositor | `desktop/shell.rs` `compose` | Wallpaper cache, widgets, windows, dock, bar, panels; full redraw on change |
| Window manager | `userspace/wm/src/lib.rs` | Focus, move, resize, snap, maximise, minimise, 3 workspaces (unit tested) |
| Shell | `desktop/shell.rs` | Top bar, dock, launcher/search, control centre, notifications, context menu |
| Applications | `desktop/apps.rs` | Terminal, Notes, Monitor, Settings, Photos (built-in wallpapers) |

**Limit: one process.** Graphics server, shell and applications are modules of `display.elf`, not isolated programs: an application bug stops the desktop.

Not functional, and saying so in their window: Files (no disk or filesystem), Browser (no network), Store (no network, disk or packages), Media (no audio). Notes and settings are lost at power off. PS/2 only: USB keyboards and mice on real hardware need a USB stack (unless the firmware emulates PS/2). Fixed to displays at least 1280 wide. The clock is UTC.

## Next, in order

1. Client surface protocol over shared memory, then one process per application.
2. Damage tracking in the compositor (today a change redraws the screen).
3. Disk driver and filesystem: Files, saved notes and settings.
4. Resolution independence, time zone, USB input.

## Shortcuts

Super or Ctrl+Space: launcher and search. Alt+Tab: next window. Ctrl+arrows: snap, maximise, restore. Ctrl+Alt+left/right: workspace (with Shift: take the window). Ctrl+W: close.

Design tokens: violet `#8B20F5`, blue `#365BFF`, cyan `#00C8F0`, black `#080A12`, night `#151A2E`, white `#F5F7FF`. Icons: Tabler 3.24.0 (MIT). Font: Inter (OFL 1.1). Regenerate with `tools/build/assets.py`.
