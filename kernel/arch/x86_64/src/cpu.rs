//! GDT and IDT for the bootstrap processor. Hardware interrupts stay masked.

use core::arch::{asm, global_asm};
use core::ptr::{addr_of, addr_of_mut};

use crate::io::{log, stop};

/// Null, 64-bit kernel code (0x08), kernel data (0x10).
static GDT: [u64; 3] = [0, 0x00af_9a00_0000_ffff, 0x00cf_9200_0000_ffff];

#[derive(Clone, Copy)]
#[repr(C)]
struct Gate {
    offset_low: u16,
    selector: u16,
    ist: u8,
    flags: u8,
    offset_mid: u16,
    offset_high: u32,
    reserved: u32,
}

const EMPTY: Gate = Gate {
    offset_low: 0,
    selector: 0,
    ist: 0,
    flags: 0,
    offset_mid: 0,
    offset_high: 0,
    reserved: 0,
};

// Only the 32 CPU exception vectors: anything else would be a bug and faults as #GP.
static mut IDT: [Gate; 32] = [EMPTY; 32];

#[repr(C, packed)]
struct TablePointer {
    limit: u16,
    base: u64,
}

// One 16-byte-aligned stub per vector, normalising the stack to (vector, error code).
global_asm!(
    ".section .text",
    ".balign 16",
    "exception_stubs:",
    ".set vector, 0",
    ".rept 32",
    ".balign 16",
    // Vectors 8, 10-14, 17, 21, 29, 30 push their own error code.
    ".if !((0x60227d00 >> vector) & 1)",
    "push 0",
    ".endif",
    "push vector",
    "jmp exception_common",
    ".set vector, vector + 1",
    ".endr",
    "exception_common:",
    "push rax", "push rcx", "push rdx", "push rsi", "push rdi",
    "push r8", "push r9", "push r10", "push r11",
    "cld",
    "mov rdi, [rsp + 72]", // vector
    "mov rsi, [rsp + 80]", // error code
    "mov rdx, [rsp + 88]", // rip
    // 9 registers + 7 words leave rsp 16-byte aligned here.
    "call {handler}",
    "pop r11", "pop r10", "pop r9", "pop r8",
    "pop rdi", "pop rsi", "pop rdx", "pop rcx", "pop rax",
    "add rsp, 16",
    "iretq",
    handler = sym exception,
);

extern "sysv64" fn exception(vector: u64, error: u64, rip: u64) {
    if vector == 3 {
        log!("exception 3 (breakpoint) at {rip:#x}, resuming");
        return;
    }
    let cr2: u64;
    // SAFETY: reading CR2 has no side effects.
    unsafe { asm!("mov {}, cr2", out(reg) cr2, options(nomem, nostack)) };
    log!("FATAL exception {vector}, error {error:#x}, rip {rip:#x}, cr2 {cr2:#x}");
    stop(false);
}

/// Replaces the firmware's GDT and IDT.
///
/// shortcut: no TSS/IST, so a kernel stack overflow triple-faults; add one with paging.
///
/// # Safety
/// Call once, on the bootstrap processor, with interrupts disabled.
pub unsafe fn init() {
    extern "C" {
        static exception_stubs: u8;
    }
    let gdt = TablePointer {
        limit: (size_of_val(&GDT) - 1) as u16,
        base: addr_of!(GDT) as u64,
    };
    // SAFETY: the GDT is static and its selectors match the ones loaded here.
    unsafe {
        asm!(
            "lgdt [{gdt}]",
            "push 0x08",
            "lea {tmp}, [rip + 2f]",
            "push {tmp}",
            "retfq",
            "2:",
            "mov ds, {data:x}",
            "mov es, {data:x}",
            "mov fs, {data:x}",
            "mov gs, {data:x}",
            "mov ss, {data:x}",
            gdt = in(reg) &gdt,
            tmp = out(reg) _,
            data = in(reg) 0x10u16,
        );
    }

    let stubs = addr_of!(exception_stubs) as u64;
    // SAFETY: single-threaded early boot; nothing else references IDT yet.
    let idt = unsafe { &mut *addr_of_mut!(IDT) };
    for (vector, gate) in idt.iter_mut().enumerate() {
        let address = stubs + 16 * vector as u64;
        *gate = Gate {
            offset_low: address as u16,
            selector: 0x08,
            ist: 0,
            flags: 0x8e, // present, ring 0, interrupt gate
            offset_mid: (address >> 16) as u16,
            offset_high: (address >> 32) as u32,
            reserved: 0,
        };
    }
    let pointer = TablePointer {
        limit: (size_of::<[Gate; 32]>() - 1) as u16,
        base: addr_of!(IDT) as u64,
    };
    // SAFETY: the IDT is static and fully initialised.
    unsafe { asm!("lidt [{}]", in(reg) &pointer, options(nostack)) };
}
