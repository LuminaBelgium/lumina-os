//! Minimal, strict ELF64 reader for the kernel image (static x86_64 executables).

use crate::syscall::{PAGE_SIZE, USER_BASE, USER_END, USER_STACK, USER_STACK_TOP};

use crate::shm;

const PT_LOAD: u32 = 1;
const PT_DYNAMIC: u32 = 2;
const PT_INTERP: u32 = 3;
const HEADER_LEN: usize = 64;
const PHDR_LEN: usize = 56;
/// Lowest physical address a kernel segment may use.
pub const MIN_LOAD_ADDRESS: u64 = 0x10_0000;
/// Largest physical span a kernel image may cover.
pub const MAX_IMAGE_SPAN: u64 = 64 * 1024 * 1024;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ElfError {
    Truncated,
    BadMagic,
    Unsupported,
    BadSegment,
    BadEntry,
}

/// One loadable segment: copy `data` to `address`, zero the rest up to `memory_size`.
#[derive(Clone, Copy, Debug)]
pub struct Segment<'a> {
    pub address: u64,
    pub memory_size: u64,
    pub data: &'a [u8],
}

/// A validated kernel image.
#[derive(Debug)]
pub struct Image<'a> {
    bytes: &'a [u8],
    table: usize,
    count: usize,
    pub entry: u64,
    /// Lowest segment address.
    pub start: u64,
    /// One past the highest segment byte.
    pub end: u64,
}

fn field<const N: usize>(bytes: &[u8], offset: usize) -> Result<[u8; N], ElfError> {
    offset
        .checked_add(N)
        .and_then(|end| bytes.get(offset..end))
        .and_then(|slice| slice.try_into().ok())
        .ok_or(ElfError::Truncated)
}

fn u16_at(b: &[u8], o: usize) -> Result<u16, ElfError> {
    field(b, o).map(u16::from_le_bytes)
}
fn u32_at(b: &[u8], o: usize) -> Result<u32, ElfError> {
    field(b, o).map(u32::from_le_bytes)
}
fn u64_at(b: &[u8], o: usize) -> Result<u64, ElfError> {
    field(b, o).map(u64::from_le_bytes)
}

/// Checks the file header; returns entry point, program header offset and count.
fn header(bytes: &[u8]) -> Result<(u64, usize, usize), ElfError> {
    if bytes.len() < HEADER_LEN {
        return Err(ElfError::Truncated);
    }
    if &bytes[..4] != b"\x7fELF" {
        return Err(ElfError::BadMagic);
    }
    // 64-bit, little endian, ET_EXEC, EM_X86_64.
    if bytes[4] != 2
        || bytes[5] != 1
        || u16_at(bytes, 16)? != 2
        || u16_at(bytes, 18)? != 0x3e
        || usize::from(u16_at(bytes, 54)?) != PHDR_LEN
    {
        return Err(ElfError::Unsupported);
    }
    let entry = u64_at(bytes, 24)?;
    let table = usize::try_from(u64_at(bytes, 32)?).map_err(|_| ElfError::Truncated)?;
    let count = usize::from(u16_at(bytes, 56)?);
    if table
        .checked_add(count * PHDR_LEN)
        .is_none_or(|end| end > bytes.len())
    {
        return Err(ElfError::Truncated);
    }
    Ok((entry, table, count))
}

fn segment_at(bytes: &[u8], header: usize) -> Result<Option<Segment<'_>>, ElfError> {
    if u32_at(bytes, header)? != PT_LOAD {
        return Ok(None);
    }
    let offset = usize::try_from(u64_at(bytes, header + 8)?).map_err(|_| ElfError::BadSegment)?;
    let virtual_address = u64_at(bytes, header + 16)?;
    let address = u64_at(bytes, header + 24)?;
    let file_size = u64_at(bytes, header + 32)?;
    let memory_size = u64_at(bytes, header + 40)?;
    // The kernel runs identity-mapped, so both addresses must agree.
    if virtual_address != address || file_size > memory_size {
        return Err(ElfError::BadSegment);
    }
    let file_size = usize::try_from(file_size).map_err(|_| ElfError::BadSegment)?;
    let data = offset
        .checked_add(file_size)
        .and_then(|end| bytes.get(offset..end))
        .ok_or(ElfError::Truncated)?;
    Ok(Some(Segment {
        address,
        memory_size,
        data,
    }))
}

