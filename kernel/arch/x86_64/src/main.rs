//! Lumina x86_64 kernel entry. Identity-mapped; installs its own page tables.
#![no_std]
#![no_main]

extern crate alloc;

mod address_space;
mod cpu;
mod input;
mod io;
mod memory;
mod paging;
mod process;
mod screen;
mod selftest;
mod syscall;
mod thread;
mod timer;
mod user_program;

use alloc::boxed::Box;
use alloc::vec::Vec;

use core::arch::{asm, global_asm};
use core::panic::PanicInfo;

use io::{log, stop};
use lumina_kernel_core::frames::{FrameAllocator, FRAME_SIZE};
use lumina_kernel_core::{memory_kind, BootInfo, MemoryRegion};
use screen::Component;

// Entry point: masks interrupts and leaves the firmware stack before any Rust code.
// `rdi` (BootInfo pointer) passes through untouched.
global_asm!(
    ".section .text.entry, \"ax\"",
    ".global _start",
    "_start:",
    "cli",
    "cld",
    "lea rsp, [rip + __stack_top]", // see linker.ld
    "xor ebp, ebp",
    "call {main}",
    "ud2",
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

    // SAFETY: called once; the loader keeps everything it hands over below 4 GiB.
    unsafe { paging::init() };
    log!("Paging: W^X enabled, null and stack guard pages unmapped");

    // SAFETY: called once, after paging, with the loader's memory map.
    let mut frames = unsafe { memory::init(regions) };
    log!(
        "Physical memory: {} free frames ({} MiB)",
        frames.free_frames(),
        frames.free_frames() * FRAME_SIZE / (1024 * 1024)
    );
    self_test(&mut frames);
    // SAFETY: called once, after paging; the loader describes the firmware's buffer.
    let mut screen = unsafe { screen::init(&info.framebuffer, &mut frames) };
    for done in [
        Component::Display,
        Component::Cpu,
        Component::Memory,
        Component::Heap,
    ] {
        screen.ready(done);
    }

    // SAFETY: called once, interrupts disabled, IDT covers the PIC vectors.
    unsafe { timer::init() };
    timer::wait(10);
    log!("Timer: 10 ticks at {} Hz", timer::HZ);

    screen.ready(Component::Timer);

    // SAFETY: called once, after paging and before any thread exists.
    unsafe { thread::init() };
    selftest::run();
    screen.ready(Component::Scheduler);
    // SAFETY: called once, before any user code; the kernel is built without SSE.
    unsafe { cpu::restrict_user_mode() };
    selftest::run_user(&mut frames);
    screen.ready(Component::UserMode);
    selftest::run_ipc(&mut frames);
    screen.ready(Component::Ipc);

    // SAFETY: the loader's copies of the programs, in LOADER memory below 4 GiB.
    unsafe {
        process::run_init(
            frames,
            (info.init_address, info.init_length),
            (info.service_address, info.service_length),
            (info.display_address, info.display_length),
            info.framebuffer,
        )
    };
    screen.ready(Component::Init);

    trigger_test_fault();

    log!("Kernel initialized, halting");
    stop(true);
}

/// Boot-time check of the frame allocator and the heap on the real memory map.
fn self_test(frames: &mut FrameAllocator) {
    let before = frames.free_frames();
    let frame = frames.allocate(1).expect("out of frames") as *mut u64;
    // SAFETY: a freshly allocated, identity-mapped frame that nothing else owns.
    unsafe {
        frame.write_volatile(0x4c55_4d49_4e41);
        assert_eq!(
            frame.read_volatile(),
            0x4c55_4d49_4e41,
            "frame not writable"
        );
    }
    assert_eq!(frames.free(frame as u64, 1), Ok(()));
    assert_eq!(frames.free_frames(), before, "frame leaked");

    let boxed = Box::new(41u64);
    let mut numbers: Vec<u64> = (0..10_000).collect();
    numbers.push(*boxed + 1);
    assert_eq!(
        numbers.iter().sum::<u64>(),
        49_995_000 + 42,
        "heap corrupted"
    );
    // An impossible request must be reported, not crash.
    assert!(Vec::<u8>::new().try_reserve(usize::MAX / 2).is_err());
    log!("Heap: self-test passed");
}

/// Deliberately breaks one protection (test images only, see the boot tests).
fn trigger_test_fault() {
    // SAFETY (all blocks): these accesses are meant to fault; the handler never returns.
    #[cfg(feature = "test-fault")]
    unsafe {
        asm!("ud2")
    };
    #[cfg(feature = "test-write-text")]
    unsafe {
        asm!("mov byte ptr [rip + __text_start], 0")
    };
    #[cfg(feature = "test-exec-data")]
    {
        static mut RET: u8 = 0xc3;
        unsafe { asm!("call {}", in(reg) core::ptr::addr_of!(RET)) };
    }
    #[cfg(feature = "test-null-read")]
    unsafe {
        asm!("mov {0:l}, [{1}]", out(reg) _, in(reg) 0u64)
    };
    #[cfg(feature = "test-stack-overflow")]
    {
        #[allow(unconditional_recursion)]
        fn overflow(depth: u64) -> u64 {
            let frame = core::hint::black_box([depth; 64]);
            overflow(depth + 1) + frame[0]
        }
        core::hint::black_box(overflow(0));
    }
    #[cfg(feature = "test-thread-overflow")]
    {
        #[allow(unconditional_recursion)]
        fn overflow(depth: u64) {
            let frame = core::hint::black_box([depth; 64]);
            overflow(depth + 1);
            core::hint::black_box(frame);
        }
        thread::spawn(1, overflow, 0).expect("no thread slot");
        thread::run_until_all_exit();
    }
}

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    log!("KERNEL PANIC: {info}");
    stop(false);
}
