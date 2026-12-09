//! The broker end to end, without the socket: who is calling, what is allowed, what is logged.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

use broker::Parts;
use broker::{Answer, Auth, Broker, ConfirmRequest, Executor, Peer, Ui, peer};
use install::{SecurityLevel, Trust};
use permissions::Permission;
use serde_json::{Value, json};
use testutil::{key, signed, unsigned};

const APP: &str = "org.example.app";
const SETTINGS: &str = "org.luana.settings";

#[derive(Default)]
struct Shared {
    confirms: Vec<String>,
    executed: Vec<String>,
    answer: Option<Answer>,
    ticked: Vec<String>,
    accept: bool,
}

struct MockUi(Rc<RefCell<Shared>>);
impl Ui for MockUi {
    fn confirm(&mut self, request: &ConfirmRequest<'_>) -> Answer {
        let mut shared = self.0.borrow_mut();
        shared.confirms.push(request.operation.to_owned());
        shared.answer.clone().unwrap_or(Answer::Refused)
    }
    fn permissions_dialog(&mut self, _app: &str, permissions: &[Permission]) -> Vec<Permission> {
        let shared = self.0.borrow();
        permissions
            .iter()
            .filter(|p| shared.ticked.contains(&p.to_string()))
            .cloned()
            .collect()
    }
    fn ask_permission(&mut self, _app: &str, _permission: &Permission) -> bool {
        self.0.borrow().accept
    }
}

struct MockAuth;
impl Auth for MockAuth {
    fn check(&self, password: &str) -> bool {
        password == "right"
    }
}

struct MockExecutor(Rc<RefCell<Shared>>);
impl Executor for MockExecutor {
    fn execute(&mut self, operation: &str, _args: &Value, app: &str) -> Result<Value, String> {
        self.0
            .borrow_mut()
            .executed
            .push(format!("{app}:{operation}"));
        Ok(json!("done"))
    }
}

struct Env {
    dir: PathBuf,
    broker: Broker,
    shared: Rc<RefCell<Shared>>,
    clock: Rc<RefCell<u64>>,
}

fn parts(shared: &Rc<RefCell<Shared>>, clock: &Rc<RefCell<u64>>) -> Parts {
    let clock = Rc::clone(clock);
    Parts {
        ui: Box::new(MockUi(Rc::clone(shared))),
        auth: Box::new(MockAuth),
        executor: Box::new(MockExecutor(Rc::clone(shared))),
        lists: Box::new(|_, value| value == "listed"),
        clock: Box::new(move || *clock.borrow()),
    }
}

