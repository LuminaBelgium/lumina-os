//! Physical frames and the kernel heap.

use core::alloc::{GlobalAlloc, Layout};
use core::ptr::addr_of_mut;

use linked_list_allocator::LockedHeap;
use lumina_kernel_core::frames::{FrameAllocator, FRAME_SIZE};
use lumina_kernel_core::{memory_kind, MemoryRegion};

use crate::cpu::without_interrupts;

/// One bit per frame of the 4 GiB the kernel maps.
/// shortcut: RAM above 4 GiB is ignored until the mapping covers it.
static mut BITMAP: [u64; 16 * 1024] = [0; 16 * 1024];

const HEAP_SIZE: u64 = 1024 * 1024;

/// The heap lock is held with interrupts masked: a thread preempted while holding it
/// would otherwise leave a higher-priority thread spinning on it for ever.
struct KernelHeap(LockedHeap);

// SAFETY: forwards to `LockedHeap`, which upholds the `GlobalAlloc` contract.
unsafe impl GlobalAlloc for KernelHeap {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: the caller's obligations are passed through unchanged.
        without_interrupts(|| unsafe { self.0.alloc(layout) })
    }

    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        // SAFETY: as above.
        without_interrupts(|| unsafe { self.0.dealloc(pointer, layout) })
    }
}

#[global_allocator]
static HEAP: KernelHeap = KernelHeap(LockedHeap::empty());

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
    unsafe { HEAP.0.lock().init(heap as *mut u8, HEAP_SIZE as usize) };
    frames
}
