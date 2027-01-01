//! Lumina UEFI loader: loads `\lumina\kernel.elf`, leaves boot services and jumps to it.
#![no_std]
#![no_main]

extern crate alloc;

use core::mem::size_of;
use core::ptr;

use lumina_kernel_core::framebuffer::{self, FramebufferInfo};
use lumina_kernel_core::{elf, memory_kind, BootInfo, MemoryRegion, BOOT_INFO_VERSION};
use uefi::boot::{self, AllocateType, MemoryType, PAGE_SIZE};
use uefi::mem::memory_map::MemoryMap;
use uefi::prelude::*;
use uefi::proto::console::gop::{GraphicsOutput, PixelFormat};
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
        Ok(loaded) => hand_over(loaded),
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

struct Loaded {
    entry: u64,
    info: *mut BootInfo,
    regions: *mut MemoryRegion,
    framebuffer: FramebufferInfo,
    /// Address and length of `init.elf`, zeros if absent.
    init: (u64, u64),
    service: (u64, u64),
    display: (u64, u64),
}

/// Describes the GOP framebuffer, preferring 1280x800. No display is not an error.
fn graphics() -> Option<FramebufferInfo> {
    let handle = boot::get_handle_for_protocol::<GraphicsOutput>().ok()?;
    let mut gop = boot::open_protocol_exclusive::<GraphicsOutput>(handle).ok()?;
    let preferred = gop
        .modes()
        .find(|mode| mode.info().resolution() == (1280, 800));
    if let Some(mode) = preferred {
        // The current mode stays in place if the switch fails.
        let _ = gop.set_mode(&mode);
    }
    let mode = gop.current_mode_info();
    let format = match mode.pixel_format() {
        PixelFormat::Rgb => framebuffer::FORMAT_RGB,
        PixelFormat::Bgr => framebuffer::FORMAT_BGR,
        // No linear layout the kernel understands.
        PixelFormat::Bitmask | PixelFormat::BltOnly => return None,
    };
    let (width, height) = mode.resolution();
    let mut buffer = gop.frame_buffer();
    Some(FramebufferInfo {
        address: buffer.as_mut_ptr() as u64,
        size: buffer.size() as u64,
        width: width as u32,
        height: height as u32,
        stride: mode.stride() as u32,
        format,
    })
}

/// Copies a user program into loader memory. The kernel validates it.
fn load_program(path: &uefi::CStr16) -> Option<(u64, u64)> {
    let filesystem = boot::get_image_file_system(boot::image_handle()).ok()?;
    let file = uefi::fs::FileSystem::new(filesystem).read(path).ok()?;
    let memory = allocate(
        AllocateType::MaxAddress(HANDOVER_LIMIT),
        MemoryType::LOADER_DATA,
        file.len().max(1),
    )
    .ok()?;
    // SAFETY: a fresh allocation at least as large as the file.
    unsafe { ptr::copy_nonoverlapping(file.as_ptr(), memory, file.len()) };
    Some((memory as u64, file.len() as u64))
}

/// Everything that can fail happens here, while boot services can still report it.
fn load() -> Result<Loaded, &'static str> {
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
    let init = load_program(cstr16!("\\lumina\\init.elf")).unwrap_or((0, 0));
    let service = load_program(cstr16!("\\lumina\\service.elf")).unwrap_or((0, 0));
    let display = load_program(cstr16!("\\lumina\\display.elf")).unwrap_or((0, 0));
    println!("display.elf: {} bytes", display.1);
    println!(
        "init.elf: {} bytes, service.elf: {} bytes",
        init.1, service.1
    );
    // Last, because taking the display may silence the firmware console.
    let framebuffer = graphics().unwrap_or(FramebufferInfo::NONE);
    Ok(Loaded {
        entry: image.entry,
        info: info.cast(),
        regions: regions.cast(),
        framebuffer,
        init,
        service,
        display,
    })
}

fn hand_over(loaded: Loaded) -> ! {
    let Loaded {
        entry,
        info,
        regions,
        framebuffer,
        init,
        service,
        display,
    } = loaded;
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
            framebuffer,
            init_address: init.0,
            init_length: init.1,
            service_address: service.0,
            service_length: service.1,
            display_address: display.0,
            display_length: display.1,
        });
        let entry: KernelEntry = core::mem::transmute(entry as usize);
        entry(info)
    }
}
