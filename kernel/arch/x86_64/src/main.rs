//! Lumina x86_64 kernel entry. Runs identity-mapped on the firmware's page tables.
#![no_std]
#![no_main]

mod cpu;
mod io;

use core::arch::{asm, global_asm};
use core::panic::PanicInfo;

use io::{log, stop};
use lumina_kernel_core::{memory_kind, BootInfo, MemoryRegion};

// Entry point: masks interrupts and leaves the firmware stack before any Rust code.
// `rdi` (BootInfo pointer) passes through untouched.
global_asm!(
    ".section .text.entry, \"ax\"",
    ".global _start",
    "_start:",
    "cli",
    "cld",
    "lea rsp, [rip + boot_stack_top]",
    "xor ebp, ebp",
    "call {main}",
    "ud2",
    ".section .bss",
    ".balign 16",
    "boot_stack: .skip 65536",
    "boot_stack_top:",
    main = sym kernel_main,
);

extern "sysv64" fn kernel_main(info: *const BootInfo) -> ! {
    io::serial_init();
    log!("LUMINA KERNEL");

    // SAFETY: the loader passes a pointer to a BootInfo in LOADER memory;
    // alignment and null are checked before it is read.
    let info = match unsafe { info.as_ref() }.filter(|_| info.is_aligned()) {
        Some(info) if info.has_supported_version() => info,
        _ => panic!("invalid boot information"),
    };
    log!("Boot information v{} accepted", info.version);

    let regions = info.memory_regions_address as *const MemoryRegion;
    assert!(!regions.is_null() && regions.is_aligned(), "bad memory map");
    // SAFETY: the loader wrote `memory_region_count` entries at this address.
    let regions =
        unsafe { core::slice::from_raw_parts(regions, info.memory_region_count as usize) };
    let usable: u64 = regions
        .iter()
        .filter(|region| region.kind == memory_kind::USABLE)
        .map(|region| region.length)
        .sum();
    log!(
        "Memory: {} regions, {} MiB usable",
        regions.len(),
        usable / (1024 * 1024)
    );

    // SAFETY: called once, interrupts disabled by `_start`.
    unsafe { cpu::init() };
    log!("GDT and IDT loaded");
    // SAFETY: the breakpoint handler just installed returns here.
    unsafe { asm!("int3") };

    #[cfg(feature = "test-fault")]
    // SAFETY: deliberately raises #UD to exercise the fatal path.
    unsafe {
        asm!("ud2")
    };

    log!("Kernel initialized, halting");
    stop(true);
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    log!("KERNEL PANIC: {info}");
    stop(false);
}
