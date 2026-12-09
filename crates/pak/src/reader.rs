//! Reading the contents of one entry, with the size and CRC-32 checked at the end.

use std::io::{self, Read};

use crate::error::PakError;
use crate::source::Source;

/// A window of the package, read through [`Source`].
pub(crate) struct Window<'a, S: Source> {
    pub(crate) source: &'a S,
    pub(crate) position: u64,
    pub(crate) end: u64,
}

impl<S: Source> Read for Window<'_, S> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let left = self.end.saturating_sub(self.position);
        let want = usize::try_from(left).map_or(buf.len(), |left| left.min(buf.len()));
        if want == 0 {
            return Ok(0);
        }
        let target = buf.get_mut(..want).ok_or(io::ErrorKind::InvalidInput)?;
        self.source.read_at(self.position, target)?;
        self.position += want as u64;
        Ok(want)
    }
}

/// The uncompressed bytes of an entry.
///
/// Reading stops with an `InvalidData` error (holding a [`PakError`]) if the entry
/// produces more or fewer bytes than declared, or if the CRC-32 does not match.
pub struct EntryReader<'a> {
    inner: Box<dyn Read + 'a>,
    name: String,
    expected_size: u64,
    expected_crc: u32,
    produced: u64,
    hasher: crc32fast::Hasher,
}

impl<'a> EntryReader<'a> {
    pub(crate) fn new(
        inner: Box<dyn Read + 'a>,
        name: String,
        expected_size: u64,
        expected_crc: u32,
    ) -> Self {
        Self {
            inner,
            name,
            expected_size,
            expected_crc,
            produced: 0,
            hasher: crc32fast::Hasher::new(),
        }
    }

    fn mismatch(&self) -> io::Error {
        io::Error::new(
            io::ErrorKind::InvalidData,
            PakError::CrcMismatch(self.name.clone()),
        )
    }
}

impl Read for EntryReader<'_> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if buf.is_empty() {
            return Ok(0);
        }
        let left = self.expected_size - self.produced;
        if left == 0 {
            // The declared size is reached: the stream must end here, and the CRC must match.
            let mut probe = [0_u8; 1];
            if self.inner.read(&mut probe)? != 0 {
                return Err(self.mismatch());
            }
            if self.hasher.clone().finalize() != self.expected_crc {
                return Err(self.mismatch());
            }
            return Ok(0);
        }
        let want = usize::try_from(left).map_or(buf.len(), |left| left.min(buf.len()));
        let target = buf.get_mut(..want).ok_or(io::ErrorKind::InvalidInput)?;
        let count = self.inner.read(target)?;
        if count == 0 {
            return Err(self.mismatch());
        }
        let produced = target.get(..count).ok_or(io::ErrorKind::InvalidInput)?;
        self.hasher.update(produced);
        self.produced += count as u64;
        Ok(count)
    }
}
