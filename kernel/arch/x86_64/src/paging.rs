//! The kernel's own page tables: identity map of the first 4 GiB with W^X.
//!
//! * kernel code is read + execute, read-only data is read-only, everything else is no-execute
//! * page 0 and the page below each kernel stack are unmapped

use core::arch::asm;
use core::ptr::{addr_of, addr_of_mut};

const PRESENT: u64 = 1;
const WRITABLE: u64 = 1 << 1;
const HUGE: u64 = 1 << 7;
const NO_EXECUTE: u64 = 1 << 63;

const PAGE: u64 = 4096;
const HUGE_PAGE: u64 = 2 * 1024 * 1024;

#[repr(C, align(4096))]
struct Table([u64; 512]);
const EMPTY: Table = Table([0; 512]);

static mut PML4: Table = EMPTY;
static mut PDPT: Table = EMPTY;
static mut DIRECTORIES: [Table; 4] = [EMPTY; 4];
/// 4 KiB tables for the first 2 MiB (null page) and for the kernel's 2 MiB block.
static mut SMALL: [Table; 2] = [EMPTY; 2];

extern "C" {
    static __text_start: u8;
    static __rodata_start: u8;
    static __data_start: u8;
    static __stack_guard: u8;
    static __kernel_end: u8;
}

/// Builds the tables and switches to them.
///
/// # Safety
/// Call once on the bootstrap processor, interrupts disabled, while everything the
/// kernel references lies below 4 GiB and is identity-mapped by the firmware.
pub unsafe fn init() {
    let text = core::ptr::addr_of!(__text_start) as u64;
    let rodata = core::ptr::addr_of!(__rodata_start) as u64;
    let data = core::ptr::addr_of!(__data_start) as u64;
    let guard = core::ptr::addr_of!(__stack_guard) as u64;
    let end = core::ptr::addr_of!(__kernel_end) as u64;
    // shortcut: one 2 MiB block for the whole kernel; add tables when it outgrows it.
    assert!(
        text == HUGE_PAGE && end <= 2 * HUGE_PAGE,
        "kernel does not fit its 2 MiB block"
    );

    // SAFETY: single-threaded early boot; the tables are only referenced here.
    let (pml4, pdpt, directories, small) = unsafe {
        (
            &mut *addr_of_mut!(PML4),
            &mut *addr_of_mut!(PDPT),
            &mut *addr_of_mut!(DIRECTORIES),
            &mut *addr_of_mut!(SMALL),
        )
    };
    let table = |t: &Table| t.0.as_ptr() as u64 | PRESENT | WRITABLE;

    for (block, small) in small.iter_mut().enumerate() {
        for (index, entry) in small.0.iter_mut().enumerate() {
            let address = block as u64 * HUGE_PAGE + index as u64 * PAGE;
            let flags = if address == 0 || address == guard {
                0
            } else if (text..rodata).contains(&address) {
                PRESENT
            } else if (rodata..data).contains(&address) {
                PRESENT | NO_EXECUTE
            } else {
                PRESENT | WRITABLE | NO_EXECUTE
            };
            *entry = if flags == 0 { 0 } else { address | flags };
        }
    }
    for (gib, directory) in directories.iter_mut().enumerate() {
        for (index, entry) in directory.0.iter_mut().enumerate() {
            let address = ((gib * 512 + index) as u64) * HUGE_PAGE;
            // MMIO stays uncached through the firmware's MTRRs.
            *entry = address | PRESENT | WRITABLE | HUGE | NO_EXECUTE;
        }
        pdpt.0[gib] = table(directory);
    }
    directories[0].0[0] = table(&small[0]);
    directories[0].0[1] = table(&small[1]);
    pml4.0[0] = table(pdpt);

    // SAFETY: EFER.NXE and CR0.WP only tighten protection; the new tables map the
    // running code, its stack and all kernel data at the same addresses.
    unsafe {
        asm!(
            "mov ecx, 0xc0000080", // IA32_EFER
            "rdmsr",
            "bts eax, 11", // NXE
            "wrmsr",
            "mov {tmp}, cr0",
            "bts {tmp}, 16", // WP: ring 0 honours read-only pages
            "mov cr0, {tmp}",
            "mov cr3, {pml4}",
            tmp = out(reg) _,
            pml4 = in(reg) pml4.0.as_ptr() as u64,
            out("eax") _, out("ecx") _, out("edx") _,
            options(nostack),
        );
    }
}

/// The first PML4 entry: the whole kernel map, without user access.
pub fn kernel_entry() -> u64 {
    // SAFETY: written once by `init`, only read afterwards.
    unsafe { (*addr_of!(PML4)).0[0] }
}

/// CR3 value of the kernel's own address space.
pub fn kernel_root() -> u64 {
    addr_of!(PML4) as u64
}

/// Whether `address` lies in the unmapped page below the boot stack.
pub fn is_boot_stack_guard(address: u64) -> bool {
    let guard = core::ptr::addr_of!(__stack_guard) as u64;
    (guard..guard + PAGE).contains(&address)
}

/// Unmaps one 4 KiB page of the kernel's 2 MiB block, to guard a thread stack.
///
/// # Safety
/// Call after [`init`], on a page that nothing will access again.
pub unsafe fn unmap_kernel_page(address: u64) {
    assert!(
        address.is_multiple_of(PAGE) && (HUGE_PAGE..2 * HUGE_PAGE).contains(&address),
        "not a page of the kernel block"
    );
    // SAFETY: single processor; one aligned entry is cleared and its translation flushed.
    unsafe {
        let table = addr_of_mut!(SMALL[1]);
        (*table).0[((address - HUGE_PAGE) / PAGE) as usize] = 0;
        asm!("invlpg [{}]", in(reg) address, options(nostack));
    }
}

/// Activates the address space `root`.
///
/// # Safety
/// `root` must be a PML4 that maps the kernel as [`init`] does.
pub unsafe fn switch(root: u64) {
    let active: u64;
    // SAFETY: forwarded to the caller; an unchanged CR3 is not reloaded.
    unsafe {
        asm!("mov {}, cr3", out(reg) active, options(nomem, nostack));
        if active != root {
            asm!("mov cr3, {}", in(reg) root, options(nostack));
        }
    }
}
