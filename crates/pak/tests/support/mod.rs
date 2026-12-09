//! A small ZIP writer for the tests, able to make both good and hostile archives.

#![allow(
    dead_code,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::cast_possible_truncation
)]

use std::io::Write;

use flate2::Compression;
use flate2::write::DeflateEncoder;

pub const SIGNING_MAGIC: &[u8; 16] = b"LUANA PAK SIG 01";

/// One entry to write; every field can be bent to build a bad archive.
#[derive(Clone)]
pub struct Item {
    pub name: String,
    pub data: Vec<u8>,
    pub deflate: bool,
    pub flags: u16,
    pub unix_mode: Option<u32>,
    pub extra: Vec<u8>,
    pub local_extra: Option<Vec<u8>>,
    pub crc: Option<u32>,
    pub local_crc: Option<u32>,
    pub local_name: Option<String>,
    pub declared_size: Option<u32>,
}

impl Item {
    pub fn file(name: &str, data: &[u8]) -> Self {
        Self {
            name: name.to_owned(),
            data: data.to_vec(),
            deflate: false,
            flags: 0,
            unix_mode: None,
            extra: Vec::new(),
            local_extra: None,
            crc: None,
            local_crc: None,
            local_name: None,
            declared_size: None,
        }
    }

    pub fn dir(name: &str) -> Self {
        Self::file(name, b"")
    }

    pub fn deflated(mut self) -> Self {
        self.deflate = true;
        self
    }
}

pub fn crc32(data: &[u8]) -> u32 {
    crc32fast::hash(data)
}

pub fn compress(data: &[u8]) -> Vec<u8> {
    let mut encoder = DeflateEncoder::new(Vec::new(), Compression::best());
    encoder.write_all(data).unwrap();
    encoder.finish().unwrap()
}

/// Layout choices of the whole archive.
#[derive(Default, Clone)]
pub struct Layout {
    pub signing_block: Option<Vec<u8>>,
    pub gap_before_directory: usize,
    pub trailing_comment: Vec<u8>,
    pub extra_eocd_before: bool,
}

pub fn build(items: &[Item]) -> Vec<u8> {
    build_with(items, &Layout::default())
}

pub fn build_with(items: &[Item], layout: &Layout) -> Vec<u8> {
    let mut out = Vec::new();
    let mut directory = Vec::new();
    for item in items {
        let stored = if item.deflate {
            compress(&item.data)
        } else {
            item.data.clone()
        };
        let crc = crc32(&item.data);
        let size = item.declared_size.unwrap_or(item.data.len() as u32);
        let method: u16 = if item.deflate { 8 } else { 0 };
        let offset = out.len() as u32;
        let local_name = item.local_name.clone().unwrap_or_else(|| item.name.clone());
        let local_extra = item
            .local_extra
            .clone()
            .unwrap_or_else(|| item.extra.clone());

        out.extend_from_slice(&0x0403_4b50_u32.to_le_bytes());
        out.extend_from_slice(&20_u16.to_le_bytes());
        out.extend_from_slice(&item.flags.to_le_bytes());
        out.extend_from_slice(&method.to_le_bytes());
        out.extend_from_slice(&[0; 4]);
        out.extend_from_slice(
            &item
                .local_crc
                .unwrap_or(item.crc.unwrap_or(crc))
                .to_le_bytes(),
        );
        out.extend_from_slice(&(stored.len() as u32).to_le_bytes());
        out.extend_from_slice(&size.to_le_bytes());
        out.extend_from_slice(&(local_name.len() as u16).to_le_bytes());
        out.extend_from_slice(&(local_extra.len() as u16).to_le_bytes());
        out.extend_from_slice(local_name.as_bytes());
        out.extend_from_slice(&local_extra);
        out.extend_from_slice(&stored);

        let version_made = if item.unix_mode.is_some() {
            3 << 8 | 20
        } else {
            20
        };
        directory.extend_from_slice(&0x0201_4b50_u32.to_le_bytes());
        directory.extend_from_slice(&(version_made as u16).to_le_bytes());
        directory.extend_from_slice(&20_u16.to_le_bytes());
        directory.extend_from_slice(&item.flags.to_le_bytes());
        directory.extend_from_slice(&method.to_le_bytes());
        directory.extend_from_slice(&[0; 4]);
        directory.extend_from_slice(&item.crc.unwrap_or(crc).to_le_bytes());
        directory.extend_from_slice(&(stored.len() as u32).to_le_bytes());
        directory.extend_from_slice(&size.to_le_bytes());
        directory.extend_from_slice(&(item.name.len() as u16).to_le_bytes());
        directory.extend_from_slice(&(item.extra.len() as u16).to_le_bytes());
        directory.extend_from_slice(&[0; 2]);
        directory.extend_from_slice(&[0; 2]);
        directory.extend_from_slice(&[0; 2]);
        directory.extend_from_slice(&(item.unix_mode.unwrap_or(0) << 16).to_le_bytes());
        directory.extend_from_slice(&offset.to_le_bytes());
        directory.extend_from_slice(item.name.as_bytes());
        directory.extend_from_slice(&item.extra);
    }
    out.extend(std::iter::repeat_n(0_u8, layout.gap_before_directory));
    if let Some(block) = &layout.signing_block {
        out.extend_from_slice(block);
    }
    let directory_offset = out.len() as u32;
    out.extend_from_slice(&directory);
    if layout.extra_eocd_before {
        out.extend_from_slice(&eocd(0, 0, 0));
    }
    out.extend_from_slice(&eocd(
        items.len() as u16,
        directory.len() as u32,
        directory_offset,
    ));
    out.extend_from_slice(&layout.trailing_comment);
    out
}

fn eocd(count: u16, size: u32, offset: u32) -> Vec<u8> {
    let mut record = Vec::new();
    record.extend_from_slice(&0x0605_4b50_u32.to_le_bytes());
    record.extend_from_slice(&[0; 4]);
    record.extend_from_slice(&count.to_le_bytes());
    record.extend_from_slice(&count.to_le_bytes());
    record.extend_from_slice(&size.to_le_bytes());
    record.extend_from_slice(&offset.to_le_bytes());
    record.extend_from_slice(&[0; 2]);
    record
}

/// A signing block holding the given pairs (id, value).
pub fn signing_block(pairs: &[(u32, Vec<u8>)]) -> Vec<u8> {
    let mut body = Vec::new();
    for (id, value) in pairs {
        body.extend_from_slice(&(value.len() as u64 + 4).to_le_bytes());
        body.extend_from_slice(&id.to_le_bytes());
        body.extend_from_slice(value);
    }
    let size = body.len() as u64 + 8 + 16;
    let mut block = size.to_le_bytes().to_vec();
    block.extend_from_slice(&body);
    block.extend_from_slice(&size.to_le_bytes());
    block.extend_from_slice(SIGNING_MAGIC);
    block
}