impl<'a> Image<'a> {
    pub fn parse(bytes: &'a [u8]) -> Result<Self, ElfError> {
        let (entry, table, count) = header(bytes)?;

        let (mut start, mut end, mut entry_loaded) = (u64::MAX, 0u64, false);
        for index in 0..count {
            let Some(segment) = segment_at(bytes, table + index * PHDR_LEN)? else {
                continue;
            };
            let segment_end = segment
                .address
                .checked_add(segment.memory_size)
                .ok_or(ElfError::BadSegment)?;
            if segment.address < MIN_LOAD_ADDRESS {
                return Err(ElfError::BadSegment);
            }
            start = start.min(segment.address);
            end = end.max(segment_end);
            entry_loaded |= entry >= segment.address && entry < segment_end;
        }
        if !entry_loaded {
            return Err(ElfError::BadEntry);
        }
        if end - start > MAX_IMAGE_SPAN {
            return Err(ElfError::BadSegment);
        }
        Ok(Self {
            bytes,
            table,
            count,
            entry,
            start,
            end,
        })
    }

    pub fn segments(&self) -> impl Iterator<Item = Segment<'a>> + '_ {
        (0..self.count)
            .filter_map(|index| segment_at(self.bytes, self.table + index * PHDR_LEN).ok()?)
    }
}

/// Most loadable segments, and pages, a user program may have.
const MAX_USER_SEGMENTS: usize = 8;
/// Up to the shared memory window: the display server carries its fonts and images.
const MAX_USER_PAGES: u64 = 224;

#[derive(Clone, Copy, Debug)]
pub struct UserSegment<'a> {
    pub address: u64,
    pub memory_size: u64,
    pub data: &'a [u8],
    pub writable: bool,
    pub executable: bool,
}

/// A validated static user executable. Every segment is page aligned, inside the user
/// window, clear of the stack and its guard pages, never writable and executable.
#[derive(Debug)]
pub struct UserImage<'a> {
    segments: [Option<UserSegment<'a>>; MAX_USER_SEGMENTS],
    pub entry: u64,
}

impl<'a> UserImage<'a> {
    pub fn parse(bytes: &'a [u8]) -> Result<Self, ElfError> {
        let (entry, table, count) = header(bytes)?;
        let mut segments = [None; MAX_USER_SEGMENTS];
        let (mut used, mut pages, mut entry_ok) = (0, 0u64, false);
        for index in 0..count {
            let at = table + index * PHDR_LEN;
            match u32_at(bytes, at)? {
                PT_LOAD => {}
                PT_DYNAMIC | PT_INTERP => return Err(ElfError::Unsupported),
                _ => continue,
            }
            let flags = u32_at(bytes, at + 4)?;
            let offset =
                usize::try_from(u64_at(bytes, at + 8)?).map_err(|_| ElfError::BadSegment)?;
            let address = u64_at(bytes, at + 16)?;
            let file_size = u64_at(bytes, at + 32)?;
            let memory_size = u64_at(bytes, at + 40)?;
            if memory_size == 0 && file_size == 0 {
                continue;
            }
            let end = address
                .checked_add(memory_size)
                .ok_or(ElfError::BadSegment)?;
            let below = address >= USER_BASE && end <= USER_STACK - PAGE_SIZE;
            let above = address >= USER_STACK_TOP + PAGE_SIZE && end <= USER_END;
            // The shared memory window belongs to the kernel.
            let shared = address < shm::WINDOW_END && end > shm::WINDOW;
            let (writable, executable) = (flags & 2 != 0, flags & 1 != 0);
            if file_size > memory_size
                || !address.is_multiple_of(PAGE_SIZE)
                || !(below || above)
                || shared
                || (writable && executable)
            {
                return Err(ElfError::BadSegment);
            }
            let page_end = end.next_multiple_of(PAGE_SIZE);
            pages += (page_end - address) / PAGE_SIZE;
            let overlaps = segments.iter().flatten().any(|s: &UserSegment| {
                address < (s.address + s.memory_size).next_multiple_of(PAGE_SIZE)
                    && s.address < page_end
            });
            if overlaps || used == MAX_USER_SEGMENTS || pages > MAX_USER_PAGES {
                return Err(ElfError::BadSegment);
            }
            let size = usize::try_from(file_size).map_err(|_| ElfError::BadSegment)?;
            let data = offset
                .checked_add(size)
                .and_then(|end| bytes.get(offset..end))
                .ok_or(ElfError::Truncated)?;
            entry_ok |= executable && entry >= address && entry < end;
            segments[used] = Some(UserSegment {
                address,
                memory_size,
                data,
                writable,
                executable,
            });
            used += 1;
        }
        if !entry_ok {
            return Err(ElfError::BadEntry);
        }
        Ok(Self { segments, entry })
    }

