//! Ids and scopes, the transitions of section 5 and the decision of section 6.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use permissions::{Level, Permission, State, Store};

const APP: &str = "org.example.app";

fn p(text: &str) -> Permission {
    Permission::parse(text).unwrap()
}

fn store_with(declared: &[&str]) -> Store {
    let mut store = Store::new();
    let list: Vec<Permission> = declared.iter().map(|text| p(text)).collect();
    store.declare(APP, &list, false, 1);
    store
}

#[test]
fn valid_and_invalid_ids() {
    for good in [
        "files.read:documents",
        "files.write:home",
        "network:api.example.com",
        "network:api.example.com:8443",
        "network:*.example.com",
        "network:local",
        "network:*",
        "camera",
        "operations:set-brightness",
        "operations:reboot",
    ] {
        assert!(Permission::parse(good).is_ok(), "{good}");
        assert_eq!(p(good).to_string(), good);
    }
    for bad in [
        "",
        "root",
        "files.read",
        "files.read:",
        "files.read:etc",
        "files.read:Documents",
        "camera:front",
        "network",
        "network:Example.com",
        "network:example",
        "network:192.168.1.1",
        "network:*.com",
        "network:a.example.com:0",
        "network:a.example.com:08080",
        "network:a.example.com:99999",
        "network:https://example.com",
        "network:exa mple.com",
        "network:-a.example.com",
        "operations:become-root",
        "operations:set-security-level",
        "operations:nonexistent",
        "operations",
        "Camera",
        "camera ",
    ] {
        assert!(Permission::parse(bad).is_err(), "{bad:?} must be refused");
    }
}

#[test]
fn levels_follow_the_catalog() {
    assert_eq!(p("network:example.com").level(), Level::Normal);
    assert_eq!(p("network:*").level(), Level::Critical);
    assert_eq!(p("files.read:documents").level(), Level::Sensitive);
    assert_eq!(p("files.read:home").level(), Level::Critical);
    assert_eq!(p("process").level(), Level::Critical);
    assert_eq!(p("operations:reboot").level(), Level::Critical);
}

#[test]
fn scopes_cover_what_they_should() {
    let covers = |grant: &str, ask: &str| p(grant).covers(&p(ask));
    assert!(covers("files.read:home", "files.read:documents"));
    assert!(!covers("files.read:home", "files.read:external"));
    assert!(!covers("files.read:documents", "files.read:downloads"));
    assert!(!covers("files.read:documents", "files.write:documents"));
    assert!(covers("network:*.example.com", "network:example.com"));
    assert!(covers("network:*.example.com", "network:a.b.example.com"));
    assert!(!covers("network:*.example.com", "network:badexample.com"));
    assert!(!covers("network:example.com", "network:a.example.com"));
    assert!(!covers("network:example.com", "network:example.com:8443"));
    assert!(covers(
        "network:example.com:8443",
        "network:example.com:8443"
    ));
    assert!(!covers("network:example.com:8443", "network:example.com"));
    assert!(covers("network:*", "network:anything.example.org"));
    assert!(covers("network:*", "network:local"));
    assert!(covers("network:local", "network:local"));
    assert!(!covers("network:local", "network:example.com"));
    assert!(!covers("network:example.com", "network:local"));
    assert!(!covers("operations:reboot", "operations:suspend"));
}

#[test]
fn first_launch_grants_and_denies() {
    let mut store = store_with(&["camera", "network:api.example.com", "files.read:documents"]);
    assert_eq!(store.unasked(APP).len(), 3);
    assert_eq!(
        store.check(APP, &p("camera")).unwrap_err().reason,
        "unasked"
    );
    let changes = store.answer_dialog(APP, &[p("camera"), p("network:api.example.com")], 2);
    assert_eq!(changes.len(), 3);
    assert_eq!(store.state(APP, &p("camera")), Some(State::Granted));
    assert_eq!(
        store.state(APP, &p("files.read:documents")),
        Some(State::Denied)
    );
    assert!(store.check(APP, &p("camera")).is_ok());
    assert!(store.unasked(APP).is_empty());
    let denied = store.check(APP, &p("files.read:documents")).unwrap_err();
    assert_eq!((denied.reason, denied.can_ask), ("denied", true));
}

#[test]
fn the_second_refusal_blocks() {
    let mut store = store_with(&["camera"]);
    store.answer_dialog(APP, &[], 2);
    // No user action: no dialog, and no refusal counted.
    let err = store
        .request(APP, &p("camera"), false, || panic!("no dialog"), 3)
        .unwrap_err();
    assert_eq!(err.reason, "no-user-action");
    // The user refuses again: blocked.
    let (granted, _) = store.request(APP, &p("camera"), true, || false, 4).unwrap();
    assert!(!granted);
    assert_eq!(store.state(APP, &p("camera")), Some(State::Blocked));
    let err = store
        .request(APP, &p("camera"), true, || panic!("no dialog"), 5)
        .unwrap_err();
    assert_eq!((err.reason, err.can_ask), ("blocked", false));
    // Only Settings gives it back, with the counter at zero.
    store.settings_set(APP, &p("camera"), true, 6).unwrap();
    assert!(store.check(APP, &p("camera")).is_ok());
    store.settings_set(APP, &p("camera"), false, 7).unwrap();
    let err = store.check(APP, &p("camera")).unwrap_err();
    assert_eq!((err.reason, err.can_ask), ("revoked", true));
    // A revocation is not a refusal: the app gets its one more chance.
    let (granted, _) = store.request(APP, &p("camera"), true, || false, 8).unwrap();
    assert!(!granted);
    assert_eq!(store.state(APP, &p("camera")), Some(State::Denied));
}

