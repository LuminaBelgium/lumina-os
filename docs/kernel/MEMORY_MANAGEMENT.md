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

## Process address spaces
Each process has its own PML4. The first entry is the kernel map, shared and without user access; the second holds the process's 2 MiB window at `0x80_0000_0000`: one code page (read, execute), one stack page (read, write) with unmapped pages around it. Six frames per process, returned when the process is destroyed. The kernel reads user memory only through `copy_from_user`, which checks the window and walks the tables.

## Limitations
- Process layout is fixed (one code page, one stack page); no memory system calls, no demand paging.
- RAM above 4 GiB is ignored.
- Boot-services and ACPI memory is not reclaimed.
- The kernel must fit in one 2 MiB block; the loader's `BootInfo` and memory map stay below 4 GiB.
- The heap does not grow. No SMAP/SMEP/UMIP, no KASLR, no Spectre/Meltdown mitigations.
