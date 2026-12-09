//! Parsing of the ZIP structure with the strict rules of sections 3 and 4 of
//! `docs/pak-format.md`.

use std::collections::{HashMap, HashSet};
use std::io::Read;

use flate2::read::DeflateDecoder;

use crate::error::PakError;
use crate::limits::Policy;
use crate::name;
use crate::reader::{EntryReader, Window};
use crate::source::Source;

const EOCD_SIGNATURE: u32 = 0x0605_4b50;
const EOCD_SIZE: u64 = 22;
const CENTRAL_SIGNATURE: u32 = 0x0201_4b50;
const CENTRAL_SIZE: usize = 46;
const LOCAL_SIGNATURE: u32 = 0x0403_4b50;
const LOCAL_SIZE: usize = 30;
/// How far back from the end record a second end record is looked for.
const EOCD_SCAN: u64 = 64 * 1024;
/// Longest `extra` field of an entry.
const MAX_EXTRA: usize = 64;
/// Flag bits accepted: the two deflate option bits and the UTF-8 name bit.
const ALLOWED_FLAGS: u16 = 0b0000_1000_0000_0110;
/// Extra field types accepted: extended timestamp and Unix owner.
const ALLOWED_EXTRA_TYPES: [u16; 2] = [0x5455, 0x7875];
const SIGNING_MAGIC: &[u8; 16] = b"LUANA PAK SIG 01";
/// Largest `package.json` read by [`Pak::manifest`].
const MAX_MANIFEST: u64 = 1024 * 1024;
/// Id of the signature pair in the signing block.
pub const SIGNATURE_PAIR_ID: u32 = 0x4C53_4731;

const STORED: u16 = 0;
const DEFLATED: u16 = 8;

fn le16(bytes: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([bytes[at], bytes[at + 1]])
}

fn le32(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]])
}

fn le64(bytes: &[u8], at: usize) -> u64 {
    let mut raw = [0_u8; 8];
    raw.copy_from_slice(&bytes[at..at + 8]);
    u64::from_le_bytes(raw)
}

#[derive(Debug, Clone)]
struct EntryInfo {
    name: String,
    method: u16,
    crc: u32,
    compressed: u64,
    size: u64,
    extra_len: usize,
    local_offset: u64,
    data_offset: u64,
    is_dir: bool,
}

/// The signing block between the entries and the central directory.
///
/// Only its structure is checked here; the signature itself is verified later.
#[derive(Debug, Clone)]
pub struct SigningBlock {
    /// Offset of the block in the package.
    pub offset: u64,
    /// Size of the block in bytes, size fields and magic included.
    pub length: u64,
    /// Offset and length of the value of the signature pair.
    pub signature: (u64, u64),
}

/// An opened package whose structure has been checked.
#[derive(Debug)]
pub struct Pak<S: Source> {
    source: S,
    entries: Vec<EntryInfo>,
    index: HashMap<String, usize>,
    signing: Option<SigningBlock>,
    entries_end: u64,
    directory_offset: u64,
}

/// One entry of a package.
#[derive(Debug, Clone, Copy)]
pub struct Entry<'a, S: Source> {
    pak: &'a Pak<S>,
    info: &'a EntryInfo,
}

impl<S: Source> Pak<S> {
    /// Opens a package with the limits of the specification.
    pub fn open(source: S) -> Result<Self, PakError> {
        Self::open_with(source, &Policy::default())
    }

    /// Opens a package with the given limits.
    pub fn open_with(source: S, policy: &Policy) -> Result<Self, PakError> {
        let total = source.size();
        if total > policy.max_pak_size {
            return Err(PakError::LimitExceeded("archive size"));
        }
        if total < EOCD_SIZE {
            return Err(PakError::Malformed("too short"));
        }
        let (count, directory_offset, directory_size, eocd_offset) = read_eocd(&source)?;
        let directory = read_directory(&source, policy, directory_offset, directory_size)?;
        let mut entries = parse_central(&directory, count, policy)?;

        // The block, if any, sits right before the central directory.
        let signing = find_signing_block(&source, directory_offset)?;
        let entries_end = signing
            .as_ref()
            .map_or(directory_offset, |block| block.offset);
        if directory_offset + directory_size != eocd_offset {
            return Err(PakError::Malformed("data between directory and end record"));
        }

        check_local_entries(&source, &mut entries, entries_end)?;
        check_names_and_limits(&entries, policy, total)?;
        let index = entries
            .iter()
            .enumerate()
            .map(|(position, info)| (info.name.clone(), position))
            .collect();
        Ok(Self {
            source,
            entries,
            index,
            signing,
            entries_end,
            directory_offset,
        })
    }