    pub fn segments(&self) -> impl Iterator<Item = &UserSegment<'a>> {
        self.segments.iter().flatten()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::vec::Vec;

    /// One PT_LOAD segment at 2 MiB: 4 file bytes, 16 bytes in memory.
    fn sample() -> Vec<u8> {
        let mut b = std::vec![0u8; HEADER_LEN + PHDR_LEN + 4];
        b[..6].copy_from_slice(b"\x7fELF\x02\x01");
        let mut put =
            |o: usize, v: u64, n: usize| b[o..o + n].copy_from_slice(&v.to_le_bytes()[..n]);
        put(16, 2, 2);
        put(18, 0x3e, 2);
        put(24, 0x20_0000, 8);
        put(32, 64, 8);
        put(54, 56, 2);
        put(56, 1, 2);
        put(64, 1, 4);
        put(72, 120, 8);
        put(80, 0x20_0000, 8);
        put(88, 0x20_0000, 8);
        put(96, 4, 8);
        put(104, 16, 8);
        b
    }

    fn with(offset: usize, value: u64) -> Result<(), ElfError> {
        let mut b = sample();
        b[offset..offset + 8].copy_from_slice(&value.to_le_bytes());
        Image::parse(&b).map(|_| ())
    }

    #[test]
    fn parses_a_valid_image() {
        let bytes = sample();
        let image = Image::parse(&bytes).unwrap();
        assert_eq!((image.start, image.end), (0x20_0000, 0x20_0010));
        assert_eq!(image.segments().count(), 1);
        assert_eq!(image.segments().next().unwrap().data.len(), 4);
    }

    #[test]
    fn rejects_hostile_images() {
        assert_eq!(Image::parse(&[0; 10]).unwrap_err(), ElfError::Truncated);
        assert_eq!(Image::parse(&[0; 64]).unwrap_err(), ElfError::BadMagic);
        assert_eq!(with(24, 0x30_0000), Err(ElfError::BadEntry));
        assert_eq!(with(32, u64::MAX), Err(ElfError::Truncated));
        assert_eq!(with(72, u64::MAX), Err(ElfError::Truncated)); // file offset
        assert_eq!(with(88, 0x1000), Err(ElfError::BadSegment)); // paddr != vaddr
        assert_eq!(with(96, 32), Err(ElfError::BadSegment)); // filesz > memsz
        assert_eq!(with(104, u64::MAX), Err(ElfError::BadSegment));
        assert_eq!(with(104, MAX_IMAGE_SPAN + 1), Err(ElfError::BadSegment));
    }

    /// One R+X segment at the start of the user window.
    fn user(flags: u64, address: u64, memory_size: u64) -> Result<u64, ElfError> {
        let mut b = sample();
        for (offset, value, size) in [
            (24, address, 8),
            (68, flags, 4),
            (80, address, 8),
            (104, memory_size, 8),
        ] {
            b[offset..offset + size].copy_from_slice(&value.to_le_bytes()[..size]);
        }
        UserImage::parse(&b).map(|image| image.entry)
    }

    #[test]
    fn user_programs_are_confined() {
        assert_eq!(user(5, USER_BASE, 16), Ok(USER_BASE));
        assert_eq!(user(7, USER_BASE, 16), Err(ElfError::BadSegment)); // W+X
        assert_eq!(user(5, 0x20_0000, 16), Err(ElfError::BadSegment)); // kernel
        assert_eq!(user(5, USER_BASE + 8, 16), Err(ElfError::BadSegment)); // unaligned
        assert_eq!(user(5, USER_STACK, 16), Err(ElfError::BadSegment));
        assert_eq!(user(5, USER_BASE, 0x1_0000), Err(ElfError::BadSegment)); // guard page
        assert_eq!(user(5, USER_END, 16), Err(ElfError::BadSegment));
        assert_eq!(user(5, shm::WINDOW, 16), Err(ElfError::BadSegment));
        assert_eq!(user(5, USER_BASE, u64::MAX), Err(ElfError::BadSegment));
        assert_eq!(user(4, USER_BASE, 16), Err(ElfError::BadEntry)); // not executable
    }
}
