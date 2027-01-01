//! Physical frames and the kernel heap.

use core::ptr::addr_of_mut;

use linked_list_allocator::LockedHeap;
use lumina_kernel_core::frames::{FrameAllocator, FRAME_SIZE};
use lumina_kernel_core::{memory_kind, MemoryRegion};

/// One bit per frame of the 4 GiB the kernel maps.
/// shortcut: RAM above 4 GiB is ignored until the mapping covers it.
static mut BITMAP: [u64; 16 * 1024] = [0; 16 * 1024];

const HEAP_SIZE: u64 = 1024 * 1024;

/// Interrupt handlers must not allocate: the lock is not interrupt-safe.
#[global_allocator]
static HEAP: LockedHeap = LockedHeap::empty();

/// Builds the frame allocator from the firmware map and carves the heap out of it.
///
/// # Safety
/// Call once, after paging is set up, with the regions reported by the loader.
pub unsafe fn init(regions: &[MemoryRegion]) -> FrameAllocator<'static> {
    // SAFETY: called once, so this is the only reference to BITMAP.
    let mut frames = FrameAllocator::new(unsafe { &mut *addr_of_mut!(BITMAP) });
    for region in regions {
        if region.kind == memory_kind::USABLE {
            frames.add_region(region.start, region.length);
        }
    }
    let heap = frames
        .allocate(HEAP_SIZE / FRAME_SIZE)
        .expect("no memory for the kernel heap");
    // SAFETY: free, identity-mapped, writable frames that nothing else owns.
    unsafe { HEAP.lock().init(heap as *mut u8, HEAP_SIZE as usize) };
    frames
}
