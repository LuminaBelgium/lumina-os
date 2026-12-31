#![no_std]
#![forbid(unsafe_code)]

//! Architecture-independent foundations for Lumina's kernel.
//! This crate is a compile-checked starting point, not a bootable kernel.

/// Version of the boot information contract understood by this crate.
pub const BOOT_INFO_VERSION: u32 = 1;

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
        };
        assert!(info.has_supported_version());
    }

    #[test]
    fn rejects_unknown_boot_info_version() {
        let info = BootInfo {
            version: BOOT_INFO_VERSION + 1,
            memory_region_count: 0,
            memory_regions_address: 0,
        };
        assert!(!info.has_supported_version());
    }
}
