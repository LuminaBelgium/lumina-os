//! Entry point and system calls shared by the user programs.

use core::arch::{asm, global_asm};

use lumina_kernel_core::syscall as abi;

global_asm!(
    ".section .text.entry, \"ax\"",
    ".global _start",
    "_start:",
    "and rsp, -16",
    "call {main}",
    "ud2",
    main = sym crate::main,
);

/// Returns `rax` and `rdx`.
///
/// # Safety
/// Pointer arguments must be valid for what the call does with them.
pub unsafe fn syscall(number: u64, a: u64, b: u64, c: u64) -> (i64, u64) {
    let (result, detail): (i64, u64);
    // SAFETY: the kernel preserves every other register.
    unsafe {
        asm!("int 0x80", inlateout("rax") number => result, in("rdi") a, in("rsi") b,
             inlateout("rdx") c => detail);
    }
    (result, detail)
}

/// Returns the length or error, and the memory handle received.
#[allow(dead_code)] // Only the service uses it.
pub fn receive_cap(endpoint: u64, buffer: &mut [u8]) -> (i64, u64) {
    let (result, memory): (i64, u64);
    // SAFETY: a writable buffer of that length; `rdx` and `r10` are outputs.
    unsafe {
        asm!("int 0x80", inlateout("rax") abi::SYS_RECEIVE_CAP => result, in("rdi") endpoint,
             in("rsi") buffer.as_mut_ptr(), inlateout("rdx") buffer.len() as u64 => _,
             out("r10") memory);
    }
    (result, memory)
}

pub fn exit(code: u64) -> ! {
    // SAFETY: takes no pointer.
    unsafe { syscall(abi::SYS_EXIT, code, 0, 0) };
    loop {
        core::hint::spin_loop();
    }
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    exit(101)
}
