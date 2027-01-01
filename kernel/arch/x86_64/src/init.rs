//! Loads `init.elf` and runs it with its test service.

use lumina_kernel_core::elf::UserImage;
use lumina_kernel_core::frames::FrameAllocator;
use lumina_kernel_core::ipc::{Capability, RECEIVE, SEND};

use crate::address_space::AddressSpace;
use crate::io::log;
use crate::thread::{self, Outcome};

/// Panics, which stops the machine, if init cannot be loaded or fails.
///
/// # Safety
/// `address..address + length` is the loader's copy of the file (or both are zero),
/// identity-mapped and owned by nobody else. Call after `thread::init`.
pub unsafe fn run(frames: &mut FrameAllocator, address: u64, length: u64) {
    assert!(address != 0 && length != 0, "init: missing");
    assert!(
        address
            .checked_add(length)
            .is_some_and(|end| end <= 1 << 32),
        "init: outside the mapped memory"
    );
    // SAFETY: forwarded to the caller; the range was just checked.
    let file = unsafe { core::slice::from_raw_parts(address as *const u8, length as usize) };
    let image = match UserImage::parse(file) {
        Ok(image) => image,
        Err(error) => panic!("init: rejected: {error:?}"),
    };
    let before = frames.free_frames();
    // SAFETY (both): paging is on and allocator frames are identity-mapped.
    let init = unsafe { AddressSpace::load(frames, &image) }.expect("init: out of memory");
    let service = unsafe { AddressSpace::load(frames, &image) }.expect("init: out of memory");
    let capability = |rights| {
        [Capability {
            endpoint: 0,
            rights,
        }]
    };
    let (init_id, service_id) = crate::cpu::without_interrupts(|| {
        let init_id = thread::spawn_user(2, &init, 0, 0, &capability(RECEIVE));
        let service_id = thread::spawn_user(1, &service, 1, 0, &capability(SEND));
        (
            init_id.expect("no thread slot"),
            service_id.expect("no thread slot"),
        )
    });
    log!("init: pid {init_id}, entry {:#x}", image.entry);
    thread::run_until_all_exit();
    assert_eq!(
        thread::outcome(service_id),
        Some(Outcome::Exited(0)),
        "init: service failed"
    );
    assert_eq!(
        thread::outcome(init_id),
        Some(Outcome::Exited(0)),
        "init: failed"
    );
    // SAFETY: both threads ended and the kernel's space is active.
    unsafe {
        init.destroy(frames);
        service.destroy(frames);
    }
    assert_eq!(frames.free_frames(), before, "init: memory leaked");
    log!("init: exited cleanly");
}
