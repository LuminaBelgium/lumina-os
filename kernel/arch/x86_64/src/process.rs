//! Boot programs, `init`, and the spawn and wait system calls.
//!
//! shortcut: programs are the files the loader copied; there is no filesystem.
//! shortcut: a program is loaded with interrupts masked.

use core::ptr::addr_of_mut;

use lumina_kernel_core::elf::UserImage;
use lumina_kernel_core::frames::{FrameAllocator, FRAME_SIZE};
use lumina_kernel_core::ipc::{Capability, RECEIVE, SEND};
use lumina_kernel_core::process::{Children, Wait};
use lumina_kernel_core::shm::{window_of, Grant, Regions, MAX_PAGES, READ, WRITE};
use lumina_kernel_core::syscall::{EINVAL, ENOMEM, EPERM, PROGRAM_SERVICE};

use crate::address_space::{self, AddressSpace};
use crate::cpu::without_interrupts;
use crate::io::log;
use crate::thread::{self, Outcome};

const MAX_CHILDREN: usize = 4;

struct System {
    frames: Option<FrameAllocator<'static>>,
    service: Option<&'static [u8]>,
    children: Children<AddressSpace, Outcome, MAX_CHILDREN>,
    regions: Regions,
}

static mut SYSTEM: System = System {
    frames: None,
    service: None,
    children: Children::new(),
    regions: Regions::EMPTY,
};

fn with_system<T>(f: impl FnOnce(&mut System) -> T) -> T {
    // SAFETY: interrupts are masked on the only processor and no caller nests this.
    without_interrupts(|| f(unsafe { &mut *addr_of_mut!(SYSTEM) }))
}

/// # Safety
/// `address..address + length` is zero, or identity-mapped memory nobody will change.
unsafe fn file(address: u64, length: u64) -> Option<&'static [u8]> {
    let inside = address
        .checked_add(length)
        .is_some_and(|end| end <= 1 << 32);
    // SAFETY: forwarded to the caller; the range was just checked.
    (address != 0 && length != 0 && inside)
        .then(|| unsafe { core::slice::from_raw_parts(address as *const u8, length as usize) })
}

/// Runs `init` until every process has ended. Panics, which stops the machine, if init
/// cannot be loaded or fails.
///
/// # Safety
/// Both pairs describe the loader's copies of the programs (or are zero). Call once,
/// after `thread::init`.
pub unsafe fn run_init(mut frames: FrameAllocator<'static>, init: (u64, u64), service: (u64, u64)) {
    // SAFETY (both): forwarded to the caller.
    let file_of_init = unsafe { file(init.0, init.1) }.expect("init: missing");
    let service = unsafe { file(service.0, service.1) };
    let image = match UserImage::parse(file_of_init) {
        Ok(image) => image,
        Err(error) => panic!("init: rejected: {error:?}"),
    };
    let before = frames.free_frames();
    // SAFETY: paging is on and allocator frames are identity-mapped.
    let space = unsafe { AddressSpace::load(&mut frames, &image) }.expect("init: out of memory");
    with_system(|system| {
        system.frames = Some(frames);
        system.service = service;
    });
    // SEND is held only so that init can delegate it.
    let capability = [Capability {
        endpoint: 0,
        rights: SEND | RECEIVE,
    }];
    let pid = without_interrupts(|| {
        let pid = thread::spawn_user(2, &space, 0, 0, &capability).expect("no thread slot");
        thread::allow_spawn(pid);
        pid
    });
    log!("init: pid {pid}, entry {:#x}", image.entry);
    thread::run_until_all_exit();
    assert_eq!(
        thread::outcome(pid),
        Some(Outcome::Exited(0)),
        "init: failed"
    );
    with_system(|system| {
        let frames = system.frames.as_mut().expect("set above");
        // SAFETY (both): every thread has ended and the kernel's space is active.
        while let Some(orphan) = system.children.pop() {
            unsafe { orphan.destroy(frames) };
        }
        unsafe { space.destroy(frames) };
        assert_eq!(frames.free_frames(), before, "init: memory leaked");
    });
    log!("init: exited cleanly");
}

