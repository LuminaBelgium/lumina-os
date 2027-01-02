//! Per-process page tables. The kernel half (first PML4 entry, supervisor only) is
//! shared; the user window belongs to one process.
//!
//! shortcut: one 2 MiB user window and a single stack page.

use core::arch::asm;
use core::ptr;

use lumina_kernel_core::elf::UserImage;
use lumina_kernel_core::frames::{FrameAllocator, FRAME_SIZE};
use lumina_kernel_core::syscall::{
    in_user_window, DISPLAY_BACK, DISPLAY_CACHE, DISPLAY_FRONT, DISPLAY_MAX_BYTES, USER_BASE,
    USER_STACK,
};

use crate::paging;

const PRESENT: u64 = 1;
const WRITABLE: u64 = 1 << 1;
const USER: u64 = 1 << 2;
const NO_EXECUTE: u64 = 1 << 63;
/// Software bit: the frame belongs to a shared region, not to this space.
const SHARED: u64 = 1 << 9;
const ADDRESS: u64 = 0x000f_ffff_ffff_f000;

pub const CODE: u64 = USER_BASE;

pub struct AddressSpace {
    /// PML4, PDPT, page directory, page table. One table covers the user window.
    tables: [u64; 4],
    entry: u64,
}

const fn index(address: u64, shift: u32) -> usize {
    ((address >> shift) & 511) as usize
}

/// A zeroed identity-mapped frame.
fn zeroed(allocator: &mut FrameAllocator) -> Option<u64> {
    let frame = allocator.allocate(1)?;
    // SAFETY: a fresh identity-mapped frame that nothing else owns.
    unsafe { ptr::write_bytes(frame as *mut u8, 0, FRAME_SIZE as usize) };
    Some(frame)
}

impl AddressSpace {
    /// Maps a copy of `code` read + execute and an empty stack.
    /// `None` if memory runs out, in which case nothing stays allocated.
    ///
    /// # Safety
    /// Call after `paging::init`, with frames that are identity-mapped.
    pub unsafe fn new(allocator: &mut FrameAllocator, code: &[u8]) -> Option<Self> {
        assert!(
            code.len() as u64 <= FRAME_SIZE,
            "user code exceeds one page"
        );
        let mut space = Self::empty(allocator, CODE)?;
        match space.map(allocator, CODE, 0) {
            Some(frame) => {
                // SAFETY: a whole page, and `code` fits in it.
                unsafe { ptr::copy_nonoverlapping(code.as_ptr(), frame as *mut u8, code.len()) };
                Some(space)
            }
            None => {
                // SAFETY: never run.
                unsafe { space.destroy(allocator) };
                None
            }
        }
    }

    /// Maps every segment of a validated program with its own permissions.
    ///
    /// # Safety
    /// As for [`Self::new`].
    pub unsafe fn load(allocator: &mut FrameAllocator, image: &UserImage) -> Option<Self> {
        let mut space = Self::empty(allocator, image.entry)?;
        for segment in image.segments() {
            let mut flags = 0;
            if segment.writable {
                flags |= WRITABLE;
            }
            if !segment.executable {
                flags |= NO_EXECUTE;
            }
            for offset in (0..segment.memory_size).step_by(FRAME_SIZE as usize) {
                let Some(frame) = space.map(allocator, segment.address + offset, flags) else {
                    // SAFETY: never run.
                    unsafe { space.destroy(allocator) };
                    return None;
                };
                let start = (offset as usize).min(segment.data.len());
                let end = (start + FRAME_SIZE as usize).min(segment.data.len());
                let bytes = &segment.data[start..end];
                // SAFETY: at most one page into a fresh frame.
                unsafe { ptr::copy_nonoverlapping(bytes.as_ptr(), frame as *mut u8, bytes.len()) };
            }
        }
        Some(space)
    }

