# Boot process (x86_64, UEFI)

## Steps
1. OVMF (or the machine firmware) starts `\EFI\BOOT\BOOTX64.EFI` (`boot/uefi`).
2. The loader prints firmware information and reads the memory map.
3. It reads `\lumina\kernel.elf`, validates it (`kernel/core/src/elf.rs`) and copies its segments to their linked physical address (2 MiB).
4. It allocates `BootInfo` and the region array, then calls `ExitBootServices`.
5. It converts the final memory map and jumps to the kernel entry.
6. The kernel switches to its own 64 KiB stack, initialises COM1 (115200 8N1), checks `BootInfo`, installs its GDT, TSS and IDT, tests the IDT with `int3`, switches to its own page tables, starts the frame allocator and heap, waits for 10 timer ticks, runs the thread, user mode and IPC self-tests, runs `init`, then halts. See [MEMORY_MANAGEMENT.md](MEMORY_MANAGEMENT.md), [INTERRUPTS.md](INTERRUPTS.md) and [SCHEDULER.md](SCHEDULER.md).

A failure before step 4 prints `BOOT ERROR: ...` and returns to the firmware. A panic or fatal CPU exception after it is logged on serial and halts.

## Hand-over convention
- System V AMD64: `rdi` = physical address of `BootInfo`. The entry never returns.
- Long mode, firmware page tables still active (identity mapping). The kernel disables interrupts first.
- The kernel image, `BootInfo` and the region array lie below 4 GiB.
- `BootInfo { version: u32, memory_region_count: u32, memory_regions_address: u64, framebuffer: FramebufferInfo, init_address: u64, init_length: u64, service_address: u64, service_length: u64, display_address: u64, display_length: u64 }`, `repr(C)`, version 4. See [GRAPHICS.md](GRAPHICS.md) and [USERSPACE.md](USERSPACE.md).
- `MemoryRegion { start: u64, length: u64 (bytes), kind: u32, reserved: u32 }`; kinds are in `lumina_kernel_core::memory_kind`.
- `BOOT_SERVICES` regions hold the page tables active at entry.

## Limitations
- Tested in QEMU with OVMF only, never on physical hardware.
- Fixed load address: the loader fails if the firmware already uses that range.
- Bootstrap processor only.
- No signature verification, no Secure Boot.
- `BootInfo` does not yet carry the ACPI RSDP.