    /// The signing block, if the package has one.
    pub fn signing_block(&self) -> Option<&SigningBlock> {
        self.signing.as_ref()
    }

    /// Where the entries end, which is where the signing block or the directory starts.
    pub fn entries_end(&self) -> u64 {
        self.entries_end
    }

    /// Where the central directory starts.
    pub(crate) fn directory_offset(&self) -> u64 {
        self.directory_offset
    }

    /// The package bytes.
    pub fn source(&self) -> &S {
        &self.source
    }

    /// All entries, in the order they are stored.
    pub fn entries(&self) -> impl Iterator<Item = Entry<'_, S>> {
        self.entries.iter().map(|info| Entry { pak: self, info })
    }

    /// The entry with this exact name (directories end with `/`).
    pub fn entry(&self, name: &str) -> Option<Entry<'_, S>> {
        let info = self.entries.get(*self.index.get(name)?)?;
        Some(Entry { pak: self, info })
    }

    /// The bytes of `package.json`, which must be at the root.
    pub fn manifest(&self) -> Result<Vec<u8>, PakError> {
        let entry = self.entry("package.json").ok_or(PakError::NoManifest)?;
        if entry.size() > MAX_MANIFEST {
            return Err(PakError::LimitExceeded("package.json size"));
        }
        let mut bytes = Vec::new();
        entry
            .reader()
            .read_to_end(&mut bytes)
            .map_err(entry_error)?;
        Ok(bytes)
    }
}

/// Turns the error of an entry read back into a [`PakError`].
fn entry_error(err: std::io::Error) -> PakError {
    if err.kind() == std::io::ErrorKind::InvalidData {
        match err.into_inner().map(|inner| inner.downcast::<PakError>()) {
            Some(Ok(pak_error)) => *pak_error,
            _ => PakError::Malformed("compressed data is not valid"),
        }
    } else {
        PakError::Io(err)
    }
}

impl<'a, S: Source> Entry<'a, S> {
    /// The name, with a trailing `/` for a directory.
    pub fn name(&self) -> &'a str {
        &self.info.name
    }

    /// Uncompressed size in bytes.
    pub fn size(&self) -> u64 {
        self.info.size
    }

    /// Whether this is a directory entry.
    pub fn is_dir(&self) -> bool {
        self.info.is_dir
    }

    /// The uncompressed contents; the size and CRC-32 are checked when they end.
    pub fn reader(&self) -> EntryReader<'a> {
        let window = Window {
            source: &self.pak.source,
            position: self.info.data_offset,
            end: self.info.data_offset + self.info.compressed,
        };
        let inner: Box<dyn Read + 'a> = if self.info.method == DEFLATED {
            Box::new(DeflateDecoder::new(window))
        } else {
            Box::new(window)
        };
        EntryReader::new(inner, self.info.name.clone(), self.info.size, self.info.crc)
    }

    /// Offset and length of the bytes in the package, when the entry is stored
    /// uncompressed and can be used straight from the file.
    pub fn stored_range(&self) -> Option<(u64, u64)> {
        (self.info.method == STORED).then_some((self.info.data_offset, self.info.compressed))
    }
}

fn read_exact<S: Source>(source: &S, offset: u64, len: usize) -> Result<Vec<u8>, PakError> {
    let mut buf = vec![0_u8; len];
    source.read_at(offset, &mut buf)?;
    Ok(buf)
}