    /// Tables and stack only.
    fn empty(allocator: &mut FrameAllocator, entry: u64) -> Option<Self> {
        let mut tables = [0; 4];
        for i in 0..tables.len() {
            let Some(frame) = zeroed(allocator) else {
                for &frame in &tables[..i] {
                    let _ = allocator.free(frame, 1);
                }
                return None;
            };
            tables[i] = frame;
        }
        let [pml4, pdpt, directory, table] = tables;
        let set = |table: u64, index: usize, value: u64| {
            // SAFETY: `table` is one of the frames above and `index < 512`.
            unsafe { (table as *mut u64).add(index).write(value) };
        };
        let link = PRESENT | WRITABLE | USER;
        set(pml4, 0, paging::kernel_entry());
        set(pml4, index(USER_BASE, 39), pdpt | link);
        set(pdpt, index(USER_BASE, 30), directory | link);
        set(directory, index(USER_BASE, 21), table | link);
        let mut space = Self { tables, entry };
        if space
            .map(allocator, USER_STACK, WRITABLE | NO_EXECUTE)
            .is_none()
        {
            // SAFETY: never run.
            unsafe { space.destroy(allocator) };
            return None;
        }
        Some(space)
    }

    /// Backs one user page with a zeroed frame. `address` lies in the user window.
    fn map(&mut self, allocator: &mut FrameAllocator, address: u64, flags: u64) -> Option<u64> {
        assert!(
            in_user_window(address, FRAME_SIZE),
            "outside the user window"
        );
        // SAFETY: the page table frame of this space, index below 512.
        let slot = unsafe { (self.tables[3] as *mut u64).add(index(address, 12)) };
        // SAFETY: as above.
        assert_eq!(unsafe { slot.read() }, 0, "page mapped twice");
        let frame = zeroed(allocator)?;
        // SAFETY: as above.
        unsafe { slot.write(frame | PRESENT | USER | flags) };
        Some(frame)
    }

    /// Value for CR3.
    pub fn root(&self) -> u64 {
        self.tables[0]
    }

    /// First instruction of the program.
    pub fn entry(&self) -> u64 {
        self.entry
    }

    /// Returns the frames.
    ///
    /// # Safety
    /// No thread may run in this space again, and it must not be the active one.
    pub unsafe fn destroy(self, allocator: &mut FrameAllocator) {
        let [pml4, pdpt, directory, _] = self.tables;
        for i in 0..512 {
            // SAFETY: the page directory frame of this space.
            let table = unsafe { (directory as *const u64).add(i).read() };
            if table & PRESENT == 0 {
                continue;
            }
            let table = table & ADDRESS;
            for j in 0..512 {
                // SAFETY: a page table frame of this space.
                let entry = unsafe { (table as *const u64).add(j).read() };
                if entry & PRESENT != 0 && entry & SHARED == 0 {
                    allocator.free(entry & ADDRESS, 1).expect("user frame");
                }
            }
            allocator.free(table, 1).expect("page table frame");
        }
        for frame in [pml4, pdpt, directory] {
            allocator.free(frame, 1).expect("page table frame");
        }
    }
}

/// Maps `pages` frames of a shared region at `address` in the active user space.
/// Mapping the same region there again changes nothing.
pub fn map_shared(address: u64, frame: u64, pages: u64, writable: bool) {
    assert!(
        in_user_window(address, pages * FRAME_SIZE),
        "outside the window"
    );
    let mut entry: u64;
    // SAFETY: reading CR3 has no side effects.
    unsafe { asm!("mov {}, cr3", out(reg) entry, options(nomem, nostack)) };
    for shift in [39, 30, 21] {
        let slot = (entry & ADDRESS) as *const u64;
        // SAFETY: the three upper tables of the active user space.
        entry = unsafe { slot.add(index(address, shift)).read() };
        assert!(entry & PRESENT != 0, "not a user address space");
    }
    let table = (entry & ADDRESS) as *mut u64;
    let flags = PRESENT | USER | NO_EXECUTE | SHARED | if writable { WRITABLE } else { 0 };
    for page in 0..pages {
        let virtual_address = address + page * FRAME_SIZE;
        // SAFETY: the page table of the window. A not-present entry becoming present
        // needs no TLB flush.
        unsafe {
            table
                .add(index(virtual_address, 12))
                .write((frame + page * FRAME_SIZE) | flags);
        }
    }
}

