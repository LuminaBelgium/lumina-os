//! Lumina's first user process. It starts the test service, hears from it over IPC,
//! waits for it, and starts it a second time.
#![no_std]
#![no_main]

mod rt;

use lumina_kernel_core::ipc::{RECEIVE, SEND};
use lumina_kernel_core::shm;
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

/// One page, filled by init and shared read-only. Byte 0 tells the reader to also try
/// writing, which the processor must refuse.
fn share_with_reader(try_write: bool) {
    // SAFETY: takes no pointer.
    let memory = unsafe { syscall(abi::SYS_SHM_CREATE, 1, 0, 0) }.0;
    // SAFETY: as above.
    let address = unsafe { syscall(abi::SYS_SHM_MAP, memory as u64, 0, 0) }.0;
    if memory < 0 || address < 0 {
        exit(8);
    }
    // SAFETY: the kernel just mapped one writable page there.
    let page = unsafe { core::slice::from_raw_parts_mut(address as *mut u8, 4096) };
    for (i, byte) in page.iter_mut().enumerate() {
        *byte = (i % 251) as u8;
    }
    page[0] = u8::from(try_write);
    let share = |rights: u8| {
        // SAFETY: takes no pointer.
        unsafe { syscall(abi::SYS_SHARE, 0, memory as u64, u64::from(rights)) }.0
    };
    // Nobody can receive yet.
    if share(shm::READ) != abi::EPIPE {
        exit(9);
    }
    let pid = spawn(abi::PROGRAM_SERVICE, RECEIVE);
    if pid <= 0 || share(shm::WRITE) != abi::EPERM || share(shm::READ) != 0 {
        exit(10);
    }
    // 14 is the page fault vector.
    let expected = if try_write { (1, 14) } else { (0, 0) };
    if wait(pid as u64) != expected {
        exit(11);
    }
}

/// Starts the display server, asks it to draw, then to stop.
fn run_display() {
    let pid = spawn(abi::PROGRAM_DISPLAY, RECEIVE);
    if pid <= 0 {
        exit(12);
    }
    for command in [b"desktop".as_slice(), b"quit"] {
        // SAFETY: a readable message of that length.
        let sent = unsafe {
            syscall(
                abi::SYS_SEND,
                0,
                command.as_ptr() as u64,
                command.len() as u64,
            )
        };
        if sent.0 != 0 {
            exit(13);
        }
    }
    match wait(pid as u64) {
        (0, 0) => write("init: desktop drawn by the display server"),
        (0, 2) => write("init: no display"),
        _ => exit(14),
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
    share_with_reader(false);
    write("init: 4096 bytes read through shared memory");
    share_with_reader(true);
    write("init: write to read-only memory was stopped");
    // SAFETY: the call must be refused before the pointer is used.
    if unsafe { syscall(abi::SYS_DISPLAY_MAP, 0, 0, 0) }.0 != abi::EPERM {
        exit(15);
    }
    run_display();
    exit(0)
}