/// Reads the end record: it must be the last 22 bytes, and be the only one.
fn read_eocd<S: Source>(source: &S) -> Result<(usize, u64, u64, u64), PakError> {
    let total = source.size();
    let eocd_offset = total - EOCD_SIZE;
    let eocd = read_exact(source, eocd_offset, EOCD_SIZE as usize)?;
    if le32(&eocd, 0) != EOCD_SIGNATURE {
        return Err(PakError::Malformed(
            "no end record at the end (comment not allowed)",
        ));
    }
    if le16(&eocd, 20) != 0 {
        return Err(PakError::Malformed("archive comment"));
    }
    let (disk, directory_disk) = (le16(&eocd, 4), le16(&eocd, 6));
    let (on_disk, count) = (le16(&eocd, 8), le16(&eocd, 10));
    let (size, offset) = (le32(&eocd, 12), le32(&eocd, 16));
    if disk != 0 || directory_disk != 0 || on_disk != count {
        return Err(PakError::Malformed("multi-disk archive"));
    }
    if count == 0xFFFF || size == u32::MAX || offset == u32::MAX {
        return Err(PakError::Malformed("ZIP64 is not accepted"));
    }
    // A second end record earlier would give a second reading to other tools.
    let scan_start = eocd_offset.saturating_sub(EOCD_SCAN);
    let window = read_exact(source, scan_start, (eocd_offset - scan_start) as usize)?;
    if window
        .windows(4)
        .any(|word| word == EOCD_SIGNATURE.to_le_bytes())
    {
        return Err(PakError::Malformed("more than one end record"));
    }
    Ok((
        usize::from(count),
        u64::from(offset),
        u64::from(size),
        eocd_offset,
    ))
}

fn read_directory<S: Source>(
    source: &S,
    policy: &Policy,
    offset: u64,
    size: u64,
) -> Result<Vec<u8>, PakError> {
    let most = policy.max_entries as u64 * (CENTRAL_SIZE as u64 + 1024 + MAX_EXTRA as u64);
    if size > most {
        return Err(PakError::LimitExceeded("central directory size"));
    }
    if offset
        .checked_add(size)
        .is_none_or(|end| end > source.size())
    {
        return Err(PakError::Malformed("central directory outside the file"));
    }
    read_exact(source, offset, size as usize)
}

/// Checks that an `extra` field is a clean chain of known, small fields.
fn check_extra(extra: &[u8]) -> Result<(), PakError> {
    let mut at = 0;
    while at < extra.len() {
        if extra.len() - at < 4 {
            return Err(PakError::Malformed("extra field is cut"));
        }
        let (kind, len) = (le16(extra, at), usize::from(le16(extra, at + 2)));
        if !ALLOWED_EXTRA_TYPES.contains(&kind) {
            return Err(PakError::Malformed("extra field type not accepted"));
        }
        at += 4 + len;
        if at > extra.len() {
            return Err(PakError::Malformed("extra field is cut"));
        }
    }
    Ok(())
}

