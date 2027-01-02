#![no_std]
#![forbid(unsafe_code)]

//! Architecture-independent foundations for Lumina's kernel.
//! No hardware access here: everything in this crate is unit-tested on the host.

pub mod elf;
pub mod framebuffer;
pub mod frames;
pub mod ipc;
pub mod process;
pub mod rtc;
pub mod scheduler;
pub mod shm;
pub mod syscall;

/// Version of the boot information contract understood by this crate.
pub const BOOT_INFO_VERSION: u32 = 4;

/// Values of [`MemoryRegion::kind`].
pub mod memory_kind {
    /// Free RAM.
    pub const USABLE: u32 = 1;
    /// Never touch.
    pub const RESERVED: u32 = 2;
    /// Kernel image, boot information and loader data.
    pub const LOADER: u32 = 3;
    /// Firmware boot memory: still holds the active page tables until the kernel installs its own.
    pub const BOOT_SERVICES: u32 = 4;
    pub const ACPI_RECLAIMABLE: u32 = 5;
    pub const ACPI_NVS: u32 = 6;

    /// Maps a UEFI `EFI_MEMORY_TYPE` value. Unknown types are reserved.
    pub const fn from_uefi(uefi_type: u32) -> u32 {
        match uefi_type {
            1 | 2 => LOADER,
            3 | 4 => BOOT_SERVICES,
            7 => USABLE,
            9 => ACPI_RECLAIMABLE,
            10 => ACPI_NVS,
            _ => RESERVED,
        }
    }
}

/// Basic memory region descriptor supplied by a bootloader.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct MemoryRegion {
    /// Physical start address of the region.
    pub start: u64,
    /// Length of the region in bytes.
    pub length: u64,
    /// Numeric memory kind defined by the boot protocol.
    pub kind: u32,
    /// Reserved for future protocol extensions.
    pub reserved: u32,
}

/// Minimal, versioned information passed from the bootloader.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(C)]
pub struct BootInfo {
    /// ABI version. Must equal BOOT_INFO_VERSION.
    pub version: u32,
    /// Number of valid entries in the memory map.
    pub memory_region_count: u32,
    /// Physical address of the memory-region array.
    pub memory_regions_address: u64,
    /// Linear framebuffer; `address == 0` when the firmware offers none.
    pub framebuffer: framebuffer::FramebufferInfo,
    /// Physical address of the `init` ELF file, 0 if the loader found none.
    pub init_address: u64,
    /// Length of that file in bytes.
    pub init_length: u64,
    /// The program `init` may spawn, same convention.
    pub service_address: u64,
    pub service_length: u64,
    /// The display server, same convention.
    pub display_address: u64,
    pub display_length: u64,
}

impl BootInfo {
    /// Returns whether this structure uses the ABI version supported here.
    pub const fn has_supported_version(&self) -> bool {
        self.version == BOOT_INFO_VERSION
    }
}

#[cfg(test)]
extern crate std;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_current_boot_info_version() {
        let info = BootInfo {
            version: BOOT_INFO_VERSION,
            memory_region_count: 0,
            memory_regions_address: 0,
            framebuffer: framebuffer::FramebufferInfo::NONE,
            init_address: 0,
            init_length: 0,
            service_address: 0,
            service_length: 0,
            display_address: 0,
            display_length: 0,
        };
        assert!(info.has_supported_version());
    }

    #[test]
    fn only_conventional_memory_is_usable() {
        for uefi_type in 0..32 {
            let usable = memory_kind::from_uefi(uefi_type) == memory_kind::USABLE;
            assert_eq!(usable, uefi_type == 7, "UEFI type {uefi_type}");
        }
    }

    #[test]
    fn rejects_unknown_boot_info_version() {
        let info = BootInfo {
            version: BOOT_INFO_VERSION + 1,
            memory_region_count: 0,
            memory_regions_address: 0,
            framebuffer: framebuffer::FramebufferInfo::NONE,
            init_address: 0,
            init_length: 0,
            service_address: 0,
            service_length: 0,
            display_address: 0,
            display_length: 0,
        };
        assert!(!info.has_supported_version());
    }
}
