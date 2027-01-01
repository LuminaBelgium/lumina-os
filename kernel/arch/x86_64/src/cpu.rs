//! GDT, TSS and IDT for the bootstrap processor.

use core::arch::{asm, global_asm};
use core::ptr::{addr_of, addr_of_mut};

use crate::io::{log, stop};
use crate::{paging, thread, timer};

/// Null, 64-bit kernel code (0x08), kernel data (0x10), TSS (0x18, two slots).
static mut GDT: [u64; 5] = [0, 0x00af_9a00_0000_ffff, 0x00cf_9200_0000_ffff, 0, 0];

#[repr(C, packed(4))]
struct Tss {
    reserved0: u32,
    privilege_stacks: [u64; 3],
    reserved1: u64,
    interrupt_stacks: [u64; 7],
    reserved2: u64,
    reserved3: u16,
    io_map_base: u16,
}

static mut TSS: Tss = Tss {
    reserved0: 0,
    privilege_stacks: [0; 3],
    reserved1: 0,
    interrupt_stacks: [0; 7],
    reserved2: 0,
    reserved3: 0,
    io_map_base: size_of::<Tss>() as u16, // no I/O bitmap
};

/// Known-good stack for double faults, e.g. after a kernel stack overflow.
#[repr(C, align(16))]
struct Stack([u8; 16 * 1024]);
static mut DOUBLE_FAULT_STACK: Stack = Stack([0; 16 * 1024]);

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

// 32 CPU exceptions, 16 PIC lines and the yield vector: anything else faults as #GP.
const VECTORS: usize = 49;
/// Software interrupt a thread raises to give up the processor.
pub const YIELD_VECTOR: u64 = 48;
static mut IDT: [Gate; VECTORS] = [EMPTY; VECTORS];

pub const KERNEL_CODE: u64 = 0x08;
pub const KERNEL_DATA: u64 = 0x10;

#[repr(C, packed)]
struct TablePointer {
    limit: u16,
    base: u64,
}

/// Everything an interrupted context needs to resume, as the stubs leave it on its stack.
#[repr(C)]
pub struct TrapFrame {
    pub r15: u64,
    pub r14: u64,
    pub r13: u64,
    pub r12: u64,
    pub r11: u64,
    pub r10: u64,
    pub r9: u64,
    pub r8: u64,
    pub rbp: u64,
    pub rdi: u64,
    pub rsi: u64,
    pub rdx: u64,
    pub rcx: u64,
    pub rbx: u64,
    pub rax: u64,
    pub vector: u64,
    pub error: u64,
    // Pushed by the processor.
    pub rip: u64,
    pub cs: u64,
    pub rflags: u64,
    pub rsp: u64,
    pub ss: u64,
}

// One 16-byte-aligned stub per vector, normalising the stack to (vector, error code).
// The kernel is built without SSE, so the general registers are the whole context.
global_asm!(
    ".section .text",
    ".balign 16",
    "exception_stubs:",
    ".set vector, 0",
    ".rept 49",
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
    "push rax", "push rbx", "push rcx", "push rdx", "push rsi", "push rdi", "push rbp",
    "push r8", "push r9", "push r10", "push r11", "push r12", "push r13", "push r14", "push r15",
    "cld",
    "mov rdi, rsp", // &TrapFrame; 22 words leave rsp 16-byte aligned
    "call {handler}",
    "mov rsp, rax", // the frame to resume, possibly on another thread's stack
    "pop r15", "pop r14", "pop r13", "pop r12", "pop r11", "pop r10", "pop r9", "pop r8",
    "pop rbp", "pop rdi", "pop rsi", "pop rdx", "pop rcx", "pop rbx", "pop rax",
    "add rsp, 16",
    "iretq",
    handler = sym interrupt,
);