impl Env {
    fn new(name: &str) -> Self {
        let dir =
            std::env::temp_dir().join(format!("luana-broker-test-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let shared = Rc::new(RefCell::new(Shared::default()));
        let clock = Rc::new(RefCell::new(1000));
        let broker = Broker::open(&dir, parts(&shared, &clock)).unwrap();
        Self {
            dir,
            broker,
            shared,
            clock,
        }
    }

    fn reopen(&mut self) {
        self.broker = Broker::open(&self.dir, parts(&self.shared, &self.clock)).unwrap();
    }

    /// Installs an app; `system` means signed with a project key.
    fn install(&mut self, id: &str, system: bool, declared: &[&str]) {
        let signer = key(9);
        let bytes = if system {
            signed(id, "1.0.0", &signer)
        } else {
            unsigned(id, "1.0.0")
        };
        let file = self.dir.join("input.pak");
        std::fs::write(&file, bytes).unwrap();
        let trust = Trust {
            project_keys: vec![signer.verifying_key().to_bytes()],
        };
        install::install(
            self.broker.installed(),
            &file,
            &trust,
            SecurityLevel::Low,
            &|_| true,
        )
        .unwrap();
        let list: Vec<Permission> = declared
            .iter()
            .map(|d| Permission::parse(d).unwrap())
            .collect();
        self.broker
            .permissions_mut()
            .unwrap()
            .declare(id, &list, system, 1);
    }

    fn call(&mut self, who: &Peer, method: &str, params: Value) -> Value {
        self.broker
            .handle(who, &json!({ "id": 1, "method": method, "params": params }))
    }

    fn audit(&self) -> String {
        std::fs::read_to_string(self.dir.join("audit.log")).unwrap_or_default()
    }
}

impl Drop for Env {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn app(id: &str) -> Peer {
    Peer::App(id.to_owned())
}

fn error_of(response: &Value) -> (&str, Option<&str>) {
    let error = &response["error"];
    (error["name"].as_str().unwrap(), error["reason"].as_str())
}

#[test]
fn the_peer_is_read_from_the_whole_cgroup_path() {
    let line = |path: &str| format!("0::{path}\n");
    assert_eq!(
        peer::from_cgroup(&line("/luana.slice/luana-app-org.example.app.scope")),
        app(APP)
    );
    assert_eq!(
        peer::from_cgroup(&line("/luana.slice/luana-host.service")),
        Peer::Host
    );
    for path in [
        "/",
        "/user.slice/luana-host.service",
        "/luana.slice/luana-app-org.example.app.scope/child",
        "/luana.slice/luana-app-org.example.app.scope/luana-host.service",
        "/luana.slice/luana-host.service/luana-app-org.example.app.scope",
        "/other/luana.slice/luana-app-org.example.app.scope",
        "/luana.slice/luana-app-..%2fx.scope",
        "/luana.slice/luana-app-.scope",
        "/luana.slice/luana-app-UPPER.case.scope",
    ] {
        assert_eq!(peer::from_cgroup(&line(path)), Peer::Unknown, "{path}");
    }
    assert_eq!(peer::from_cgroup("1:name=systemd:/x\n"), Peer::Unknown);
    assert_eq!(peer::from_cgroup(""), Peer::Unknown);
}

#[test]
fn strangers_and_unknown_apps_are_refused() {
    let mut env = Env::new("strangers");
    let response = env.call(
        &Peer::Unknown,
        "permissions.query",
        json!({ "permission": "camera" }),
    );
    assert_eq!(error_of(&response).0, "Unauthorized");
    let response = env.call(
        &app("org.nobody.here"),
        "permissions.query",
        json!({ "permission": "camera" }),
    );
    assert_eq!(error_of(&response).0, "UnknownApp");
    env.install(APP, false, &[]);
    // The host must name the app; an app cannot use `app` or `userAction` to claim more.
    assert_eq!(
        error_of(&env.call(
            &Peer::Host,
            "permissions.query",
            json!({ "permission": "camera" })
        ))
        .0,
        "BadRequest"
    );
    let response = env.call(&app(APP), "nothing", json!({}));
    assert_eq!(error_of(&response).0, "BadRequest");
    let response = env.broker.handle(&app(APP), &json!({ "id": 7 }));
    assert_eq!(error_of(&response).0, "BadRequest");
    assert_eq!(response["id"], 7);
}

#[test]
fn first_launch_and_checks() {
    let mut env = Env::new("first");
    env.install(APP, false, &["camera", "files.read:documents"]);
    env.shared.borrow_mut().ticked = vec!["camera".into()];
    let before = env.call(
        &app(APP),
        "permissions.check",
        json!({ "permission": "camera" }),
    );
    assert_eq!(error_of(&before), ("PermissionDenied", Some("unasked")));

    // An app cannot run its own first-launch dialog; the host does.
    let own = env.call(&app(APP), "permissions.firstLaunch", json!({}));
    assert_eq!(error_of(&own).0, "BadRequest");
    let done = env.call(
        &Peer::Host,
        "permissions.firstLaunch",
        json!({ "app": APP }),
    );
    assert_eq!(done["result"]["granted"], json!(["camera"]));
    assert_eq!(done["result"]["denied"], json!(["files.read:documents"]));

    let ok = env.call(
        &app(APP),
        "permissions.check",
        json!({ "permission": "camera" }),
    );
    assert_eq!(ok["result"]["allowed"], true);
    let no = env.call(
        &app(APP),
        "permissions.check",
        json!({ "permission": "files.read:documents" }),
    );
    assert_eq!(no["error"]["canAsk"], true);
    let state = env.call(
        &app(APP),
        "permissions.query",
        json!({ "permission": "location" }),
    );
    assert_eq!(state["result"]["state"], "undeclared");
    // What was decided is on disk and in the audit log (sensitive permissions only).
    env.reopen();
    let ok = env.call(
        &app(APP),
        "permissions.check",
        json!({ "permission": "camera" }),
    );
    assert_eq!(ok["result"]["allowed"], true);
    assert!(env.audit().contains("\"permission\":\"camera\""));
}

#[test]
fn asking_again_needs_a_gesture_the_host_reports() {
    let mut env = Env::new("gesture");
    env.install(APP, false, &["microphone"]);
    env.call(
        &Peer::Host,
        "permissions.firstLaunch",
        json!({ "app": APP }),
    );
    let params = json!({ "permission": "microphone", "userAction": true });
    // The app claims a gesture itself: ignored.
    let response = env.call(&app(APP), "permissions.request", params.clone());
    assert_eq!(
        error_of(&response),
        ("PermissionDenied", Some("no-user-action"))
    );
    env.shared.borrow_mut().accept = true;
    let mut from_host = params;
    from_host["app"] = json!(APP);
    let response = env.call(&Peer::Host, "permissions.request", from_host);
    assert_eq!(response["result"]["granted"], true);
}

#[test]
fn operations_follow_the_catalog() {
    let mut env = Env::new("ops");
    env.install(
        APP,
        false,
        &["operations:set-brightness", "operations:reboot"],
    );
    env.shared.borrow_mut().ticked = vec![
        "operations:set-brightness".into(),
        "operations:reboot".into(),
    ];
    env.call(
        &Peer::Host,
        "permissions.firstLaunch",
        json!({ "app": APP }),
    );
    let brightness = json!({ "operation": "set-brightness", "args": { "percent": 30 } });

    let response = env.call(&app(APP), "operations.request", brightness.clone());
    assert_eq!(response["result"], "done");
    assert_eq!(
        env.shared.borrow().executed,
        [format!("{APP}:set-brightness")]
    );

    for (operation, reason) in [
        ("set-hostname", "system-only"),
        ("become-root", "denied-by-policy"),
        ("sudo", "not-in-catalog"),
    ] {
        let response = env.call(
            &app(APP),
            "operations.request",
            json!({ "operation": operation, "args": {} }),
        );
        assert_eq!(
            error_of(&response),
            ("OperationError", Some(reason)),
            "{operation}"
        );
    }
    let response = env.call(
        &app(APP),
        "operations.request",
        json!({ "operation": "set-brightness", "args": { "percent": 300 } }),
    );
    assert_eq!(
        error_of(&response),
        ("OperationError", Some("bad-arguments"))
    );
    // Not declared: a permission error that names the operation.
    let response = env.call(
        &app(APP),
        "operations.request",
        json!({ "operation": "suspend", "args": {} }),
    );
    assert_eq!(
        error_of(&response),
        ("PermissionDenied", Some("not-declared"))
    );
    assert_eq!(response["error"]["scope"], "suspend");

    // `confirm` through the host, which reports the gesture; the user refuses, then agrees.
    let reboot = json!({ "operation": "reboot", "args": {}, "app": APP, "userAction": true });
    let no_gesture = env.call(
        &app(APP),
        "operations.request",
        json!({ "operation": "reboot", "args": {} }),
    );
    assert_eq!(
        error_of(&no_gesture),
        ("OperationError", Some("no-user-action"))
    );
    let refused = env.call(&Peer::Host, "operations.request", reboot.clone());
    assert_eq!(error_of(&refused), ("OperationError", Some("user-refused")));
    env.shared.borrow_mut().answer = Some(Answer::Confirmed);
    assert_eq!(
        env.call(&Peer::Host, "operations.request", reboot)["result"],
        "done"
    );
    assert_eq!(env.shared.borrow().confirms, ["reboot", "reboot"]);

    let log = env.audit();
    assert!(log.contains("\"outcome\":\"done\"") && log.contains("\"outcome\":\"user-refused\""));
    assert!(
        log.contains("\"attack\":true"),
        "become-root is logged as an attack"
    );
    assert!(!log.contains("\"percent\":"), "values never reach the log");
}

#[test]
fn passwords_are_checked_and_locked() {
    let mut env = Env::new("password");
    env.install(SETTINGS, true, &[]);
    let level =
        |value: &str| json!({ "operation": "set-security-level", "args": { "level": value } });
    env.shared.borrow_mut().answer = Some(Answer::Confirmed);
    // A confirmation without the password is not enough.
    let response = env.call(&app(SETTINGS), "operations.request", level("high"));
    assert_eq!(
        error_of(&response),
        ("OperationError", Some("user-refused"))
    );
    env.shared.borrow_mut().answer = Some(Answer::Password("wrong".into()));
    for tries in 0..3 {
        // Spread out, so the limit of three dialogs a minute is not what refuses.
        *env.clock.borrow_mut() += 25;
        let response = env.call(&app(SETTINGS), "operations.request", level("high"));
        assert_eq!(
            error_of(&response),
            ("OperationError", Some("user-refused")),
            "try {tries}"
        );
    }
    // Locked, even for the right password.
    env.shared.borrow_mut().answer = Some(Answer::Password("right".into()));
    *env.clock.borrow_mut() += 1;
    let response = env.call(&app(SETTINGS), "operations.request", level("high"));
    assert_eq!(
        error_of(&response),
        ("OperationError", Some("rate-limited"))
    );
    *env.clock.borrow_mut() += 61;
    let response = env.call(&app(SETTINGS), "operations.request", level("low"));
    assert_eq!(response["result"], Value::Null);
    assert_eq!(env.broker.level(), SecurityLevel::Low);
    env.reopen();
    assert_eq!(
        env.broker.level(),
        SecurityLevel::Low,
        "the level survives a restart"
    );
    assert!(env.audit().contains("\"kind\":\"security-level\""));
    assert!(!env.audit().contains("wrong"));
}

#[test]
fn settings_revoke_and_the_services_are_told() {
    let mut env = Env::new("revoke");
    env.install(SETTINGS, true, &[]);
    env.install(APP, false, &["camera"]);
    env.shared.borrow_mut().ticked = vec!["camera".into()];
    env.call(
        &Peer::Host,
        "permissions.firstLaunch",
        json!({ "app": APP }),
    );
    let revoke = json!({ "operation": "set-app-permission",
        "args": { "app": APP, "permission": "camera", "scope": "", "state": "denied" } });
    // An ordinary app cannot touch the permissions of another.
    let response = env.call(&app(APP), "operations.request", revoke.clone());
    assert_eq!(error_of(&response), ("OperationError", Some("system-only")));
    assert_eq!(
        env.call(&app(SETTINGS), "operations.request", revoke)["result"],
        Value::Null
    );
    let no = env.call(
        &app(APP),
        "permissions.check",
        json!({ "permission": "camera" }),
    );
    assert_eq!(error_of(&no), ("PermissionDenied", Some("revoked")));
    let revoked = env.broker.take_revocations();
    assert_eq!(revoked.len(), 1);
    assert_eq!(revoked[0].0, APP);
    assert!(env.broker.take_revocations().is_empty());
}

#[test]
fn removing_an_app_removes_its_permissions() {
    let mut env = Env::new("remove");
    env.install(SETTINGS, true, &[]);
    env.install(APP, false, &["camera"]);
    env.shared.borrow_mut().answer = Some(Answer::Confirmed);
    let remove = json!({ "operation": "remove-app", "args": { "app": APP, "keep-data": false } });
    assert_eq!(
        env.call(&app(SETTINGS), "operations.request", remove)["result"],
        Value::Null
    );
    let gone = env.call(
        &app(APP),
        "permissions.query",
        json!({ "permission": "camera" }),
    );
    assert_eq!(error_of(&gone).0, "UnknownApp");
}

#[test]
fn a_damaged_permission_store_refuses_everything() {
    let mut env = Env::new("damaged");
    env.install(APP, false, &["camera"]);
    env.broker.commit_permissions(&[]).unwrap();
    std::fs::write(env.dir.join("permissions.json"), "{ not json").unwrap();
    env.reopen();
    let response = env.call(
        &app(APP),
        "permissions.check",
        json!({ "permission": "camera" }),
    );
    assert_eq!(error_of(&response).0, "Unavailable");
}

#[test]
fn an_unreadable_level_is_high() {
    let mut env = Env::new("level");
    assert_eq!(env.broker.level(), SecurityLevel::Medium);
    std::fs::write(env.dir.join("security-level"), "banana").unwrap();
    env.reopen();
    assert_eq!(env.broker.level(), SecurityLevel::High);
}
