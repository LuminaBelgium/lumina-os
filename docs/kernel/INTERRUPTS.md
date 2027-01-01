# Interrupts and exceptions (x86_64)

| Vectors | Source | Behaviour |
|---|---|---|
| 3 | breakpoint | logged, resumes (used as the IDT boot check) |
| 8 | double fault | logged on its own stack (TSS IST1), halts |
| 0-31, others | CPU exceptions | vector, error code, RIP and CR2 logged, halts |
| 32 | PIT timer, 100 Hz | counts a tick |
| 39, 47 | spurious PIC lines | ignored (47 acknowledges the cascade) |

The legacy 8259 PIC and 8254 PIT drive the timer; every other line is masked. The local APIC is disabled.

Interrupts are enabled only while waiting for ticks (`timer::wait`). Handlers must not allocate: the heap lock is not interrupt-safe.

Limitations: single processor, no APIC/IOAPIC, no atomics-based locking beyond the tick counter, not tested on hardware. Moving to the APIC is required before SMP. AArch64 (GIC) and RISC-V (PLIC/CLINT) need their own implementations.