extern "sysv64" fn interrupt(frame: *mut TrapFrame) -> *mut TrapFrame {
    // SAFETY: the stub passes the frame it just built on the current stack.
    let (vector, error, rip) = unsafe { ((*frame).vector, (*frame).error, (*frame).rip) };
    if vector == YIELD_VECTOR {
        return thread::reschedule(frame);
    }
    if vector >= timer::VECTOR {
        timer::interrupt(vector);
        if vector == timer::VECTOR {
            return thread::reschedule(frame);
        }
        return frame;
    }
    if vector == 3 {
        log!("exception 3 (breakpoint) at {rip:#x}, resuming");
        return frame;
    }
    let cr2: u64;
    // SAFETY: reading CR2 has no side effects.
    unsafe { asm!("mov {}, cr2", out(reg) cr2, options(nomem, nostack)) };
    log!("FATAL exception {vector}, error {error:#x}, rip {rip:#x}, cr2 {cr2:#x}");
    if let Some(slot) = thread::guard_owner(cr2) {
        log!("Stack overflow: guard page of thread {slot}");
    } else if paging::is_boot_stack_guard(cr2) {
        log!("Stack overflow: guard page of the boot stack");
    }
    stop(false);
}

/// Runs `f` with interrupts masked, then restores the previous interrupt flag.
/// On the single processor supported so far this is mutual exclusion.
pub fn without_interrupts<T>(f: impl FnOnce() -> T) -> T {
    let flags: u64;
    // SAFETY: saves RFLAGS and masks interrupts. Not `nomem`: accesses made by `f`
    // must not move above this point.
    unsafe { asm!("pushfq", "pop {}", "cli", out(reg) flags) };
    let result = f();
    if flags & (1 << 9) != 0 {
        // SAFETY: interrupts were enabled on entry.
        unsafe { asm!("sti", options(nostack)) };
    }
    result
}

/// Replaces the firmware's GDT and IDT and installs the TSS.
///
/// # Safety
/// Call once, on the bootstrap processor, with interrupts disabled.
pub unsafe fn init() {
    extern "C" {
        static exception_stubs: u8;
    }
    // SAFETY: single-threaded early boot; nothing else references these statics yet.
    let (gdt_table, tss, idt) = unsafe {
        (
            &mut *addr_of_mut!(GDT),
            &mut *addr_of_mut!(TSS),
            &mut *addr_of_mut!(IDT),
        )
    };
    let stack_top = addr_of!(DOUBLE_FAULT_STACK) as u64 + size_of::<Stack>() as u64;
    tss.interrupt_stacks = [stack_top, 0, 0, 0, 0, 0, 0]; // IST1

    let base = addr_of!(TSS) as u64;
    gdt_table[3] = (size_of::<Tss>() as u64 - 1)
        | (base & 0x00ff_ffff) << 16
        | 0x89 << 40 // present, available 64-bit TSS
        | (base >> 24 & 0xff) << 56;
    gdt_table[4] = base >> 32;

    let gdt = TablePointer {
        limit: (size_of::<[u64; 5]>() - 1) as u16,
        base: addr_of!(GDT) as u64,
    };
    // SAFETY: the GDT and TSS are static and the selectors match the ones loaded here.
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
            "ltr {tss:x}",
            gdt = in(reg) &gdt,
            tmp = out(reg) _,
            data = in(reg) 0x10u16,
            tss = in(reg) 0x18u16,
        );
    }

    let stubs = addr_of!(exception_stubs) as u64;
    for (vector, gate) in idt.iter_mut().enumerate() {
        let address = stubs + 16 * vector as u64;
        *gate = Gate {
            offset_low: address as u16,
            selector: 0x08,
            ist: u8::from(vector == 8), // double fault runs on IST1
            flags: 0x8e,                // present, ring 0, interrupt gate
            offset_mid: (address >> 16) as u16,
            offset_high: (address >> 32) as u32,
            reserved: 0,
        };
    }
    let pointer = TablePointer {
        limit: (size_of::<[Gate; VECTORS]>() - 1) as u16,
        base: addr_of!(IDT) as u64,
    };
    // SAFETY: the IDT is static and fully initialised.
    unsafe { asm!("lidt [{}]", in(reg) &pointer, options(nostack)) };
}
