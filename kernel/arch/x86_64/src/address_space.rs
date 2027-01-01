//! Per-process page tables. The kernel half (first PML4 entry, supervisor only) is
//! shared; the user window belongs to one process.
//!
//! shortcut: a fixed layout of one code page and one stack page.

use core::arch::asm;
use core::ptr;

use lumina_kernel_core::frames::{FrameAllocator, FRAME_SIZE};
use lumina_kernel_core::syscall::{in_user_window, USER_BASE};

use crate::paging;

const PRESENT: u64 = 1;
const WRITABLE: u64 = 1 << 1;
const USER: u64 = 1 << 2;
const NO_EXECUTE: u64 = 1 << 63;
const ADDRESS: u64 = 0x000f_ffff_ffff_f000;

pub const CODE: u64 = USER_BASE;
/// One page; the pages around it stay unmapped.
pub const STACK: u64 = USER_BASE + 0x1_0000;
pub const STACK_TOP: u64 = STACK + FRAME_SIZE;

/// PML4, PDPT, page directory, page table, code, stack.
const FRAMES: usize = 6;

pub struct AddressSpace {
    frames: [u64; FRAMES],
}

impl AddressSpace {
    /// Maps a copy of `code` read + execute and an empty stack read + write.
    /// `None` if memory runs out, in which case nothing stays allocated.
    ///
    /// # Safety
    /// Call after `paging::init`, with frames that are identity-mapped.
    pub unsafe fn new(allocator: &mut FrameAllocator, code: &[u8]) -> Option<Self> {
        assert!(
            code.len() as u64 <= FRAME_SIZE,
            "user code exceeds one page"
        );
        let mut frames = [0; FRAMES];
        for index in 0..FRAMES {
            let Some(frame) = allocator.allocate(1) else {
                for &frame in &frames[..index] {
                    let _ = allocator.free(frame, 1);
                }
                return None;
            };
            // SAFETY: a fresh identity-mapped frame that nothing else owns.
            unsafe { ptr::write_bytes(frame as *mut u8, 0, FRAME_SIZE as usize) };
            frames[index] = frame;
        }
        let [pml4, pdpt, directory, table, code_frame, stack_frame] = frames;
        let index = |address: u64, shift: u32| (address >> shift) & 511;
        let set = |table: u64, index: u64, value: u64| {
            // SAFETY: `table` is one of the frames above and `index < 512`.
            unsafe { (table as *mut u64).add(index as usize).write(value) };
        };
        let link = PRESENT | WRITABLE | USER;
        set(pml4, 0, paging::kernel_entry());
        set(pml4, index(USER_BASE, 39), pdpt | link);
        set(pdpt, index(USER_BASE, 30), directory | link);
        set(directory, index(USER_BASE, 21), table | link);
        set(table, index(CODE, 12), code_frame | PRESENT | USER);
        set(
            table,
            index(STACK, 12),
            stack_frame | PRESENT | WRITABLE | USER | NO_EXECUTE,
        );
        // SAFETY: the code frame is a whole page and `code` fits in it.
        unsafe { ptr::copy_nonoverlapping(code.as_ptr(), code_frame as *mut u8, code.len()) };
        Some(Self { frames })
    }

    /// Value for CR3.
    pub fn root(&self) -> u64 {
        self.frames[0]
    }

    /// Returns the frames.
    ///
    /// # Safety
    /// No thread may run in this space again, and it must not be the active one.
    pub unsafe fn destroy(self, allocator: &mut FrameAllocator) {
        for frame in self.frames {
            allocator.free(frame, 1).expect("address space frame");
        }
    }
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
