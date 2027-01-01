//! The test service: reports that it is ready through handle 0 and ends.
#![no_std]
#![no_main]

mod rt;

use lumina_kernel_core::syscall as abi;

const READY: &[u8] = b"service ready";

extern "C" fn main() -> ! {
    // It was not given the spawn right.
    // SAFETY: takes no pointer.
    if unsafe { rt::syscall(abi::SYS_SPAWN, abi::PROGRAM_SERVICE, 0, 1) }.0 != abi::EPERM {
        rt::exit(1);
    }
    // SAFETY: a readable message of that length.
    let sent = unsafe { rt::syscall(abi::SYS_SEND, 0, READY.as_ptr() as u64, READY.len() as u64) };
    rt::exit(if sent.0 == 0 { 0 } else { 2 })
}
