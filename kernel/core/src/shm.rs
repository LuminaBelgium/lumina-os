//! Shared memory bookkeeping: reference-counted regions and the handles naming them.
//! No hardware access: tested on the host.

use crate::syscall::{PAGE_SIZE, USER_BASE};

pub const MAX_REGIONS: usize = 4;
/// Largest region, in pages.
pub const MAX_PAGES: u64 = 16;
pub const MAX_MEMORY_HANDLES: usize = 4;
pub const READ: u8 = 1;
pub const WRITE: u8 = 2;

/// Where the region behind memory handle `n` is mapped: one fixed slot per handle.
pub const WINDOW: u64 = USER_BASE + 0x10_0000;
pub const WINDOW_END: u64 = window_of(MAX_MEMORY_HANDLES);

pub const fn window_of(handle: usize) -> u64 {
    WINDOW + handle as u64 * MAX_PAGES * PAGE_SIZE
}

/// A region and what its holder may do with it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Grant {
    pub region: usize,
    pub rights: u8,
}

#[derive(Clone, Copy)]
struct Region {
    frame: u64,
    pages: u64,
    references: u32,
}

/// Every live region. One reference per handle and per queued message.
pub struct Regions([Option<Region>; MAX_REGIONS]);

impl Regions {
    pub const EMPTY: Self = Self([None; MAX_REGIONS]);

    pub fn is_full(&self) -> bool {
        self.0.iter().all(Option::is_some)
    }

    /// Records `pages` contiguous frames with one reference.
    pub fn insert(&mut self, frame: u64, pages: u64) -> Option<usize> {
        let index = self.0.iter().position(Option::is_none)?;
        self.0[index] = Some(Region {
            frame,
            pages,
            references: 1,
        });
        Some(index)
    }

    /// First frame and page count.
    pub fn get(&self, index: usize) -> Option<(u64, u64)> {
        let region = (*self.0.get(index)?)?;
        Some((region.frame, region.pages))
    }

    pub fn retain(&mut self, index: usize) {
        if let Some(Some(region)) = self.0.get_mut(index) {
            region.references += 1;
        }
    }

    /// Returns the frames to free once the last reference is gone.
    pub fn release(&mut self, index: usize) -> Option<(u64, u64)> {
        let slot = self.0.get_mut(index)?;
        let region = slot.as_mut()?;
        region.references -= 1;
        if region.references > 0 {
            return None;
        }
        slot.take().map(|r| (r.frame, r.pages))
    }
}

/// The memory handles of one thread. A handle is never reused during its life.
#[derive(Clone, Copy)]
pub struct MemoryHandles([Option<Grant>; MAX_MEMORY_HANDLES]);

impl MemoryHandles {
    pub const EMPTY: Self = Self([None; MAX_MEMORY_HANDLES]);

    pub fn is_full(&self) -> bool {
        self.0.iter().all(Option::is_some)
    }

    pub fn insert(&mut self, grant: Grant) -> Option<usize> {
        let index = self.0.iter().position(Option::is_none)?;
        self.0[index] = Some(grant);
        Some(index)
    }

    /// `handle` is hostile.
    pub fn get(&self, handle: u64) -> Option<Grant> {
        *self.0.get(usize::try_from(handle).ok()?)?
    }

    /// A grant to pass on: never more rights than held, and always readable
    /// (the processor has no write-only pages).
    pub fn derive(&self, handle: u64, rights: u64) -> Option<Grant> {
        let held = self.get(handle)?;
        let rights = u8::try_from(rights).ok()?;
        (rights & READ != 0 && rights & !held.rights == 0).then_some(Grant {
            region: held.region,
            rights,
        })
    }

    pub fn grants(&self) -> impl Iterator<Item = &Grant> {
        self.0.iter().flatten()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frames_are_freed_with_the_last_reference() {
        let mut regions = Regions::EMPTY;
        let index = regions.insert(0x1000, 2).unwrap();
        regions.retain(index);
        assert_eq!(regions.release(index), None);
        assert_eq!(regions.release(index), Some((0x1000, 2)));
        assert_eq!(regions.release(index), None);
        assert_eq!(regions.get(index), None);
    }

    #[test]
    fn a_grant_never_widens() {
        let mut handles = MemoryHandles::EMPTY;
        let handle = handles
            .insert(Grant {
                region: 0,
                rights: READ,
            })
            .unwrap() as u64;
        assert!(handles.derive(handle, u64::from(READ)).is_some());
        for rights in [0, WRITE, READ | WRITE, 4] {
            assert_eq!(handles.derive(handle, u64::from(rights)), None);
        }
        assert_eq!(handles.derive(1, u64::from(READ)), None);
        assert_eq!(handles.derive(u64::MAX, u64::from(READ)), None);
    }
}
