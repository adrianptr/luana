//! The reader against good archives and the hostile corpus of section 10 of
//! `docs/pak-format.md`: each bad archive must be refused with the right error.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod support;

use std::io::Read;

use pak::{Pak, PakError, Policy, SIGNATURE_PAIR_ID};
use support::{Item, Layout, build, build_with, signing_block};

fn open(bytes: Vec<u8>) -> Result<Pak<Vec<u8>>, PakError> {
    Pak::open(bytes)
}

fn good_items() -> Vec<Item> {
    vec![
        Item::file("package.json", br#"{"id":"org.example.app"}"#),
        Item::dir("assets/"),
        Item::file("assets/logo.txt", &b"luana".repeat(100)).deflated(),
    ]
}

fn read_all(pak: &Pak<Vec<u8>>, name: &str) -> Vec<u8> {
    let mut data = Vec::new();
    pak.entry(name)
        .unwrap()
        .reader()
        .read_to_end(&mut data)
        .unwrap();
    data
}

#[test]
fn reads_stored_and_deflated_entries() {
    let pak = open(build(&good_items())).unwrap();
    assert_eq!(pak.entries().count(), 3);
    assert_eq!(pak.manifest().unwrap(), br#"{"id":"org.example.app"}"#);
    assert_eq!(read_all(&pak, "assets/logo.txt"), b"luana".repeat(100));
    assert!(pak.entry("assets/").unwrap().is_dir());
    assert!(pak.entry("package.json").unwrap().stored_range().is_some());
    assert!(
        pak.entry("assets/logo.txt")
            .unwrap()
            .stored_range()
            .is_none()
    );
    assert!(pak.signing_block().is_none());
}

#[test]
fn parses_a_signing_block() {
    let layout = Layout {
        signing_block: Some(signing_block(&[
            (7, vec![1, 2]),
            (SIGNATURE_PAIR_ID, vec![9; 40]),
        ])),
        ..Layout::default()
    };
    let pak = open(build_with(&good_items(), &layout)).unwrap();
    let block = pak.signing_block().unwrap();
    assert_eq!(block.signature.1, 40);
    assert_eq!(block.offset, pak.entries_end());
}

#[test]
fn refuses_bad_signing_blocks() {
    let cases: Vec<Vec<u8>> = vec![
        signing_block(&[(7, vec![1])]),
        signing_block(&[(SIGNATURE_PAIR_ID, vec![1]), (SIGNATURE_PAIR_ID, vec![2])]),
    ];
    for block in cases {
        let layout = Layout {
            signing_block: Some(block),
            ..Layout::default()
        };
        let err = open(build_with(&good_items(), &layout)).unwrap_err();
        assert!(matches!(err, PakError::BadSignature(_)), "{err}");
    }
    let mut block = signing_block(&[(SIGNATURE_PAIR_ID, vec![1; 8])]);
    block[0] ^= 1;
    let layout = Layout {
        signing_block: Some(block),
        ..Layout::default()
    };
    assert!(matches!(
        open(build_with(&good_items(), &layout)).unwrap_err(),
        PakError::BadSignature(_)
    ));
}

#[test]
fn refuses_unsafe_names() {
    for name in [
        "../evil", "a/../b", "/abs", "a//b", "./a", "a/./b", "a\\b", "C:/x", "c:", "a\u{1}b", "",
    ] {
        let mut items = good_items();
        items.push(Item::file(name, b"x"));
        let err = open(build(&items)).unwrap_err();
        assert!(matches!(err, PakError::UnsafeName(_)), "{name:?}: {err}");
    }
    let mut items = good_items();
    items.push(Item::file("a\u{0}b", b"x"));
    assert!(matches!(
        open(build(&items)).unwrap_err(),
        PakError::UnsafeName(_)
    ));
}

#[test]
fn refuses_duplicates_and_conflicts() {
    let cases = [
        Item::file("package.json", b"x"),
        Item::file("Package.JSON", b"x"),
        Item::file("assets", b"x"),
        Item::dir("ASSETS/"),
        Item::file("assets/logo.txt", b"x"),
    ];
    for item in cases {
        let name = item.name.clone();
        let mut items = good_items();
        items.push(item);
        let err = open(build(&items)).unwrap_err();
        assert!(matches!(err, PakError::Duplicate(_)), "{name}: {err}");
    }
    // A file that is also the parent of another entry.
    let items = vec![Item::file("a", b"1"), Item::file("a/b", b"2")];
    assert!(matches!(
        open(build(&items)).unwrap_err(),
        PakError::Duplicate(_)
    ));
}

#[test]
fn refuses_unsupported_features() {
    let mut encrypted = good_items();
    encrypted[0].flags = 1;
    let mut descriptor = good_items();
    descriptor[0].flags = 8;
    let mut symlink = good_items();
    symlink[0].unix_mode = Some(0o120_777);
    let mut device = good_items();
    device[0].unix_mode = Some(0o060_660);
    let mut extra = good_items();
    extra[0].extra = vec![0x01, 0x00, 0x00, 0x00];
    let mut long_extra = good_items();
    long_extra[0].extra = vec![0x55, 0x54, 100, 0]
        .into_iter()
        .chain([0; 100])
        .collect();
    for items in [encrypted, descriptor, symlink, device, extra, long_extra] {
        assert!(open(build(&items)).is_err());
    }
    let mut regular = good_items();
    regular[0].unix_mode = Some(0o100_644);
    assert!(open(build(&regular)).is_ok());
}

#[test]
fn refuses_two_readings() {
    // A comment after the end record.
    let layout = Layout {
        trailing_comment: b"hi".to_vec(),
        ..Layout::default()
    };
    assert!(open(build_with(&good_items(), &layout)).is_err());
    // A second end record in front of the real one.
    let layout = Layout {
        extra_eocd_before: true,
        ..Layout::default()
    };
    assert!(open(build_with(&good_items(), &layout)).is_err());
    // Bytes between the last entry and the directory.
    let layout = Layout {
        gap_before_directory: 5,
        ..Layout::default()
    };
    assert!(open(build_with(&good_items(), &layout)).is_err());
}

#[test]
fn refuses_header_mismatches() {
    let mut name = good_items();
    name[0].local_name = Some("package.jsoX".into());
    let mut crc = good_items();
    crc[0].local_crc = Some(1);
    let mut extra = good_items();
    extra[0].local_extra = Some(vec![0x55, 0x54, 0, 0]);
    let mut size = good_items();
    size[0].declared_size = Some(3);
    for items in [name, crc, size, extra] {
        let err = open(build(&items)).unwrap_err();
        assert!(
            matches!(err, PakError::HeaderMismatch(_) | PakError::Malformed(_)),
            "{err}"
        );
    }
}

#[test]
fn detects_wrong_content() {
    let mut items = good_items();
    items[0].crc = Some(0xDEAD_BEEF);
    items[0].local_crc = Some(0xDEAD_BEEF);
    let pak = open(build(&items)).unwrap();
    let err = pak.manifest().unwrap_err();
    assert!(matches!(err, PakError::CrcMismatch(_)), "{err}");
}

#[test]
fn enforces_limits() {
    let policy = Policy {
        max_entries: 2,
        ..Policy::default()
    };
    assert!(matches!(
        Pak::open_with(build(&good_items()), &policy).unwrap_err(),
        PakError::LimitExceeded(_)
    ));
    let policy = Policy {
        max_entry_size: 10,
        ..Policy::default()
    };
    assert!(matches!(
        Pak::open_with(build(&good_items()), &policy).unwrap_err(),
        PakError::LimitExceeded(_)
    ));
    let policy = Policy {
        max_total_size: 100,
        ..Policy::default()
    };
    assert!(matches!(
        Pak::open_with(build(&good_items()), &policy).unwrap_err(),
        PakError::LimitExceeded(_)
    ));
    let policy = Policy {
        max_pak_size: 50,
        ..Policy::default()
    };
    assert!(matches!(
        Pak::open_with(build(&good_items()), &policy).unwrap_err(),
        PakError::LimitExceeded(_)
    ));
}

#[test]
fn refuses_compression_bombs() {
    let bomb = vec![0_u8; 8 * 1024 * 1024];
    let items = vec![
        Item::file("package.json", b"{}"),
        Item::file("zeros", &bomb).deflated(),
    ];
    let err = open(build(&items)).unwrap_err();
    assert!(matches!(err, PakError::LimitExceeded(_)), "{err}");
    // A small run of zeros is allowed: the ratio checks start above the floor.
    let small = vec![0_u8; 32 * 1024];
    let items = vec![
        Item::file("package.json", b"{}"),
        Item::file("zeros", &small).deflated(),
    ];
    assert!(open(build(&items)).is_ok());
}

#[test]
fn lying_sizes_stop_the_reader() {
    // Declares 5 bytes, holds 12: the entry must not produce more than declared.
    let mut items = good_items();
    items[0] = Item::file("package.json", b"hello, world");
    items[0].declared_size = Some(5);
    items[0].crc = Some(support::crc32(b"hello"));
    items[0].local_crc = items[0].crc;
    let mut bytes = build(&items);
    // Stored entries must have equal sizes, so the lie is refused at open.
    assert!(open(bytes.clone()).is_err());
    bytes.truncate(10);
    assert!(open(bytes).is_err());
}

#[test]
fn refuses_missing_manifest_and_short_files() {
    let pak = open(build(&[Item::file("other", b"x")])).unwrap();
    assert!(matches!(pak.manifest().unwrap_err(), PakError::NoManifest));
    for bytes in [vec![], vec![0; 21], vec![0; 22], b"PK\x05\x06".to_vec()] {
        assert!(open(bytes).is_err());
    }
}

/// Deterministic mutation test: flipping any byte must never panic or hang, and an
/// archive that still opens must still read without panic.
#[test]
fn mutated_archives_never_panic() {
    let layout = Layout {
        signing_block: Some(signing_block(&[(SIGNATURE_PAIR_ID, vec![3; 64])])),
        ..Layout::default()
    };
    let original = build_with(&good_items(), &layout);
    let mut state = 0x1234_5678_u32;
    for round in 0..4000 {
        let mut bytes = original.clone();
        for _ in 0..=(round % 3) {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let at = (state >> 8) as usize % bytes.len();
            bytes[at] = (state >> 24) as u8;
        }
        if round % 11 == 0 {
            bytes.truncate((state >> 4) as usize % bytes.len());
        }
        if let Ok(pak) = open(bytes) {
            for entry in pak.entries() {
                let mut sink = Vec::new();
                let _ = entry.reader().read_to_end(&mut sink);
            }
        }
    }
}
