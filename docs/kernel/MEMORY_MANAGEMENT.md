# Memory management (x86_64)

## Physical frames
`kernel/core/src/frames.rs` is a first-fit bitmap allocator (one bit per 4 KiB frame), unit-tested on the host. Only `USABLE` firmware regions are added; nothing below 1 MiB is handed out. It supports contiguous runs and rejects unaligned, out-of-range and double frees.

## Page tables
The kernel replaces the firmware tables with an identity map of the first 4 GiB (`kernel/arch/x86_64/src/paging.rs`).

| Range | Rights |
|---|---|
| page 0 | unmapped |
| kernel code | read, execute |
| kernel read-only data | read |
| stack guard pages (boot and threads) | unmapped |
| everything else | read, write, no-execute |

`CR0.WP` and `EFER.NXE` are set. The boot tests write to code, execute data, read address 0 and overflow the stack, and check the exact fault each produces.

## Heap
1 MiB of contiguous frames managed by `linked_list_allocator` (MIT/Apache-2.0). The lock is held with interrupts masked. Fallible allocations (`try_reserve`) report exhaustion; infallible ones panic.

## Limitations
- One address space: no per-process tables and no user/kernel separation yet.
- RAM above 4 GiB is ignored.
- Boot-services and ACPI memory is not reclaimed.
- The kernel must fit in one 2 MiB block; the loader's `BootInfo` and memory map stay below 4 GiB.
- The heap does not grow. No SMAP/SMEP, no KASLR.
