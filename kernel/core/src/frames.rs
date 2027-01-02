//! Physical page-frame allocator over a caller-supplied bitmap (bit set = free).

pub const FRAME_SIZE: u64 = 4096;
/// Nothing below 1 MiB is ever handed out (firmware and legacy areas).
const LOWEST_FRAME: u64 = 0x10_0000 / FRAME_SIZE;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FrameError {
    /// Unaligned address or range outside the bitmap.
    BadRange,
    /// At least one frame of the range is already free.
    NotAllocated,
}

pub struct FrameAllocator<'a> {
    bitmap: &'a mut [u64],
    free: u64,
}

impl<'a> FrameAllocator<'a> {
    /// Every frame starts as used; describe free RAM with [`Self::add_region`].
    pub fn new(bitmap: &'a mut [u64]) -> Self {
        bitmap.fill(0);
        Self { bitmap, free: 0 }
    }

    pub fn free_frames(&self) -> u64 {
        self.free
    }

    /// Marks the frames lying entirely inside the region as free. Frames beyond
    /// the bitmap's capacity are ignored.
    pub fn add_region(&mut self, start: u64, length: u64) {
        let first = start.div_ceil(FRAME_SIZE).max(LOWEST_FRAME);
        let end = (start.saturating_add(length) / FRAME_SIZE).min(self.capacity());
        for frame in first..end {
            if !self.is_free(frame) {
                self.set(frame, true);
                self.free += 1;
            }
        }
    }

    /// Returns the address of `count` contiguous frames (first fit).
    pub fn allocate(&mut self, count: u64) -> Option<u64> {
        if count == 0 || count > self.free {
            return None;
        }
        // shortcut: linear scan, fine at boot; add a search hint once allocation is hot.
        let mut run = 0;
        for frame in LOWEST_FRAME..self.capacity() {
            run = if self.is_free(frame) { run + 1 } else { 0 };
            if run == count {
                let first = frame + 1 - count;
                (first..=frame).for_each(|frame| self.set(frame, false));
                self.free -= count;
                return Some(first * FRAME_SIZE);
            }
        }
        None
    }

    /// Returns frames obtained from [`Self::allocate`]. Nothing changes on error.
    pub fn free(&mut self, address: u64, count: u64) -> Result<(), FrameError> {
        let first = address / FRAME_SIZE;
        let end = first.checked_add(count).ok_or(FrameError::BadRange)?;
        if !address.is_multiple_of(FRAME_SIZE) || first < LOWEST_FRAME || end > self.capacity() {
            return Err(FrameError::BadRange);
        }
        if (first..end).any(|frame| self.is_free(frame)) {
            return Err(FrameError::NotAllocated);
        }
        (first..end).for_each(|frame| self.set(frame, true));
        self.free += count;
        Ok(())
    }

    fn capacity(&self) -> u64 {
        self.bitmap.len() as u64 * 64
    }

    fn is_free(&self, frame: u64) -> bool {
        self.bitmap[(frame / 64) as usize] & (1 << (frame % 64)) != 0
    }

    fn set(&mut self, frame: u64, free: bool) {
        let (word, bit) = ((frame / 64) as usize, 1 << (frame % 64));
        if free {
            self.bitmap[word] |= bit;
        } else {
            self.bitmap[word] &= !bit;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MIB: u64 = 0x10_0000;

    #[test]
    fn only_whole_frames_above_1_mib_are_free() {
        let mut bitmap = [0; 8]; // 512 frames = 2 MiB
        let mut frames = FrameAllocator::new(&mut bitmap);
        frames.add_region(0, MIB); // entirely low memory
        assert_eq!(frames.free_frames(), 0);
        frames.add_region(MIB + 1, 3 * FRAME_SIZE); // two whole frames inside
        assert_eq!(frames.free_frames(), 2);
        frames.add_region(MIB + FRAME_SIZE, FRAME_SIZE); // overlap: not counted twice
        assert_eq!(frames.free_frames(), 2);
        frames.add_region(2 * MIB - FRAME_SIZE, 100 * FRAME_SIZE); // clipped to capacity
        assert_eq!(frames.free_frames(), 3);
        frames.add_region(u64::MAX - 1, u64::MAX); // must not overflow
        assert_eq!(frames.free_frames(), 3);
    }

    #[test]
    fn allocates_contiguous_runs_and_reports_exhaustion() {
        let mut bitmap = [0; 8];
        let mut frames = FrameAllocator::new(&mut bitmap);
        frames.add_region(MIB, FRAME_SIZE);
        frames.add_region(MIB + 2 * FRAME_SIZE, 3 * FRAME_SIZE);
        assert_eq!(frames.allocate(0), None);
        assert_eq!(frames.allocate(4), None); // 4 free, but not contiguous
        assert_eq!(frames.allocate(3), Some(MIB + 2 * FRAME_SIZE));
        assert_eq!(frames.allocate(1), Some(MIB));
        assert_eq!(frames.allocate(1), None);
        assert_eq!(frames.free_frames(), 0);
    }

    #[test]
    fn rejects_bad_and_double_frees() {
        let mut bitmap = [0; 8];
        let mut frames = FrameAllocator::new(&mut bitmap);
        frames.add_region(MIB, 2 * FRAME_SIZE);
        let address = frames.allocate(2).unwrap();
        assert_eq!(frames.free(address + 1, 1), Err(FrameError::BadRange));
        assert_eq!(frames.free(0, 1), Err(FrameError::BadRange));
        assert_eq!(frames.free(address, u64::MAX), Err(FrameError::BadRange));
        assert_eq!(frames.free(address, 2), Ok(()));
        assert_eq!(frames.free(address, 2), Err(FrameError::NotAllocated));
        assert_eq!(frames.free_frames(), 2);
    }
}
