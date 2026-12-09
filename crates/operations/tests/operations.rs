//! The catalog against `docs/operations.md`, and every check of a call.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use operations::{
    ArgType, AuditEntry, CATALOG, Caller, CallerClass, Decision, Environment, Kind, Operation,
    Outcome, PasswordGate, PermissionState, Policy, RateLimiter, Reason, Refusal, Who, check_call,
};
use serde_json::{Map, Value, json};

struct Env {
    permission: PermissionState,
}

impl Environment for Env {
    fn permission(&self, _app: &str, _operation: &str) -> PermissionState {
        self.permission
    }
    fn is_installed(&self, id: &str) -> bool {
        id == "org.example.app"
    }
    fn is_listed(&self, _kind: Kind, value: &str) -> bool {
        value == "listed"
    }
}

const GRANTED: Env = Env {
    permission: PermissionState::Granted,
};

fn caller(class: CallerClass, action: bool) -> Caller {
    Caller {
        app: "org.example.app".into(),
        class,
        recent_user_action: action,
    }
}

/// A valid value for each type of argument.
fn sample(ty: ArgType) -> Value {
    match ty {
        ArgType::Enum(choices) => json!(choices[0]),
        ArgType::Int(min, _) => json!(min),
        ArgType::Bool => json!(true),
        ArgType::Text(..) => json!("text"),
        ArgType::Hostname => json!("my-device"),
        ArgType::Secret => json!("secret phrase"),
        ArgType::AppId => json!("org.example.app"),
        ArgType::File => json!(0),
        ArgType::Listed(_) => json!("listed"),
    }
}

fn good_args(operation: &Operation) -> Value {
    let map: Map<String, Value> = operation
        .args
        .iter()
        .map(|arg| (arg.name.to_owned(), sample(arg.ty)))
        .collect();
    Value::Object(map)
}

fn call(name: &str, args: &Value, who: &Caller, env: &Env) -> Result<Decision, Refusal> {
    check_call(name, args, who, env, &mut RateLimiter::new(), 1000)
}

/// Rows of the tables of section 5 of the document: (name, who, policy).
fn rows_of_the_document() -> Vec<(String, char, String)> {
    // Compiled in: the test also runs inside the image, where the repository is not there.
    let text = include_str!("../../../docs/operations.md");
    let section = text
        .split("## 5. Catalog")
        .nth(1)
        .unwrap()
        .split("## 6.")
        .next()
        .unwrap();
    let mut rows = Vec::new();
    let mut never_allowed = false;
    for line in section.lines() {
        never_allowed |= line.starts_with("### 5.5");
        let cells: Vec<&str> = line.split('|').map(str::trim).collect();
        let Some(name) = cells.get(1).and_then(|cell| cell.strip_prefix('`')) else {
            continue;
        };
        let name = name.trim_end_matches('`').to_owned();
        if never_allowed {
            rows.push((name, 'S', "deny".to_owned()));
        } else if cells.len() > 5 {
            rows.push((name, cells[3].chars().next().unwrap(), cells[4].to_owned()));
        }
    }
    rows
}

#[test]
fn the_catalog_matches_the_document() {
    let rows = rows_of_the_document();
    assert_eq!(rows.len(), CATALOG.len(), "different number of operations");
    for ((name, who, policy), operation) in rows.iter().zip(CATALOG) {
        assert_eq!(name, operation.name);
        let expected_who = if *who == 'S' { Who::System } else { Who::Any };
        assert_eq!(expected_who, operation.who, "{name}");
        let expected_policy = match policy.as_str() {
            "allow" => Policy::Allow,
            "confirm" => Policy::Confirm,
            "confirm+pw" => Policy::ConfirmPassword,
            _ => Policy::Deny,
        };
        assert_eq!(expected_policy, operation.policy, "{name}");
    }
}

#[test]
fn the_catalog_is_well_formed() {
    let mut seen = std::collections::HashSet::new();
    for operation in CATALOG {
        assert!(
            seen.insert(operation.name),
            "{} is listed twice",
            operation.name
        );
        assert!(
            operation
                .name
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b == b'-'),
            "{} is not kebab-case",
            operation.name
        );
        if operation.policy == Policy::Deny {
            assert!(
                operation.args.is_empty(),
                "{} takes no arguments",
                operation.name
            );
        }
    }
}

#[test]
fn every_operation_follows_its_row() {
    for operation in CATALOG {
        let args = good_args(operation);
        for (class, action) in [(CallerClass::System, false), (CallerClass::App, true)] {
            let result = call(operation.name, &args, &caller(class, action), &GRANTED);
            match (operation.policy, operation.who, class) {
                (Policy::Deny, _, _) => {
                    assert_eq!(
                        result.unwrap_err(),
                        Refusal::Operation(Reason::DeniedByPolicy)
                    );
                }
                (_, Who::System, CallerClass::App) => {
                    assert_eq!(result.unwrap_err(), Refusal::Operation(Reason::SystemOnly));
                }
                (Policy::Allow, ..) => assert!(matches!(result, Ok(Decision::Execute(_)))),
                (policy, ..) => match result.unwrap() {
                    Decision::Confirm { password, .. } => {
                        assert_eq!(
                            password,
                            policy == Policy::ConfirmPassword,
                            "{}",
                            operation.name
                        );
                    }
                    Decision::Execute(_) => panic!("{} must ask", operation.name),
                },
            }
        }
    }
}

#[test]
fn an_unknown_operation_does_not_exist() {
    for name in ["", "sudo", "Set-Brightness", "set-brightness ", "../x"] {
        let result = call(
            name,
            &json!({}),
            &caller(CallerClass::System, true),
            &GRANTED,
        );
        assert_eq!(
            result.unwrap_err(),
            Refusal::Operation(Reason::NotInCatalog),
            "{name:?}"
        );
    }
}

