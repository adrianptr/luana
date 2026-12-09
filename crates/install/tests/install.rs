//! Installation against the table of `docs/security-levels.md` and the key binding.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::cell::Cell;
use std::path::{Path, PathBuf};

use ed25519_dalek::{Signer as _, SigningKey};
use install::{
    AppState, ConsentRequest, Decision, InstallError, SecurityLevel, Store, Trust, decide,
};
use pak::{Pak, SIGNATURE_PAIR_ID, signature_pair_value, signed_data};

/// A stored-only ZIP with the given files, optionally with a signing block.
fn zip(files: &[(&str, &[u8])], block: Option<Vec<u8>>) -> Vec<u8> {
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

fn block(value: &[u8]) -> Vec<u8> {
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

fn manifest(id: &str, version: &str) -> Vec<u8> {
    format!(r#"{{"id":"{id}","name":"Test","version":"{version}"}}"#).into_bytes()
}

fn key(seed: u8) -> SigningKey {
    SigningKey::from_bytes(&[seed; 32])
}

fn files(manifest: &[u8]) -> Vec<(&str, &[u8])> {
    vec![("package.json", manifest), ("main.js", b"1")]
}

fn unsigned(id: &str, version: &str) -> Vec<u8> {
    zip(&files(&manifest(id, version)), None)
}

fn signed(id: &str, version: &str, key: &SigningKey) -> Vec<u8> {
    let manifest = manifest(id, version);
    let digest = Pak::open(zip(&files(&manifest), None))
        .unwrap()
        .digest()
        .unwrap();
    let signature = key.sign(&signed_data(&digest)).to_bytes();
    let value = signature_pair_value(&key.verifying_key().to_bytes(), &signature);
    zip(&files(&manifest), Some(block(&value)))
}

struct Env {
    dir: PathBuf,
    store: Store,
}

impl Env {
    fn new(name: &str) -> Self {
        let dir =
            std::env::temp_dir().join(format!("luana-install-test-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let store = Store::open(dir.join("store")).unwrap();
        Self { dir, store }
    }

    fn file(&self, bytes: &[u8]) -> PathBuf {
        let path = self.dir.join("input.pak");
        std::fs::write(&path, bytes).unwrap();
        path
    }

    fn install(
        &self,
        bytes: &[u8],
        level: SecurityLevel,
    ) -> Result<install::Installed, InstallError> {
        self.install_with(bytes, &Trust::default(), level, true)
    }

    fn install_with(
        &self,
        bytes: &[u8],
        trust: &Trust,
        level: SecurityLevel,
        answer: bool,
    ) -> Result<install::Installed, InstallError> {
        let path = self.file(bytes);
        install::install(&self.store, &path, trust, level, &|_: &ConsentRequest| {
            answer
        })
    }

    fn temp_files(&self) -> usize {
        std::fs::read_dir(self.dir.join("store/tmp"))
            .unwrap()
            .count()
    }
}

impl Drop for Env {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

#[test]
fn the_table_of_section_3() {
    use AppState::*;
    use SecurityLevel::*;
    for level in [High, Medium, Low] {
        assert_eq!(decide(System, level), Decision::Run);
        assert_eq!(decide(Signed, level), Decision::Run);
        assert_eq!(decide(Conflict, level), Decision::Refuse);
    }
    assert_eq!(decide(Unsigned, High), Decision::Refuse);
    assert_eq!(decide(Altered, High), Decision::Refuse);
    assert_eq!(
        decide(Unsigned, Medium),
        Decision::AskConsent { strong: false }
    );
    assert_eq!(
        decide(Altered, Medium),
        Decision::AskConsent { strong: true }
    );
    assert_eq!(decide(Unsigned, Low), Decision::Run);
    assert_eq!(decide(Altered, Low), Decision::Run);
}

#[test]
fn a_signed_app_installs_at_every_level() {
    for (n, level) in [
        SecurityLevel::High,
        SecurityLevel::Medium,
        SecurityLevel::Low,
    ]
    .into_iter()
    .enumerate()
    {
        let env = Env::new(&format!("signed{n}"));
        let done = env
            .install(&signed("org.example.app", "1.0.0", &key(1)), level)
            .unwrap();
        assert_eq!(done.record.state, AppState::Signed);
        assert!(env.store.pak_path("org.example.app").unwrap().exists());
        assert_eq!(
            env.store.record("org.example.app").unwrap().unwrap(),
            done.record
        );
        assert_eq!(env.temp_files(), 0);
    }
}

#[test]
fn a_project_key_makes_a_system_app() {
    let env = Env::new("system");
    let trust = Trust {
        project_keys: vec![key(2).verifying_key().to_bytes()],
    };
    let done = env
        .install_with(
            &signed("org.example.app", "1.0.0", &key(2)),
            &trust,
            SecurityLevel::High,
            false,
        )
        .unwrap();
    assert_eq!(done.record.state, AppState::System);
}

#[test]
fn unsigned_follows_the_level() {
    let bytes = unsigned("org.example.app", "1.0.0");
    let env = Env::new("unsigned-high");
    assert!(matches!(
        env.install(&bytes, SecurityLevel::High).unwrap_err(),
        InstallError::Refused(AppState::Unsigned, SecurityLevel::High)
    ));
    assert!(env.store.record("org.example.app").unwrap().is_none());
    assert_eq!(env.temp_files(), 0);

    let env = Env::new("unsigned-low");
    let asked = Cell::new(false);
    let path = env.file(&bytes);
    install::install(
        &env.store,
        &path,
        &Trust::default(),
        SecurityLevel::Low,
        &|_| {
            asked.set(true);
            false
        },
    )
    .unwrap();
    assert!(!asked.get(), "the low level never asks");
}

#[test]
fn medium_asks_and_remembers_the_consent() {
    let env = Env::new("medium");
    let bytes = unsigned("org.example.app", "1.0.0");
    assert!(matches!(
        env.install_with(&bytes, &Trust::default(), SecurityLevel::Medium, false)
            .unwrap_err(),
        InstallError::ConsentDenied
    ));
    assert!(env.store.record("org.example.app").unwrap().is_none());
    let done = env.install(&bytes, SecurityLevel::Medium).unwrap();
    assert!(
        env.store
            .has_consent("org.example.app", &done.record.digest)
            .unwrap()
    );

    // The same digest does not ask again; a new one does.
    let again = env.install_with(&bytes, &Trust::default(), SecurityLevel::Medium, false);
    assert!(again.is_ok());
    let newer = unsigned("org.example.app", "1.0.1");
    assert!(matches!(
        env.install_with(&newer, &Trust::default(), SecurityLevel::Medium, false)
            .unwrap_err(),
        InstallError::ConsentDenied
    ));
}

#[test]
fn an_altered_package_gets_the_strong_warning() {
    let env = Env::new("altered");
    let mut bytes = signed("org.example.app", "1.0.0", &key(3));
    // Change a byte of main.js after signing.
    let at = bytes.windows(7).position(|w| w == b"main.js").unwrap() + 7;
    bytes[at] = b'2';
    let strong = Cell::new(None);
    let path = env.file(&bytes);
    let result = install::install(
        &env.store,
        &path,
        &Trust::default(),
        SecurityLevel::Medium,
        &|request| {
            strong.set(Some((request.state, request.strong)));
            true
        },
    );
    assert!(result.is_ok());
    assert_eq!(strong.get(), Some((AppState::Altered, true)));
    assert!(matches!(
        Env::new("altered-high")
            .install(&bytes, SecurityLevel::High)
            .unwrap_err(),
        InstallError::Refused(AppState::Altered, _)
    ));
}

#[test]
fn the_id_is_bound_to_the_first_key() {
    let env = Env::new("binding");
    env.install(
        &signed("org.example.app", "1.0.0", &key(4)),
        SecurityLevel::Low,
    )
    .unwrap();
    // Another key, and no key at all, are conflicts even at the low level.
    for other in [
        signed("org.example.app", "1.1.0", &key(5)),
        unsigned("org.example.app", "1.1.0"),
    ] {
        assert!(matches!(
            env.install(&other, SecurityLevel::Low).unwrap_err(),
            InstallError::Conflict
        ));
    }
    // The same key updates.
    let updated = env
        .install(
            &signed("org.example.app", "1.1.0", &key(4)),
            SecurityLevel::High,
        )
        .unwrap();
    assert_eq!(updated.record.version.to_string(), "1.1.0");
    // After removal the id is free again.
    env.store.remove("org.example.app").unwrap();
    env.install(
        &signed("org.example.app", "1.0.0", &key(5)),
        SecurityLevel::High,
    )
    .unwrap();
}

#[test]
fn an_unsigned_app_cannot_become_signed_by_another() {
    let env = Env::new("binding-none");
    env.install(&unsigned("org.example.app", "1.0.0"), SecurityLevel::Low)
        .unwrap();
    let other = signed("org.example.app", "1.1.0", &key(6));
    assert!(matches!(
        env.install(&other, SecurityLevel::Low).unwrap_err(),
        InstallError::Conflict
    ));
}

#[test]
fn versions_do_not_go_back() {
    let env = Env::new("rollback");
    env.install(
        &signed("org.example.app", "1.2.0", &key(7)),
        SecurityLevel::High,
    )
    .unwrap();
    assert!(matches!(
        env.install(
            &signed("org.example.app", "1.1.9", &key(7)),
            SecurityLevel::High
        )
        .unwrap_err(),
        InstallError::Rollback
    ));
    env.install(
        &signed("org.example.app", "1.2.0", &key(7)),
        SecurityLevel::High,
    )
    .unwrap();
}

#[test]
fn bad_input_leaves_nothing_behind() {
    let env = Env::new("bad");
    let cases: Vec<Vec<u8>> = vec![
        b"not a zip".to_vec(),
        zip(&[("other", b"x")], None),
        zip(&[("package.json", b"{")], None),
        zip(
            &[(
                "package.json",
                br#"{"id":"../x","name":"a","version":"1.0.0"}"#,
            )],
            None,
        ),
        zip(
            &[(
                "package.json",
                br#"{"id":"org.x.y","name":"a","version":"1.0"}"#,
            )],
            None,
        ),
    ];
    for bytes in cases {
        assert!(env.install(&bytes, SecurityLevel::Low).is_err());
    }
    assert_eq!(env.temp_files(), 0);
    assert_eq!(
        std::fs::read_dir(env.dir.join("store/apps"))
            .unwrap()
            .count(),
        0
    );
    let missing = install::install(
        &env.store,
        Path::new("/nonexistent/file.pak"),
        &Trust::default(),
        SecurityLevel::Low,
        &|_| true,
    );
    assert!(matches!(missing.unwrap_err(), InstallError::Io(_)));
}

#[test]
fn the_stored_file_is_read_only_and_the_store_private() {
    use std::os::unix::fs::PermissionsExt;
    let env = Env::new("perms");
    env.install(
        &signed("org.example.app", "1.0.0", &key(8)),
        SecurityLevel::High,
    )
    .unwrap();
    let pak_path = env.store.pak_path("org.example.app").unwrap();
    assert_eq!(
        std::fs::metadata(pak_path).unwrap().permissions().mode() & 0o777,
        0o400
    );
    assert_eq!(
        std::fs::metadata(env.dir.join("store"))
            .unwrap()
            .permissions()
            .mode()
            & 0o777,
        0o700
    );
    assert!(env.store.pak_path("../escape").is_err());
}
