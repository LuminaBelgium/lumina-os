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
    match sent.0 {
        0 => rt::exit(0),
        // No send right: this instance is the shared memory reader.
        abi::EPERM => read_shared(),
        _ => rt::exit(2),
    }
}

fn read_shared() -> ! {
    // Nothing is mappable before it has been received.
    // SAFETY: takes no pointer.
    if unsafe { rt::syscall(abi::SYS_SHM_MAP, 0, 0, 0) }.0 != abi::EPERM {
        rt::exit(3);
    }
    let mut buffer = [0u8; 1];
    let (length, memory) = rt::receive_cap(0, &mut buffer);
    if length != 0 || memory == u64::MAX {
        rt::exit(4);
    }
    // SAFETY: takes no pointer.
    let address = unsafe { rt::syscall(abi::SYS_SHM_MAP, memory, 0, 0) }.0;
    if address < 0 {
        rt::exit(5);
    }
    let page = address as *mut u8;
    for i in 1..4096 {
        // SAFETY: one readable page is mapped there.
        if unsafe { page.add(i).read_volatile() } != (i % 251) as u8 {
            rt::exit(6);
        }
    }
    // SAFETY: as above.
    if unsafe { page.read_volatile() } != 0 {
        // SAFETY: deliberately refused by the processor; the kernel ends this process.
        unsafe { page.write_volatile(0xff) };
        rt::exit(8);
    }
    rt::exit(0)
}