#[test]
fn an_app_needs_the_permission() {
    for (state, reason) in [
        (PermissionState::NotDeclared, "not-declared"),
        (PermissionState::Unasked, "unasked"),
        (PermissionState::Denied, "denied"),
        (PermissionState::Blocked, "blocked"),
        (PermissionState::Revoked, "revoked"),
    ] {
        let env = Env { permission: state };
        let args = json!({ "percent": 10 });
        let refusal = call(
            "set-brightness",
            &args,
            &caller(CallerClass::App, true),
            &env,
        )
        .unwrap_err();
        assert_eq!(refusal, Refusal::Permission(state));
        assert_eq!(refusal.reason(), reason);
    }
    // A system app needs no permission.
    let env = Env {
        permission: PermissionState::NotDeclared,
    };
    let args = json!({ "percent": 10 });
    assert!(
        call(
            "set-brightness",
            &args,
            &caller(CallerClass::System, false),
            &env
        )
        .is_ok()
    );
}

#[test]
fn bad_arguments_are_refused() {
    let who = caller(CallerClass::System, true);
    let cases = [
        ("set-brightness", json!({})),
        ("set-brightness", json!({ "percent": 101 })),
        ("set-brightness", json!({ "percent": -1 })),
        ("set-brightness", json!({ "percent": "10" })),
        ("set-brightness", json!({ "percent": 10, "extra": 1 })),
        ("set-brightness", json!([10])),
        ("set-brightness", json!(null)),
        ("set-security-level", json!({ "level": "root" })),
        ("set-hostname", json!({ "name": "-bad" })),
        ("set-hostname", json!({ "name": "bad name" })),
        ("set-hostname", json!({ "name": "a".repeat(64) })),
        ("set-hostname", json!({ "name": "" })),
        (
            "remove-app",
            json!({ "app": "org.other.app", "keep-data": true }),
        ),
        (
            "remove-app",
            json!({ "app": "org.example.app", "keep-data": "yes" }),
        ),
        ("set-timezone", json!({ "zone": "../../etc/passwd" })),
        ("install-package", json!({ "package": "/etc/passwd" })),
        ("install-package", json!({ "package": 8 })),
        (
            "format-removable",
            json!({ "device": "listed", "label": "a\nb" }),
        ),
        ("set-clock", json!({ "time": 9_999_999_999_i64 })),
        (
            "set-app-permission",
            json!({ "app": "org.example.app", "permission": "root",
            "scope": "", "state": "granted" }),
        ),
    ];
    for (name, args) in cases {
        let result = call(name, &args, &who, &GRANTED);
        assert_eq!(
            result.unwrap_err(),
            Refusal::Operation(Reason::BadArguments),
            "{name} {args}"
        );
    }
}

#[test]
fn a_dialog_needs_a_user_action_and_is_rate_limited() {
    let args = json!({});
    let without = caller(CallerClass::App, false);
    assert_eq!(
        call("reboot", &args, &without, &GRANTED).unwrap_err(),
        Refusal::Operation(Reason::NoUserAction)
    );
    let with = caller(CallerClass::App, true);
    let mut limiter = RateLimiter::new();
    for _ in 0..3 {
        assert!(check_call("reboot", &args, &with, &GRANTED, &mut limiter, 100).is_ok());
    }
    let fourth = check_call("reboot", &args, &with, &GRANTED, &mut limiter, 110);
    assert_eq!(fourth.unwrap_err(), Refusal::Operation(Reason::RateLimited));
    assert!(check_call("reboot", &args, &with, &GRANTED, &mut limiter, 161).is_ok());
    // `allow` operations are not limited.
    for _ in 0..10 {
        assert!(check_call("suspend", &args, &with, &GRANTED, &mut limiter, 161).is_ok());
    }
}

#[test]
fn three_wrong_passwords_lock_for_a_minute() {
    let mut gate = PasswordGate::new();
    assert!(gate.open(0));
    gate.failed(0);
    gate.failed(1);
    assert!(gate.open(2));
    gate.failed(2);
    assert!(!gate.open(30));
    assert!(gate.open(62));
    gate.failed(62);
    gate.succeeded();
    gate.failed(63);
    gate.failed(64);
    assert!(gate.open(65), "a right password resets the count");
}

#[test]
fn the_audit_entry_never_holds_values() {
    let who = caller(CallerClass::System, true);
    let args = json!({ "ssid": "listed", "secret": "hunter2 hunter2" });
    let entry = AuditEntry::new(5, &who, "connect-wifi", &args, Outcome::Done, None);
    let line = entry.to_json_line();
    assert!(
        !line.contains("hunter2") && !line.contains("listed"),
        "{line}"
    );
    assert_eq!(entry.arguments, ["ssid", "secret"]);
    assert_eq!(entry.policy, Some("allow"));
    assert!(!entry.attack);

    let app = caller(CallerClass::App, true);
    let refusal = call("become-root", &json!({}), &app, &GRANTED).unwrap_err();
    let entry = AuditEntry::new(
        6,
        &app,
        "become-root",
        &json!({}),
        Outcome::Refused(refusal.reason()),
        Some(refusal),
    );
    assert!(entry.attack);
    assert_eq!(entry.outcome, "denied-by-policy");

    let hostile = format!("bad\nname{}", "x".repeat(200));
    let entry = AuditEntry::new(
        7,
        &app,
        &hostile,
        &json!({}),
        Outcome::Refused("not-in-catalog"),
        None,
    );
    assert!(!entry.operation.contains('\n') && entry.operation.chars().count() <= 64);
    assert_eq!(entry.to_json_line().lines().count(), 1);
}