fn parse_central(
    directory: &[u8],
    count: usize,
    policy: &Policy,
) -> Result<Vec<EntryInfo>, PakError> {
    if count > policy.max_entries {
        return Err(PakError::LimitExceeded("number of entries"));
    }
    let mut entries = Vec::with_capacity(count);
    let mut at = 0;
    while at < directory.len() {
        let header = directory
            .get(at..at + CENTRAL_SIZE)
            .ok_or(PakError::Malformed("central directory is cut"))?;
        if le32(header, 0) != CENTRAL_SIGNATURE {
            return Err(PakError::Malformed("bad central directory entry"));
        }
        if entries.len() >= count {
            return Err(PakError::Malformed("more entries than declared"));
        }
        let flags = le16(header, 8);
        let method = le16(header, 10);
        let (crc, compressed, size) = (le32(header, 16), le32(header, 20), le32(header, 24));
        let (name_len, extra_len) = (usize::from(le16(header, 28)), usize::from(le16(header, 30)));
        let comment_len = le16(header, 32);
        let (disk, attributes) = (le16(header, 34), le32(header, 38));
        let local_offset = le32(header, 42);

        if flags & !ALLOWED_FLAGS != 0 {
            return Err(PakError::Malformed(
                "flags not accepted (encryption or data descriptor)",
            ));
        }
        if method != STORED && method != DEFLATED {
            return Err(PakError::Malformed("compression method not accepted"));
        }
        if comment_len != 0 || disk != 0 {
            return Err(PakError::Malformed("entry comment or disk number"));
        }
        if compressed == u32::MAX || size == u32::MAX || local_offset == u32::MAX {
            return Err(PakError::Malformed("ZIP64 is not accepted"));
        }
        if extra_len > MAX_EXTRA {
            return Err(PakError::LimitExceeded("extra field size"));
        }
        let tail = directory
            .get(at + CENTRAL_SIZE..at + CENTRAL_SIZE + name_len + extra_len)
            .ok_or(PakError::Malformed("central directory is cut"))?;
        let (raw_name, extra) = tail.split_at(name_len);
        check_extra(extra)?;
        let name = name::validate(raw_name)?.to_owned();
        let is_dir = name.ends_with('/');

        // Version made by 3 means Unix: the mode must be a plain file or directory.
        if le16(header, 4) >> 8 == 3 {
            let kind = (attributes >> 16) & 0o170_000;
            let wanted = if is_dir { 0o040_000 } else { 0o100_000 };
            if kind != 0 && kind != wanted {
                return Err(PakError::Malformed("link, device or other special file"));
            }
        }
        if is_dir && (size != 0 || compressed != 0 || method != STORED) {
            return Err(PakError::Malformed("directory entry with contents"));
        }
        if method == STORED && compressed != size {
            return Err(PakError::Malformed("stored entry with different sizes"));
        }
        if u64::from(size) > policy.max_entry_size {
            return Err(PakError::LimitExceeded("entry size"));
        }
        entries.push(EntryInfo {
            name,
            method,
            crc,
            compressed: u64::from(compressed),
            size: u64::from(size),
            extra_len,
            local_offset: u64::from(local_offset),
            data_offset: 0,
            is_dir,
        });
        at += CENTRAL_SIZE + name_len + extra_len;
    }
    if entries.len() != count {
        return Err(PakError::Malformed("fewer entries than declared"));
    }
    Ok(entries)
}

/// Looks for the signing block that ends exactly where the central directory starts.
fn find_signing_block<S: Source>(
    source: &S,
    directory_offset: u64,
) -> Result<Option<SigningBlock>, PakError> {
    if directory_offset < 24 {
        return Ok(None);
    }
    let tail = read_exact(source, directory_offset - 24, 24)?;
    if &tail[8..] != SIGNING_MAGIC {
        return Ok(None);
    }
    let bad = PakError::BadSignature;
    // The size counts everything after the first size field, magic included.
    let size = le64(&tail, 0);
    let length = size.checked_add(8).ok_or(bad("size overflows"))?;
    if size < 24 || length > directory_offset {
        return Err(bad("size outside the file"));
    }
    let offset = directory_offset - length;
    let head = read_exact(source, offset, 8)?;
    if le64(&head, 0) != size {
        return Err(bad("the two size fields differ"));
    }
    let pairs_end = directory_offset - 24;
    let mut at = offset + 8;
    let mut signature = None;
    while at < pairs_end {
        if pairs_end - at < 12 {
            return Err(bad("pair is cut"));
        }
        let pair_head = read_exact(source, at, 12)?;
        let pair_len = le64(&pair_head, 0);
        let id = le32(&pair_head, 8);
        if pair_len < 4 || pair_len > pairs_end - at - 8 {
            return Err(bad("pair size outside the block"));
        }
        if id == SIGNATURE_PAIR_ID && signature.replace((at + 12, pair_len - 4)).is_some() {
            return Err(bad("more than one signature pair"));
        }
        at += 8 + pair_len;
    }
    let signature = signature.ok_or(bad("no signature pair"))?;
    Ok(Some(SigningBlock {
        offset,
        length,
        signature,
    }))
}

