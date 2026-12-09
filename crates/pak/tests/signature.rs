//! Digest and signature: a signed package verifies, any change breaks it.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod support;

use ed25519_dalek::{Signer as _, SigningKey};
use pak::{Pak, PakError, SIGNATURE_PAIR_ID, signature_pair_value, signed_data};
use sha2::{Digest, Sha256};
use support::{Item, Layout, build, build_with, signing_block};

fn items() -> Vec<Item> {
    vec![
        Item::file("package.json", br#"{"id":"org.example.app"}"#),
        Item::file("main.js", b"console.log('hi')"),
    ]
}

fn key(seed: u8) -> SigningKey {
    SigningKey::from_bytes(&[seed; 32])
}

/// Builds a package signed with `key`, computing the digest on the unsigned archive.
fn signed(items: &[Item], key: &SigningKey) -> Vec<u8> {
    let digest = Pak::open(build(items)).unwrap().digest().unwrap();
    let signature = key.sign(&signed_data(&digest)).to_bytes();
    let value = signature_pair_value(&key.verifying_key().to_bytes(), &signature);
    let layout = Layout {
        signing_block: Some(signing_block(&[(SIGNATURE_PAIR_ID, value)])),
        ..Layout::default()
    };
    build_with(items, &layout)
}

/// The digest worked out again from the layout, for a package under 1 MiB.
fn independent_digest(file: &[u8]) -> [u8; 32] {
    let eocd_start = file.len() - 22;
    let directory_offset =
        u32::from_le_bytes(file[eocd_start + 16..eocd_start + 20].try_into().unwrap());
    let entries_end = file.len() - 22 - directory_size(file) - block_size(file, directory_offset);
    let chunk = |bytes: &[u8]| {
        let mut hash = Sha256::new();
        hash.update([0xA5]);
        hash.update((bytes.len() as u32).to_le_bytes());
        hash.update(bytes);
        hash.finalize()
    };
    let mut eocd = file[eocd_start..].to_vec();
    eocd[16..20].copy_from_slice(&(entries_end as u32).to_le_bytes());
    let mut top = Sha256::new();
    top.update([0x5A]);
    top.update(3_u32.to_le_bytes());
    top.update(chunk(&file[..entries_end]));
    top.update(chunk(&file[directory_offset as usize..eocd_start]));
    top.update(chunk(&eocd));
    top.finalize().into()
}

fn directory_size(file: &[u8]) -> usize {
    let at = file.len() - 22 + 12;
    u32::from_le_bytes(file[at..at + 4].try_into().unwrap()) as usize
}

fn block_size(file: &[u8], directory_offset: u32) -> usize {
    let end = directory_offset as usize;
    if &file[end - 16..end] != support::SIGNING_MAGIC {
        return 0;
    }
    u64::from_le_bytes(file[end - 24..end - 16].try_into().unwrap()) as usize + 8
}

#[test]
fn a_signed_package_verifies() {
    let key = key(1);
    let file = signed(&items(), &key);
    let pak = Pak::open(file.clone()).unwrap();
    let signer = pak.verify().unwrap();
    assert_eq!(signer.public_key, key.verifying_key().to_bytes());
    assert_eq!(signer.digest, independent_digest(&file));
    assert_eq!(signer.key_id_hex().len(), 32);
}

#[test]
fn the_digest_ignores_the_signing_block() {
    let plain = Pak::open(build(&items())).unwrap().digest().unwrap();
    let with_block = Pak::open(signed(&items(), &key(2)))
        .unwrap()
        .digest()
        .unwrap();
    assert_eq!(plain, with_block);
}

#[test]
fn an_unsigned_package_has_no_signature() {
    let pak = Pak::open(build(&items())).unwrap();
    assert!(matches!(pak.verify().unwrap_err(), PakError::NoSignature));
}

#[test]
fn any_change_breaks_the_signature() {
    let file = signed(&items(), &key(3));
    let block_start = Pak::open(file.clone()).unwrap().entries_end() as usize;
    for at in 0..file.len() {
        let mut bytes = file.clone();
        bytes[at] ^= 0x01;
        // A flipped byte may make the archive refuse to open; if it opens, it must not verify.
        if let Ok(pak) = Pak::open(bytes) {
            assert!(
                pak.verify().is_err(),
                "byte {at} (entries end at {block_start})"
            );
        }
    }
}

#[test]
fn a_signature_from_another_package_is_refused() {
    let key = key(4);
    let other = signed(&[Item::file("package.json", b"{}")], &key);
    let donor = Pak::open(other).unwrap();
    let (offset, length) = donor.signing_block().unwrap().signature;
    let value = donor.source()[offset as usize..(offset + length) as usize].to_vec();
    let layout = Layout {
        signing_block: Some(signing_block(&[(SIGNATURE_PAIR_ID, value)])),
        ..Layout::default()
    };
    let pak = Pak::open(build_with(&items(), &layout)).unwrap();
    assert!(matches!(
        pak.verify().unwrap_err(),
        PakError::BadSignature(_)
    ));
}

#[test]
fn malformed_signature_values_are_refused() {
    let key = key(5);
    let good = signature_pair_value(&key.verifying_key().to_bytes(), &[0; 64]);
    let mut version = good.clone();
    version[0] = 2;
    let mut algorithm = good.clone();
    algorithm[1] = 9;
    let short = good[..50].to_vec();
    let mut zero_key = good.clone();
    zero_key[2..34].fill(0);
    for value in [version, algorithm, short, zero_key, good] {
        let layout = Layout {
            signing_block: Some(signing_block(&[(SIGNATURE_PAIR_ID, value)])),
            ..Layout::default()
        };
        let pak = Pak::open(build_with(&items(), &layout)).unwrap();
        assert!(matches!(
            pak.verify().unwrap_err(),
            PakError::BadSignature(_)
        ));
    }
}

#[test]
fn large_packages_are_hashed_in_chunks() {
    let mut noise = Vec::new();
    let mut state = 7_u32;
    for _ in 0..(3 * 1024 * 1024) {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        noise.push((state >> 24) as u8);
    }
    let items = vec![
        Item::file("package.json", b"{}"),
        Item::file("big.bin", &noise),
    ];
    let file = signed(&items, &key(6));
    let pak = Pak::open(file).unwrap();
    pak.verify().unwrap();
}