/// The shared memory creation system call. Returns a memory handle or error.
pub fn create_region(pages: u64) -> i64 {
    if !(1..=MAX_PAGES).contains(&pages) {
        return EINVAL;
    }
    if thread::memory_is_full() {
        return ENOMEM;
    }
    with_system(|system| {
        let Some(frames) = system.frames.as_mut() else {
            return ENOMEM;
        };
        if system.regions.is_full() {
            return ENOMEM;
        }
        let Some(frame) = frames.allocate(pages) else {
            return ENOMEM;
        };
        // SAFETY: fresh identity-mapped frames; nothing of a past owner may leak.
        unsafe { core::ptr::write_bytes(frame as *mut u8, 0, (pages * FRAME_SIZE) as usize) };
        // Neither can fail: room was checked and interrupts stay masked.
        let region = system.regions.insert(frame, pages).expect("region slot");
        let rights = READ | WRITE;
        thread::add_memory(Grant { region, rights }).map_or(ENOMEM, |handle| handle as i64)
    })
}

/// The mapping system call. Returns the address or error.
pub fn map_region(handle: u64) -> i64 {
    let Some(grant) = thread::memory(handle) else {
        return EPERM;
    };
    with_system(|system| {
        let Some((frame, pages)) = system.regions.get(grant.region) else {
            return EPERM;
        };
        let address = window_of(handle as usize);
        address_space::map_shared(address, frame, pages, grant.rights & WRITE != 0);
        address as i64
    })
}

pub fn retain_region(region: usize) {
    with_system(|system| system.regions.retain(region));
}

pub fn release_region(region: usize) {
    with_system(|system| {
        if let Some((frame, pages)) = system.regions.release(region) {
            let frames = system.frames.as_mut().expect("region without allocator");
            frames.free(frame, pages).expect("region frames");
        }
    });
}

/// The spawn system call. Every argument is hostile. Returns a process number or error.
pub fn spawn(program: u64, handle: u64, rights: u64) -> i64 {
    let (parent, allowed) = thread::caller();
    if !allowed {
        return EPERM;
    }
    let Some(capability) = thread::delegate(handle, rights) else {
        return EPERM;
    };
    with_system(|system| {
        let (Some(frames), Some(file)) = (system.frames.as_mut(), system.service) else {
            return EINVAL;
        };
        if program != PROGRAM_SERVICE {
            return EINVAL;
        }
        let Ok(image) = UserImage::parse(file) else {
            return EINVAL;
        };
        if system.children.is_full() {
            return ENOMEM;
        }
        // SAFETY: paging is on and allocator frames are identity-mapped.
        let Some(space) = (unsafe { AddressSpace::load(frames, &image) }) else {
            return ENOMEM;
        };
        let Some(pid) = thread::spawn_user(1, &space, 0, 0, &[capability]) else {
            // SAFETY: never run.
            unsafe { space.destroy(frames) };
            return ENOMEM;
        };
        // Cannot fail: room was checked and interrupts stay masked.
        let _ = system.children.insert(parent, pid as u64, space);
        pid as i64
    })
}

/// Called when any user thread ends.
pub fn finished(pid: u64, outcome: Outcome) {
    with_system(|system| system.children.finish(pid, outcome));
}

/// The wait system call; frees the child's memory once it has ended.
pub fn wait(pid: u64) -> Wait<(), Outcome> {
    let (parent, _) = thread::caller();
    with_system(|system| match system.children.wait(parent, pid) {
        Wait::Done(outcome, space) => {
            if let Some(frames) = system.frames.as_mut() {
                // SAFETY: its only thread has ended and the caller's space is active.
                unsafe { space.destroy(frames) };
            }
            Wait::Done(outcome, ())
        }
        Wait::Running => Wait::Running,
        Wait::NotChild => Wait::NotChild,
    })
}