#[test]
fn asking_again_can_be_accepted() {
    let mut store = store_with(&["microphone"]);
    store.answer_dialog(APP, &[], 2);
    let (granted, changes) = store
        .request(APP, &p("microphone"), true, || true, 3)
        .unwrap();
    assert!(granted);
    assert_eq!(changes.len(), 1);
    assert!(store.check(APP, &p("microphone")).is_ok());
    // Already granted: no dialog.
    let (granted, changes) = store
        .request(APP, &p("microphone"), true, || panic!("no dialog"), 4)
        .unwrap();
    assert!(granted && changes.is_empty());
}

#[test]
fn an_unasked_permission_cannot_be_requested_by_the_app() {
    let mut store = store_with(&["camera"]);
    let err = store
        .request(APP, &p("camera"), true, || panic!("no dialog"), 2)
        .unwrap_err();
    assert_eq!(err.reason, "unasked");
    let err = store
        .request(APP, &p("location"), true, || panic!("no dialog"), 2)
        .unwrap_err();
    assert_eq!(err.reason, "not-declared");
}

#[test]
fn what_is_not_declared_or_out_of_scope_is_refused() {
    let mut store = store_with(&["files.read:documents", "network:example.com"]);
    store.answer_dialog(
        APP,
        &[p("files.read:documents"), p("network:example.com")],
        2,
    );
    assert_eq!(
        store.check(APP, &p("camera")).unwrap_err().reason,
        "not-declared"
    );
    assert_eq!(
        store
            .check(APP, &p("files.read:downloads"))
            .unwrap_err()
            .reason,
        "out-of-scope"
    );
    assert_eq!(
        store
            .check(APP, &p("network:other.com"))
            .unwrap_err()
            .reason,
        "out-of-scope"
    );
    assert_eq!(
        store
            .check(APP, &p("files.write:documents"))
            .unwrap_err()
            .reason,
        "not-declared"
    );
    assert_eq!(
        store
            .check("org.unknown.app", &p("camera"))
            .unwrap_err()
            .reason,
        "not-declared"
    );
    // A request never names a wildcard host.
    let mut wild = store_with(&["network:*"]);
    wild.answer_dialog(APP, &[p("network:*")], 2);
    assert!(wild.check(APP, &p("network:anything.com")).is_ok());
    assert_eq!(
        wild.check(APP, &p("network:*.example.com"))
            .unwrap_err()
            .reason,
        "out-of-scope"
    );
}

#[test]
fn updates_keep_states_and_follow_the_manifest() {
    let mut store = store_with(&["camera", "location"]);
    store.answer_dialog(APP, &[p("camera")], 2);
    let changes = store.declare(APP, &[p("camera"), p("microphone")], false, 3);
    // `location` is removed with its state, `microphone` starts unasked, `camera` is kept.
    assert_eq!(changes.len(), 2);
    assert_eq!(store.state(APP, &p("location")), None);
    assert_eq!(store.state(APP, &p("microphone")), Some(State::Unasked));
    assert_eq!(store.state(APP, &p("camera")), Some(State::Granted));
    assert_eq!(store.unasked(APP), vec![p("microphone")]);
}

#[test]
fn system_apps_skip_the_dialog() {
    let mut store = Store::new();
    store.declare(
        "org.luana.settings",
        &[p("files.read:home"), p("process")],
        true,
        1,
    );
    assert!(
        store
            .check("org.luana.settings", &p("files.read:documents"))
            .is_ok()
    );
    assert!(store.unasked("org.luana.settings").is_empty());
}

#[test]
fn removing_an_app_forgets_everything() {
    let mut store = store_with(&["camera"]);
    let changes = store.remove_app(APP);
    assert_eq!(changes.len(), 1);
    assert_eq!(
        store.check(APP, &p("camera")).unwrap_err().reason,
        "not-declared"
    );
}

#[test]
fn the_store_survives_a_restart_and_a_damaged_file_is_an_error() {
    let dir = std::env::temp_dir().join(format!("luana-perm-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("permissions.json");
    assert_eq!(
        Store::load(&path).unwrap().list(APP).len(),
        0,
        "missing file is empty"
    );

    let mut store = store_with(&["camera", "network:*.example.com", "files.read:documents"]);
    store.answer_dialog(APP, &[p("camera"), p("network:*.example.com")], 2);
    store.settings_set(APP, &p("camera"), false, 3).unwrap();
    store.save(&path).unwrap();

    let loaded = Store::load(&path).unwrap();
    assert_eq!(loaded.state(APP, &p("camera")), Some(State::Denied));
    assert_eq!(
        loaded.check(APP, &p("camera")).unwrap_err().reason,
        "revoked"
    );
    assert!(loaded.check(APP, &p("network:a.example.com")).is_ok());
    assert_eq!(loaded.list(APP).len(), 3);

    for damaged in [
        "",
        "{",
        r#"{"version":2,"apps":{}}"#,
        r#"{"version":1,"apps":{"a":[{"permission":"root","state":"granted"}]}}"#,
        r#"{"version":1,"apps":{"a":[{"permission":"camera","state":"maybe"}]}}"#,
    ] {
        std::fs::write(&path, damaged).unwrap();
        assert!(Store::load(&path).is_err(), "{damaged:?}");
    }
    std::fs::remove_dir_all(dir).unwrap();
}
