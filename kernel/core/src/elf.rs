//! Minimal, strict ELF64 reader for the kernel image (static x86_64 executables).

const PT_LOAD: u32 = 1;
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
}
