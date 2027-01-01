# Feature status

This page distinguishes design goals from implemented capabilities.

| Area | Direction | Current status |
|---|---|---|
| Boot | UEFI, x86_64 first | Implemented and tested in QEMU/OVMF only |
| Kernel | Hybrid microkernel | Boots, serial log, GDT/IDT exceptions; no memory management yet |
| ARM64 | Planned architecture target | Not implemented |
| RISC-V | Long-term architecture target | Not implemented |
| Memory and scheduling | Protected address spaces and preemption | Not implemented |
| IPC | Typed, capability-mediated communication | Design stage |
| Drivers | Prefer isolated user-space drivers | Design stage |
| Storage | Existing formats first, native LuminaFS later | Design stage |
| Networking | IPv4/IPv6, Ethernet and Wi-Fi | Design stage |
| Desktop | Native Lumina user experience | Design stage |
| Applications | Package manager and application catalog | Design stage |
| Compatibility | Linux/Windows application compatibility | Long-term research |
| Updates | Signed updates and rollback | Design stage |
| Cloud | Optional account and encrypted sync | Product concept only |

A feature may be called implemented only when code exists, tests cover its behavior, documentation describes its limitations, and the project has evidence for any compatibility claim.