/// Maps the framebuffer's `pages` and as many fresh back buffer pages into the active
/// user space. `false` if memory runs out; what was mapped is freed with the space.
pub fn map_display(allocator: &mut FrameAllocator, framebuffer: u64, pages: u64) -> bool {
    assert!(pages * FRAME_SIZE <= DISPLAY_MAX_BYTES, "display too large");
    let mut entry: u64;
    // SAFETY: reading CR3 has no side effects.
    unsafe { asm!("mov {}, cr3", out(reg) entry, options(nomem, nostack)) };
    for shift in [39, 30] {
        let slot = (entry & ADDRESS) as *const u64;
        // SAFETY: the upper tables of the active user space.
        entry = unsafe { slot.add(index(DISPLAY_FRONT, shift)).read() };
        assert!(entry & PRESENT != 0, "not a user address space");
    }
    let directory = (entry & ADDRESS) as *mut u64;
    let flags = PRESENT | USER | WRITABLE | NO_EXECUTE;
    for page in 0..pages {
        for (address, physical) in [
            (DISPLAY_FRONT, Some(framebuffer + page * FRAME_SIZE)),
            (DISPLAY_BACK, None),
            (DISPLAY_CACHE, None),
        ] {
            let address = address + page * FRAME_SIZE;
            // SAFETY: the directory of the active space, index below 512.
            let slot = unsafe { directory.add(index(address, 21)) };
            // SAFETY: as above.
            let mut table = unsafe { slot.read() };
            if table & PRESENT == 0 {
                let Some(frame) = zeroed(allocator) else {
                    return false;
                };
                table = frame | PRESENT | WRITABLE | USER;
                // SAFETY: as above.
                unsafe { slot.write(table) };
            }
            let value = match physical {
                // Device memory: never returned to the allocator.
                Some(physical) => physical | flags | SHARED,
                None => match zeroed(allocator) {
                    Some(frame) => frame | flags,
                    None => return false,
                },
            };
            // SAFETY: a page table of this space; not-present becoming present.
            unsafe {
                ((table & ADDRESS) as *mut u64)
                    .add(index(address, 12))
                    .write(value)
            };
        }
    }
    true
}

/// The physical address behind `address` in the active space, if every level of the
/// page tables grants all of `needed`.
fn translate(address: u64, needed: u64) -> Option<u64> {
    let mut entry: u64;
    // SAFETY: reading CR3 has no side effects.
    unsafe { asm!("mov {}, cr3", out(reg) entry, options(nomem, nostack)) };
    for shift in [39, 30, 21, 12] {
        let slot = (entry & ADDRESS) as *const u64;
        // SAFETY: every table reached through user entries is an identity-mapped
        // frame built by `new`, which creates no large pages in the user window.
        entry = unsafe { slot.add(((address >> shift) & 511) as usize).read() };
        if entry & needed != needed {
            return None;
        }
    }
    Some((entry & ADDRESS) | (address & 0xfff))
}

/// Copies user memory of the active space into `buffer`. Fails, copying nothing the
/// caller may use, unless every byte is in the user window and mapped for user access.
pub fn copy_from_user(pointer: u64, buffer: &mut [u8]) -> Result<(), ()> {
    if !in_user_window(pointer, buffer.len() as u64) {
        return Err(());
    }
    for (offset, byte) in buffer.iter_mut().enumerate() {
        let physical = translate(pointer + offset as u64, PRESENT | USER).ok_or(())?;
        // SAFETY: a user page of the active space, reached by its physical address.
        *byte = unsafe { ptr::read_volatile(physical as *const u8) };
    }
    Ok(())
}

/// Copies `bytes` into the active space. Nothing is written unless the process itself
/// could write every byte: the kernel's identity mapping would ignore its protections.
pub fn copy_to_user(pointer: u64, bytes: &[u8]) -> Result<(), ()> {
    if !in_user_window(pointer, bytes.len() as u64) {
        return Err(());
    }
    let needed = PRESENT | USER | WRITABLE;
    for offset in 0..bytes.len() {
        translate(pointer + offset as u64, needed).ok_or(())?;
    }
    for (offset, &byte) in bytes.iter().enumerate() {
        let physical = translate(pointer + offset as u64, needed).ok_or(())?;
        // SAFETY: a writable user page of the active space.
        unsafe { ptr::write_volatile(physical as *mut u8, byte) };
    }
    Ok(())
}
