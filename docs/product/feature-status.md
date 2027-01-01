# Feature status

This page distinguishes design goals from implemented capabilities.

| Area | Direction | Current status |
|---|---|---|
| Boot | UEFI, x86_64 first | Implemented and tested in QEMU/OVMF only |
| Kernel | Hybrid microkernel | Boots, serial log, exceptions, timer interrupt |
| ARM64 | Planned architecture target | Not implemented |
| RISC-V | Long-term architecture target | Not implemented |
| Memory | Protected address spaces | Frame allocator, kernel W^X paging and heap; isolated process address spaces with a fixed layout |
| User mode | System calls | Ring 3 test processes and ABI v1; no program loader yet |
| Scheduling | Preemptive | Kernel threads, priority round-robin, sleep; QEMU only, single processor |
| IPC | Typed, capability-mediated communication | Untyped messages over kernel-granted capabilities, tested in QEMU; no transfer or shared memory |
| Drivers | Prefer isolated user-space drivers | Design stage |
| Storage | Existing formats first, native LuminaFS later | Design stage |
| Networking | IPv4/IPv6, Ethernet and Wi-Fi | Design stage |
| Desktop | Native Lumina user experience | Design stage |
| Applications | Package manager and application catalog | Design stage |
| Compatibility | Linux/Windows application compatibility | Long-term research |
| Updates | Signed updates and rollback | Design stage |
| Cloud | Optional account and encrypted sync | Product concept only |

A feature may be called implemented only when code exists, tests cover its behavior, documentation describes its limitations, and the project has evidence for any compatibility claim.
| Boot graphics | UEFI framebuffer, kernel-drawn status screen | Implemented, tested in QEMU |
| Program loading and init | Static ELF64, first user process | Implemented, tested in QEMU; spawn and wait, shared memory; no service manager |
| Display server | Owns the framebuffer, draws a static desktop with icons, real clock and free RAM | Implemented, tested in QEMU |
| Native desktop | Compositor, windows, input, shell | Planned |
