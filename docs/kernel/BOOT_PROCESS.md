# Boot process (x86_64, UEFI)

## Steps
1. OVMF (or the machine firmware) starts `\EFI\BOOT\BOOTX64.EFI` (`boot/uefi`).
2. The loader prints firmware information and reads the memory map.
3. It reads `\lumina\kernel.elf`, validates it (`kernel/core/src/elf.rs`) and copies its segments to their linked physical address (2 MiB).
4. It allocates `BootInfo` and the region array, then calls `ExitBootServices`.
5. It converts the final memory map and jumps to the kernel entry.
6. The kernel switches to its own 64 KiB stack, initialises COM1 (115200 8N1), checks `BootInfo`, installs its GDT and IDT, tests the IDT with `int3`, then halts.

A failure before step 4 prints `BOOT ERROR: ...` and returns to the firmware. A panic or fatal CPU exception after it is logged on serial and halts.

## Hand-over convention
- System V AMD64: `rdi` = physical address of `BootInfo`. The entry never returns.
- Long mode, firmware page tables still active (identity mapping). The kernel disables interrupts first.
- `BootInfo { version: u32, memory_region_count: u32, memory_regions_address: u64 }`, `repr(C)`, version 1.
- `MemoryRegion { start: u64, length: u64 (bytes), kind: u32, reserved: u32 }`; kinds are in `lumina_kernel_core::memory_kind`.
- `BOOT_SERVICES` regions hold the active page tables: do not reuse them before the kernel installs its own.

## Exceptions
Vectors 0-31 are handled. Breakpoint (3) resumes; every other one logs vector, error code, RIP and CR2, then halts. Hardware interrupts stay masked.

## Limitations
- Tested in QEMU with OVMF only, never on physical hardware.
- Fixed load address: the loader fails if the firmware already uses that range.
- No TSS/IST: a kernel stack overflow or double fault resets the machine.
- No page protection of our own (no W^X), no memory allocator.
- No APIC, timer or hardware interrupts; bootstrap processor only.
- No signature verification, no Secure Boot.
- `BootInfo` does not yet carry the ACPI RSDP or a framebuffer.
