//! Lumina's first user process. It starts the test service, hears from it over IPC,
//! waits for it, and starts it a second time.
#![no_std]
#![no_main]

mod rt;

use lumina_kernel_core::ipc::{RECEIVE, SEND};
use lumina_kernel_core::syscall as abi;
use rt::{exit, syscall};

const READY: &[u8] = b"service ready";

fn write(text: &str) {
    // SAFETY: a readable string of that length.
    unsafe { syscall(abi::SYS_WRITE, text.as_ptr() as u64, text.len() as u64, 0) };
}

fn spawn(program: u64, rights: u8) -> i64 {
    // SAFETY: takes no pointer.
    unsafe { syscall(abi::SYS_SPAWN, program, 0, u64::from(rights)) }.0
}

fn wait(pid: u64) -> (i64, u64) {
    // SAFETY: takes no pointer.
    unsafe { syscall(abi::SYS_WAIT, pid, 0, 0) }
}

/// Starts the service, takes its message and reaps it. `fail` numbers the broken step.
fn run_service() {
    let pid = spawn(abi::PROGRAM_SERVICE, SEND);
    if pid <= 0 {
        exit(4);
    }
    let pid = pid as u64;
    let mut buffer = [0u8; 64];
    // SAFETY: a writable buffer of that length.
    let (length, sender) = unsafe { syscall(abi::SYS_RECEIVE, 0, buffer.as_mut_ptr() as u64, 64) };
    if length != READY.len() as i64 || &buffer[..READY.len()] != READY || sender != pid {
        exit(5);
    }
    if wait(pid) != (0, 0) {
        exit(6);
    }
    if wait(pid).0 != abi::ECHILD {
        exit(7);
    }
}

extern "C" fn main() -> ! {
    // SAFETY: takes no pointer.
    if unsafe { syscall(abi::SYS_ABI_VERSION, 0, 0, 0) }.0 != abi::ABI_VERSION as i64 {
        exit(1);
    }
    write("init: starting");
    // Refusals: unknown program, rights beyond its own, a process that is not a child.
    if spawn(99, SEND) != abi::EINVAL {
        exit(2);
    }
    if spawn(abi::PROGRAM_SERVICE, SEND | RECEIVE | 4) != abi::EPERM || wait(1).0 != abi::ECHILD {
        exit(3);
    }
    run_service();
    write("init: service ready over IPC");
    run_service();
    write("init: service restarted and reaped");
    exit(0)
}