/// Compares each local header with the central directory and checks that the entries
/// follow one another with no gap and no overlap, up to `entries_end`.
fn check_local_entries<S: Source>(
    source: &S,
    entries: &mut [EntryInfo],
    entries_end: u64,
) -> Result<(), PakError> {
    let mut order: Vec<usize> = (0..entries.len()).collect();
    order.sort_by_key(|&position| entries[position].local_offset);
    let mut expected = 0;
    for position in order {
        let info = &mut entries[position];
        if info.local_offset != expected {
            return Err(PakError::Malformed("gap or overlap between entries"));
        }
        let header = read_exact(source, info.local_offset, LOCAL_SIZE)
            .map_err(|_| PakError::Malformed("local header outside the file"))?;
        if le32(&header, 0) != LOCAL_SIGNATURE {
            return Err(PakError::Malformed("bad local header"));
        }
        let name_len = usize::from(le16(&header, 26));
        let extra_len = usize::from(le16(&header, 28));
        if extra_len > MAX_EXTRA {
            return Err(PakError::LimitExceeded("extra field size"));
        }
        let same = |wanted: u64, found: u64, field| {
            if wanted == found {
                Ok(())
            } else {
                Err(PakError::HeaderMismatch(field))
            }
        };
        same(
            u64::from(le16(&header, 8)),
            u64::from(info.method),
            "method",
        )?;
        same(u64::from(le32(&header, 14)), u64::from(info.crc), "crc")?;
        same(
            u64::from(le32(&header, 18)),
            info.compressed,
            "compressed size",
        )?;
        same(u64::from(le32(&header, 22)), info.size, "size")?;
        same(name_len as u64, info.name.len() as u64, "name length")?;
        same(
            extra_len as u64,
            info.extra_len as u64,
            "extra field length",
        )?;
        if le16(&header, 6) & !ALLOWED_FLAGS != 0 {
            return Err(PakError::HeaderMismatch("flags"));
        }
        let variable = read_exact(
            source,
            info.local_offset + LOCAL_SIZE as u64,
            name_len + extra_len,
        )
        .map_err(|_| PakError::Malformed("local header outside the file"))?;
        let (local_name, extra) = variable.split_at(name_len);
        if local_name != info.name.as_bytes() {
            return Err(PakError::HeaderMismatch("name"));
        }
        check_extra(extra)?;
        info.data_offset = info.local_offset + (LOCAL_SIZE + name_len + extra_len) as u64;
        expected = info.data_offset + info.compressed;
        if expected > entries_end {
            return Err(PakError::Malformed(
                "entry runs past the end of the entries",
            ));
        }
    }
    if expected != entries_end {
        return Err(PakError::Malformed("data after the last entry"));
    }
    Ok(())
}

/// Name collisions and the limits that need the whole list.
fn check_names_and_limits(
    entries: &[EntryInfo],
    policy: &Policy,
    pak_size: u64,
) -> Result<(), PakError> {
    let mut keys = HashSet::new();
    let mut files = HashSet::new();
    let mut total = 0_u64;
    for info in entries {
        let bare = name::without_slash(&info.name);
        // Case-insensitive file systems would merge names that differ only in case.
        if !keys.insert(bare.to_lowercase()) {
            return Err(PakError::Duplicate(info.name.clone()));
        }
        if !info.is_dir {
            files.insert(bare.to_lowercase());
        }
        total += info.size;
        if total > policy.max_total_size {
            return Err(PakError::LimitExceeded("total uncompressed size"));
        }
        if info.size > policy.ratio_floor && info.size > info.compressed * policy.max_entry_ratio {
            return Err(PakError::LimitExceeded("compression ratio of an entry"));
        }
    }
    // A name cannot be both a file and the parent directory of another entry.
    for info in entries {
        let lower = name::without_slash(&info.name).to_lowercase();
        let mut parent = lower.as_str();
        while let Some((head, _)) = parent.rsplit_once('/') {
            if files.contains(head) {
                return Err(PakError::Duplicate(info.name.clone()));
            }
            parent = head;
        }
    }
    if total > policy.ratio_floor * 16 && total > pak_size * policy.max_total_ratio {
        return Err(PakError::LimitExceeded("compression ratio of the archive"));
    }
    Ok(())
}
