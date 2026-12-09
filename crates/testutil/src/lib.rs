//! Builders of `.pak` packages for tests: a stored-only ZIP, a signing block, a manifest.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::cast_possible_truncation
)]
#![allow(missing_docs)]

use ed25519_dalek::{Signer as _, SigningKey};
use pak::{Pak, SIGNATURE_PAIR_ID, signature_pair_value, signed_data};

/// A stored-only ZIP with the given files, optionally with a signing block.
pub fn zip(files: &[(&str, &[u8])], block: Option<Vec<u8>>) -> Vec<u8> {
    let mut out = Vec::new();
    let mut directory = Vec::new();
    for (name, data) in files {
        let crc = crc32fast::hash(data);
        let offset = out.len() as u32;
        for (target, local) in [(&mut out, true), (&mut directory, false)] {
            target.extend_from_slice(
                &if local { 0x0403_4b50_u32 } else { 0x0201_4b50 }.to_le_bytes(),
            );
            if !local {
                target.extend_from_slice(&20_u16.to_le_bytes());
            }
            target.extend_from_slice(&20_u16.to_le_bytes());
            target.extend_from_slice(&[0; 8]);
            target.extend_from_slice(&crc.to_le_bytes());
            target.extend_from_slice(&(data.len() as u32).to_le_bytes());
            target.extend_from_slice(&(data.len() as u32).to_le_bytes());
            target.extend_from_slice(&(name.len() as u16).to_le_bytes());
            target.extend_from_slice(&0_u16.to_le_bytes());
            if !local {
                target.extend_from_slice(&[0; 6]);
                target.extend_from_slice(&0_u32.to_le_bytes());
                target.extend_from_slice(&offset.to_le_bytes());
            }
            target.extend_from_slice(name.as_bytes());
            if local {
                target.extend_from_slice(data);
            }
        }
    }
    if let Some(block) = block {
        out.extend_from_slice(&block);
    }
    let directory_offset = out.len() as u32;
    out.extend_from_slice(&directory);
    out.extend_from_slice(&0x0605_4b50_u32.to_le_bytes());
    out.extend_from_slice(&[0; 4]);
    out.extend_from_slice(&(files.len() as u16).to_le_bytes());
    out.extend_from_slice(&(files.len() as u16).to_le_bytes());
    out.extend_from_slice(&(directory.len() as u32).to_le_bytes());
    out.extend_from_slice(&directory_offset.to_le_bytes());
    out.extend_from_slice(&[0; 2]);
    out
}

pub fn block(value: &[u8]) -> Vec<u8> {
    let mut body = (value.len() as u64 + 4).to_le_bytes().to_vec();
    body.extend_from_slice(&SIGNATURE_PAIR_ID.to_le_bytes());
    body.extend_from_slice(value);
    let size = body.len() as u64 + 24;
    let mut out = size.to_le_bytes().to_vec();
    out.extend_from_slice(&body);
    out.extend_from_slice(&size.to_le_bytes());
    out.extend_from_slice(b"LUANA PAK SIG 01");
    out
}

pub fn manifest(id: &str, version: &str) -> Vec<u8> {
    format!(r#"{{"id":"{id}","name":"Test","version":"{version}"}}"#).into_bytes()
}

pub fn key(seed: u8) -> SigningKey {
    SigningKey::from_bytes(&[seed; 32])
}

pub fn files(manifest: &[u8]) -> Vec<(&str, &[u8])> {
    vec![("package.json", manifest), ("main.js", b"1")]
}

pub fn unsigned(id: &str, version: &str) -> Vec<u8> {
    zip(&files(&manifest(id, version)), None)
}

pub fn signed(id: &str, version: &str, key: &SigningKey) -> Vec<u8> {
    let manifest = manifest(id, version);
    let digest = Pak::open(zip(&files(&manifest), None))
        .unwrap()
        .digest()
        .unwrap();
    let signature = key.sign(&signed_data(&digest)).to_bytes();
    let value = signature_pair_value(&key.verifying_key().to_bytes(), &signature);
    zip(&files(&manifest), Some(block(&value)))
}
