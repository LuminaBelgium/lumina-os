# ELF64 user loader and init

Status: implemented, tested in QEMU/OVMF only.

## Format
Static `ET_EXEC` x86_64. `elf::UserImage` rejects: dynamic or interpreter headers, unaligned segments, segments outside the 2 MiB user window or touching the stack and its guard pages, writable + executable segments, overlapping pages, more than 8 segments or 64 pages, out-of-file data, and an entry point outside an executable segment.

## Loading
The UEFI loader copies `\lumina\init.elf` into loader memory. The kernel validates it, then maps each segment into a new address space with its own permissions (NX unless executable). One 4 KiB stack. No relocation, no ASLR, no arguments.

## init, spawn and wait
The kernel starts only `init`, with send and receive rights on one endpoint and the spawn right. `init` starts the service from `\lumina\service.elf`, receives its message, waits for it, then starts it again.

- `SYS_SPAWN(program, handle, rights) -> pid`: needs the spawn right (children do not get it). The child receives one capability, never with more rights than the parent holds. Errors: `EPERM`, `EINVAL`, `ENOMEM` (4 unreaped children).
- `SYS_WAIT(pid) -> 0 exited | 1 faulted` (code or vector in `rdx`): own children only, once. Blocks until the child ends, then frees its memory. Error: `ECHILD`.
- Process numbers are never reused. A message carries the sender's process number.

## Shared memory
- `SYS_SHM_CREATE(pages) -> handle`: 1 to 16 zeroed pages, read and write. At most 4 regions system-wide and 4 handles per process.
- `SYS_SHM_MAP(handle) -> address`: fixed slot per handle in a window reserved from ELF segments. Never executable; writable only with the write right.
- `SYS_SHARE(endpoint, handle, rights)`: passes access in a message, never with more rights than held.
- `SYS_RECEIVE_CAP`: like receive, new handle in `r10`. A plain receive drops the access.

Frames are freed when the last handle and queued message are gone. No unmap or handle close before exit, no synchronisation primitive. The path that drops access still queued on a dead endpoint has no dedicated test.

A missing, invalid or failing `init`, or a missing service, stops the machine.

Limits: one spawnable program, no arguments, no wait-for-any, no kill, no service manager, `init` exits after its check, no filesystem or signature check. Loading runs with interrupts masked.
