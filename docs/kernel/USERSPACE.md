# ELF64 user loader and init

Status: implemented, tested in QEMU/OVMF only.

## Format
Static `ET_EXEC` x86_64. `elf::UserImage` rejects: dynamic or interpreter headers, unaligned segments, segments outside the 2 MiB user window or touching the stack and its guard pages, writable + executable segments, overlapping pages, more than 8 segments or 64 pages, out-of-file data, and an entry point outside an executable segment.

## Loading
The UEFI loader copies `\lumina\init.elf` into loader memory. The kernel validates it, then maps each segment into a new address space with its own permissions (NX unless executable). One 4 KiB stack. No relocation, no ASLR, no arguments.

## init
The kernel starts `init` (rdi = 0, receive capability) and a second instance as a test service (rdi = 1, send capability). The service sends one message; init checks it and exits 0. A missing, invalid or failing init stops the machine.

Limits: no spawn system call, no service manager, init exits instead of staying resident, no filesystem or signature check on `init.elf`.
