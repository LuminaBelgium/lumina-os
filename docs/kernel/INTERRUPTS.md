# Interrupts and exceptions (x86_64)

| Vectors | Source | Behaviour |
|---|---|---|
| 3 | breakpoint | logged, resumes (used as the IDT boot check) |
| 8 | double fault | logged on its own stack (TSS IST1), halts |
| 0-31, others | CPU exceptions | logged; from ring 3 the process is killed (except NMI, double fault, machine check), from the kernel the machine halts |
| 32 | PIT timer, 100 Hz | counts a tick, then reschedules |
| 128 (`0x80`) | `int` from ring 3 | system call ([SYSCALL_ABI.md](SYSCALL_ABI.md)) |
| 48 | `int` from a thread | yields the processor (sleep, exit) |
| 39, 47 | spurious PIC lines | ignored (47 acknowledges the cascade) |

The legacy 8259 PIC and 8254 PIT drive the timer; every other line is masked. The local APIC is disabled.

Threads run with interrupts enabled; the boot context enables them only while it waits. Handlers must not allocate. See [SCHEDULER.md](SCHEDULER.md) for the locking rules.

Limitations: single processor, no APIC/IOAPIC, no atomics-based locking beyond the tick counter, not tested on hardware. Moving to the APIC is required before SMP. AArch64 (GIC) and RISC-V (PLIC/CLINT) need their own implementations.
