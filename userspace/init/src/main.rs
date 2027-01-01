//! Lumina's first user process, loaded from `\lumina\init.elf`.
//! `rdi` selects the role: 0 = init, 1 = the test service it hears from over IPC.
//!
//! shortcut: the kernel starts both; there is no spawn system call yet.
#![no_std]
#![no_main]

use core::arch::{asm, global_asm};

use lumina_kernel_core::syscall as abi;

global_asm!(
    ".section .text.entry, \"ax\"",
    ".global _start",
    "_start:",
    "and rsp, -16",
    "call {main}",
    "ud2",
    main = sym main,
);

const READY: &[u8] = b"service ready";

/// Returns `rax` and `rdx` (the sender, after a receive).
///
/// # Safety
/// Pointer arguments must be valid for what the call does with them.
unsafe fn syscall(number: u64, a: u64, b: u64, c: u64) -> (i64, u64) {
    let (result, sender): (i64, u64);
    // SAFETY: the kernel preserves every other register.
    unsafe {
        asm!("int 0x80", inlateout("rax") number => result, in("rdi") a, in("rsi") b,
             inlateout("rdx") c => sender);
    }
    (result, sender)
}

fn write(text: &str) {
    // SAFETY: a readable string of that length.
    unsafe { syscall(abi::SYS_WRITE, text.as_ptr() as u64, text.len() as u64, 0) };
}

fn exit(code: u64) -> ! {
    // SAFETY: takes no pointer.
    unsafe { syscall(abi::SYS_EXIT, code, 0, 0) };
    loop {
        core::hint::spin_loop();
    }
}

extern "C" fn main(role: u64) -> ! {
    // SAFETY: takes no pointer.
    if unsafe { syscall(abi::SYS_ABI_VERSION, 0, 0, 0) }.0 != abi::ABI_VERSION as i64 {
        exit(1);
    }
    if role == 1 {
        // SAFETY: a readable message of that length.
        let sent = unsafe { syscall(abi::SYS_SEND, 0, READY.as_ptr() as u64, READY.len() as u64) };
        exit(if sent.0 == 0 { 0 } else { 2 });
    }
    write("init: starting");
    let mut buffer = [0u8; 64];
    // SAFETY: a writable buffer of that length.
    let (length, sender) = unsafe { syscall(abi::SYS_RECEIVE, 0, buffer.as_mut_ptr() as u64, 64) };
    if length != READY.len() as i64 || &buffer[..READY.len()] != READY || sender == 0 {
        exit(3);
    }
    write("init: service ready over IPC");
    exit(0)
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    exit(101)
}
