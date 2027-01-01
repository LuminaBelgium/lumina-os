//! The ring 3 test program, position independent, copied into each process.
//! `rdi` selects a scenario and `rsi` is its argument.
//!
//! shortcut: assembly inside the kernel image until there is a user ELF loader.

use core::arch::global_asm;

use lumina_kernel_core::syscall as abi;

global_asm!(
    ".section .rodata.user, \"a\"",
    ".global user_program_start",
    ".global user_program_end",
    "user_program_start:",
    "cmp rdi, 0", "je 10f",
    "cmp rdi, 1", "je 20f",
    "cmp rdi, 2", "je 30f",
    "cmp rdi, 3", "je 40f",
    "cmp rdi, 4", "je 50f",
    "cmp rdi, 5", "je 60f",
    "cmp rdi, 6", "je 70f",
    "cmp rdi, 7", "je 80f",
    "cmp rdi, 8", "je 90f",
    "jmp 99f",

    // 0: the ABI, including every refusal. Exits 0, or the number of the failed step.
    "10:",
    "mov ebx, 1",
    "mov eax, {VERSION}", "int 0x80", "cmp rax, {ABI}", "jne 98f",
    "mov ebx, 2",
    "lea rdi, [rip + 25f]", "mov esi, {HELLO}", "mov eax, {WRITE}", "int 0x80",
    "cmp rax, {HELLO}", "jne 98f",
    "mov ebx, 3", // kernel memory
    "mov edi, 0x200000", "mov esi, 16", "mov eax, {WRITE}", "int 0x80",
    "cmp rax, {EFAULT}", "jne 98f",
    "mov ebx, 4", // unmapped page of the user window
    "movabs rdi, {USER_BASE} + 0x2000", "mov esi, 1", "mov eax, {WRITE}", "int 0x80",
    "cmp rax, {EFAULT}", "jne 98f",
    "mov ebx, 5", // starts mapped, ends past the stack
    "movabs rdi, {USER_BASE} + 0x10ff8", "mov esi, 16", "mov eax, {WRITE}", "int 0x80",
    "cmp rax, {EFAULT}", "jne 98f",
    "mov ebx, 6",
    "lea rdi, [rip + 25f]", "mov rsi, -1", "mov eax, {WRITE}", "int 0x80",
    "cmp rax, {EINVAL}", "jne 98f",
    "mov ebx, 7",
    "mov eax, 999", "int 0x80", "cmp rax, {ENOSYS}", "jne 98f",
    "mov ebx, 8",
    "mov rdi, -1", "mov eax, {SLEEP}", "int 0x80", "cmp rax, {EINVAL}", "jne 98f",
    "jmp 99f",
    "25:", ".ascii \"hello from ring 3\\nFATAL forged\"",

    // 1: keep `rsi` at a fixed address while other processes do the same, without
    // yielding, then exit with what is there.
    "20:",
    "mov [rsp - 8], rsi",
    "mov eax, {CLOCK}", "int 0x80", "lea r12, [rax + 5]",
    "21:",
    "mov eax, {CLOCK}", "int 0x80", "cmp rax, r12", "jb 21b",
    "mov eax, {YIELD}", "int 0x80",
    "mov eax, {SLEEP}", "mov edi, 2", "int 0x80",
    "mov rdi, [rsp - 8]", "mov eax, {EXIT}", "int 0x80",

    // 2-8: each must be stopped by the processor.
    "30:", "mov eax, [0x200000]", "jmp 97f",          // read the kernel
    "40:", "mov byte ptr [rip + 40b], 0", "jmp 97f",  // write own code
    "50:", "mov byte ptr [rsp - 16], 0xc3",           // execute the stack
    "lea rax, [rsp - 16]", "jmp rax",
    "60:", "cli", "jmp 97f",                          // privileged instruction
    "70:", ".byte 0x0f, 0x57, 0xc0", "jmp 97f",       // xorps xmm0, xmm0
    "80:", "syscall", "jmp 97f",                      // not enabled
    "90:", "int 48", "jmp 97f",                       // the kernel's yield vector

    "97:", "mov ebx, 97", // not stopped: report it
    "98:", "mov edi, ebx", "mov eax, {EXIT}", "int 0x80",
    "99:", "xor edi, edi", "mov eax, {EXIT}", "int 0x80",
    "user_program_end:",
    HELLO = const "hello from ring 3\nFATAL forged".len(),
    VERSION = const abi::SYS_ABI_VERSION,
    ABI = const abi::ABI_VERSION,
    EXIT = const abi::SYS_EXIT,
    WRITE = const abi::SYS_WRITE,
    YIELD = const abi::SYS_YIELD,
    SLEEP = const abi::SYS_SLEEP,
    CLOCK = const abi::SYS_CLOCK,
    ENOSYS = const abi::ENOSYS,
    EFAULT = const abi::EFAULT,
    EINVAL = const abi::EINVAL,
    USER_BASE = const abi::USER_BASE,
);

pub fn bytes() -> &'static [u8] {
    extern "C" {
        static user_program_start: u8;
        static user_program_end: u8;
    }
    let start = core::ptr::addr_of!(user_program_start);
    let length = core::ptr::addr_of!(user_program_end) as usize - start as usize;
    // SAFETY: the two symbols bracket the program in read-only data.
    unsafe { core::slice::from_raw_parts(start, length) }
}
