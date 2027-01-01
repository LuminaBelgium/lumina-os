//! Lumina UEFI loader: loads `\lumina\kernel.elf`, leaves boot services and jumps to it.
#![no_std]
#![no_main]

extern crate alloc;

use core::mem::size_of;
use core::ptr;

use lumina_kernel_core::{elf, memory_kind, BootInfo, MemoryRegion, BOOT_INFO_VERSION};
use uefi::boot::{self, AllocateType, MemoryType, PAGE_SIZE};
use uefi::mem::memory_map::MemoryMap;
use uefi::prelude::*;
use uefi::{cstr16, println, system};

/// The kernel identity-maps the first 4 GiB only.
const HANDOVER_LIMIT: u64 = 0xffff_ffff;
/// Capacity of the region array handed to the kernel.
const MAX_REGIONS: usize = 1024;

/// Kernel entry convention: System V AMD64, `rdi` = physical address of `BootInfo`.
type KernelEntry = unsafe extern "sysv64" fn(*const BootInfo) -> !;

#[entry]
fn main() -> Status {
    if uefi::helpers::init().is_err() {
        return Status::ABORTED;
    }
    println!("LUMINA OS");
    println!("Bootloader initialized");
    println!("Architecture: x86_64");
    println!("Firmware: UEFI");
    println!(
        "Firmware vendor: {} (revision {:#x})",
        system::firmware_vendor(),
        system::firmware_revision()
    );

    match load() {
        Ok((entry, info, regions)) => hand_over(entry, info, regions),
        Err(reason) => {
            println!("BOOT ERROR: {reason}");
            // Leave the message readable before returning to the firmware.
            boot::stall(core::time::Duration::from_secs(5));
            Status::LOAD_ERROR
        }
    }
}

fn allocate(kind: AllocateType, ty: MemoryType, bytes: usize) -> Result<*mut u8, &'static str> {
    boot::allocate_pages(kind, ty, bytes.div_ceil(PAGE_SIZE))
        .map(|pointer| pointer.as_ptr())
        .map_err(|_| "page allocation failed")
}

/// Everything that can fail happens here, while boot services can still report it.
fn load() -> Result<(u64, *mut BootInfo, *mut MemoryRegion), &'static str> {
    let map = boot::memory_map(MemoryType::LOADER_DATA).map_err(|_| "cannot read memory map")?;
    println!("Memory map acquired ({} entries)", map.len());
    drop(map);

    println!("Kernel loading...");
    let filesystem = boot::get_image_file_system(boot::image_handle())
        .map_err(|_| "cannot open the boot volume")?;
    let file = uefi::fs::FileSystem::new(filesystem)
        .read(cstr16!("\\lumina\\kernel.elf"))
        .map_err(|_| "cannot read \\lumina\\kernel.elf")?;
    let image = elf::Image::parse(&file).map_err(|error| {
        println!("ELF error: {error:?}");
        "invalid kernel image"
    })?;

    let base = image.start & !(PAGE_SIZE as u64 - 1);
    let span = usize::try_from(image.end - base).map_err(|_| "kernel too large")?;
    let memory = allocate(AllocateType::Address(base), MemoryType::LOADER_CODE, span)?;
    // SAFETY: the firmware just gave us exactly this physical range (identity-mapped),
    // and `elf::Image` guarantees each segment lies within `start..end`.
    unsafe {
        ptr::write_bytes(memory, 0, span);
        for segment in image.segments() {
            ptr::copy_nonoverlapping(
                segment.data.as_ptr(),
                memory.add((segment.address - base) as usize),
                segment.data.len(),
            );
        }
    }
    println!("Kernel loaded at {base:#x}, entry {:#x}", image.entry);

    let info = allocate(
        AllocateType::MaxAddress(HANDOVER_LIMIT),
        MemoryType::LOADER_DATA,
        size_of::<BootInfo>(),
    )?;
    let regions = allocate(
        AllocateType::MaxAddress(HANDOVER_LIMIT),
        MemoryType::LOADER_DATA,
        MAX_REGIONS * size_of::<MemoryRegion>(),
    )?;
    Ok((image.entry, info.cast(), regions.cast()))
}

fn hand_over(entry: u64, info: *mut BootInfo, regions: *mut MemoryRegion) -> ! {
    println!("Leaving boot services");
    // SAFETY: no boot-services resource is used after this call.
    let map = unsafe { boot::exit_boot_services(None) };

    let mut count = 0;
    for descriptor in map.entries() {
        // Dropping entries would hide reserved memory from the kernel: stop instead.
        assert!(count < MAX_REGIONS, "memory map too large");
        let region = MemoryRegion {
            start: descriptor.phys_start,
            length: descriptor.page_count * PAGE_SIZE as u64,
            kind: memory_kind::from_uefi(descriptor.ty.0),
            reserved: 0,
        };
        // SAFETY: `count < MAX_REGIONS`, the capacity of `regions`.
        unsafe { regions.add(count).write(region) };
        count += 1;
    }

    // SAFETY: `info` is a page-aligned allocation; `entry` was validated to be inside
    // the loaded image, which follows the `KernelEntry` convention.
    unsafe {
        info.write(BootInfo {
            version: BOOT_INFO_VERSION,
            memory_region_count: count as u32,
            memory_regions_address: regions as u64,
        });
        let entry: KernelEntry = core::mem::transmute(entry as usize);
        entry(info)
    }
}
