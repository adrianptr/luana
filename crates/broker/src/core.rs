//! The decisions of the broker: one request in, one answer out.
//!
//! Wire format (`docs/permissions.md`, section 6): one JSON object per line,
//! `{"id": …, "method": "…", "params": {…}}`, answered by `{"id": …, "result": …}` or
//! `{"id": …, "error": {"name": …, …}}`.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use install::{AppState, SecurityLevel};
use operations::{
    AuditEntry, Caller, CallerClass, Checked, Decision, Environment, Kind, Outcome, PasswordGate,
    PermissionState, RateLimiter, Refusal, check_call,
};
use permissions::{Change, Level, Permission, PermissionDenied, State};
use serde_json::{Value, json};

use crate::audit_log::AuditLog;
use crate::peer::Peer;

/// The answer of a confirmation dialog.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answer {
    /// The user refused.
    Refused,
    /// The user confirmed.
    Confirmed,
    /// The user confirmed and typed this password.
    Password(String),
}

/// What the confirmation dialog must say.
#[derive(Debug)]
pub struct ConfirmRequest<'a> {
    /// The app that asked.
    pub app: &'a str,
    /// The operation.
    pub operation: &'a str,
    /// Its arguments, already checked.
    pub args: &'a Value,
    /// Whether the user must type their password.
    pub password: bool,
}

/// The system dialogs (R-10); the portal implements them in Phase 5.
pub trait Ui {
    /// The confirmation of one operation.
    fn confirm(&mut self, request: &ConfirmRequest<'_>) -> Answer;
    /// The dialog of the first launch: returns the permissions left ticked.
    fn permissions_dialog(&mut self, app: &str, permissions: &[Permission]) -> Vec<Permission>;
    /// The dialog of `system.permissions.request`: returns whether it was accepted.
    fn ask_permission(&mut self, app: &str, permission: &Permission) -> bool;
}

/// The check of the user's password.
pub trait Auth {
    /// Whether the password is right.
    fn check(&self, password: &str) -> bool;
}

/// The operations that need a helper program; the broker itself handles the others.
pub trait Executor {
    /// Performs an operation whose arguments have been checked.
    fn execute(&mut self, operation: &str, args: &Value, app: &str) -> Result<Value, String>;
}

type Lists = Box<dyn Fn(Kind, &str) -> bool>;
type Clock = Box<dyn Fn() -> u64>;

/// What a broker is made of.
pub struct Parts {
    /// The dialogs.
    pub ui: Box<dyn Ui>,
    /// The password check.
    pub auth: Box<dyn Auth>,
    /// The helper operations.
    pub executor: Box<dyn Executor>,
    /// Membership of the lists of the system (networks, locales, devices…).
    pub lists: Lists,
    /// Seconds since 1970.
    pub clock: Clock,
}

/// The broker.
pub struct Broker {
    installed: install::Store,
    /// `None` when the store cannot be read: everything is refused (section 6, point 6).
    permissions: Option<permissions::Store>,
    permissions_path: PathBuf,
    level: SecurityLevel,
    level_path: PathBuf,
    limiter: RateLimiter,
    gate: PasswordGate,
    audit: AuditLog,
    parts: Parts,
    revoked: Vec<(String, Permission)>,
}

fn level_name(level: SecurityLevel) -> &'static str {
    match level {
        SecurityLevel::High => "high",
        SecurityLevel::Medium => "medium",
        SecurityLevel::Low => "low",
    }
}

fn parse_level(text: &str) -> Option<SecurityLevel> {
    [
        SecurityLevel::High,
        SecurityLevel::Medium,
        SecurityLevel::Low,
    ]
    .into_iter()
    .find(|level| level_name(*level) == text)
}

fn write_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let temp = path.with_extension("tmp");
    fs::write(&temp, bytes)?;
    fs::rename(temp, path)
}

fn answer(id: &Value, result: Value) -> Value {
    json!({ "id": id, "result": result })
}

fn failure(id: &Value, name: &str, fields: Value) -> Value {
    let mut error = json!({ "name": name });
    if let (Some(target), Some(extra)) = (error.as_object_mut(), fields.as_object()) {
        target.extend(extra.clone());
    }
    json!({ "id": id, "error": error })
}

fn denied(id: &Value, denied: &PermissionDenied) -> Value {
    failure(
        id,
        "PermissionDenied",
        json!({
            "permission": denied.permission,
            "scope": denied.scope,
            "reason": denied.reason,
            "canAsk": denied.can_ask,
        }),
    )
}

fn state_name(state: Option<State>) -> &'static str {
    match state {
        None => "undeclared",
        Some(State::Unasked) => "unasked",
        Some(State::Granted) => "granted",
        Some(State::Denied) => "denied",
        Some(State::Blocked) => "blocked",
    }
}

/// What `check_call` needs to know, read from the stores.
struct Env<'a> {
    permissions: &'a permissions::Store,
    installed: &'a install::Store,
    lists: &'a Lists,
}

impl Environment for Env<'_> {
    fn permission(&self, app: &str, operation: &str) -> PermissionState {
        let Ok(permission) = Permission::parse(&format!("operations:{operation}")) else {
            return PermissionState::NotDeclared;
        };
        match self.permissions.check(app, &permission) {
            Ok(()) => PermissionState::Granted,
            Err(refused) => match refused.reason {
                "unasked" => PermissionState::Unasked,
                "denied" => PermissionState::Denied,
                "blocked" => PermissionState::Blocked,
                "revoked" => PermissionState::Revoked,
                _ => PermissionState::NotDeclared,
            },
        }
    }

    fn is_installed(&self, id: &str) -> bool {
        matches!(self.installed.record(id), Ok(Some(_)))
    }

    fn is_listed(&self, kind: Kind, value: &str) -> bool {
        (self.lists)(kind, value)
    }
}

impl Broker {
    /// Opens the broker's state in `state_dir`: the installed apps, the permissions, the
    /// security level and the audit log. A level that cannot be read is `high`.
    pub fn open(state_dir: &Path, parts: Parts) -> io::Result<Self> {
        fs::create_dir_all(state_dir)?;
        let installed = install::Store::open(state_dir.join("apps"))?;
        let permissions_path = state_dir.join("permissions.json");
        let level_path = state_dir.join("security-level");
        let level = match fs::read_to_string(&level_path) {
            Ok(text) => parse_level(text.trim()).unwrap_or(SecurityLevel::High),
            Err(err) if err.kind() == io::ErrorKind::NotFound => SecurityLevel::Medium,
            Err(_) => SecurityLevel::High,
        };
        Ok(Self {
            installed,
            permissions: permissions::Store::load(&permissions_path).ok(),
            permissions_path,
            level,
            level_path,
            limiter: RateLimiter::new(),
            gate: PasswordGate::new(),
            audit: AuditLog::open(state_dir.join("audit.log"))?,
            parts,
            revoked: Vec::new(),
        })
    }

    /// The security level in force.
    pub fn level(&self) -> SecurityLevel {
        self.level
    }

    /// The store of installed apps.
    pub fn installed(&self) -> &install::Store {
        &self.installed
    }

    /// The permissions of the apps, for the services that install and remove apps.
    pub fn permissions_mut(&mut self) -> Option<&mut permissions::Store> {
        self.permissions.as_mut()
    }

    /// Writes the permission store and records `changes` (section 5.3 of the revocation
    /// rule: whoever holds what the permission opened must close it).
    pub fn commit_permissions(&mut self, changes: &[Change]) -> io::Result<()> {
        let now = (self.parts.clock)();
        for change in changes {
            if change.permission.level() >= Level::Sensitive {
                let line = json!({
                    "time": now,
                    "kind": "permission",
                    "app": change.app,
                    "permission": change.permission.to_string(),
                    "from": state_name(change.from),
                    "to": change.to.map_or("removed", |state| state_name(Some(state))),
                });
                self.audit.append(&line.to_string())?;
            }
            let was_granted = change.from == Some(State::Granted);
            if was_granted && change.to != Some(State::Granted) {
                self.revoked
                    .push((change.app.clone(), change.permission.clone()));
            }
        }
        match &self.permissions {
            Some(store) => store.save(&self.permissions_path),
            None => Err(io::Error::other("permission store unavailable")),
        }
    }

    /// The permissions that stopped being granted since the last call: the services close
    /// what the app opened with them and tell the app (section 6, point 5).
    pub fn take_revocations(&mut self) -> Vec<(String, Permission)> {
        std::mem::take(&mut self.revoked)
    }

    /// Answers one request from `peer`.
    pub fn handle(&mut self, peer: &Peer, request: &Value) -> Value {
        let id = request.get("id").cloned().unwrap_or(Value::Null);
        let bad = |why: &str| failure(&id, "BadRequest", json!({ "message": why }));
        let (Some(method), params) = (
            request.get("method").and_then(Value::as_str),
            request.get("params").cloned().unwrap_or_else(|| json!({})),
        ) else {
            return bad("no method");
        };
        if !params.is_object() {
            return bad("params must be an object");
        }
        // The identity comes from the kernel; only the host may name an app, and only
        // the host may report a user gesture.
        let (app, user_action, host) = match peer {
            Peer::App(app) => (app.clone(), false, false),
            Peer::Host => match params.get("app").and_then(Value::as_str) {
                Some(app) if install::valid_id(app) => {
                    let gesture = params.get("userAction") == Some(&json!(true));
                    (app.to_owned(), gesture, true)
                }
                _ => return bad("the host must name the app"),
            },
            Peer::Unknown => return failure(&id, "Unauthorized", json!({})),
        };
        let class = match self.installed.record(&app) {
            Ok(Some(record)) if record.state == AppState::System => CallerClass::System,
            Ok(Some(_)) => CallerClass::App,
            _ => return failure(&id, "UnknownApp", json!({})),
        };
        if self.permissions.is_none() {
            return failure(&id, "Unavailable", json!({ "message": "permission store" }));
        }
        let caller = Caller {
            app,
            class,
            recent_user_action: user_action,
        };
        match method {
            "permissions.query" => self.query(&id, &caller, &params),
            "permissions.check" => self.check(&id, &caller, &params),
            "permissions.request" => self.request(&id, &caller, &params),
            "permissions.firstLaunch" if host => self.first_launch(&id, &caller),
            "operations.request" => self.operation(&id, &caller, &params),
            _ => bad("unknown method"),
        }
    }

    fn permission_param(params: &Value) -> Option<Permission> {
        Permission::parse(params.get("permission")?.as_str()?).ok()
    }

    fn query(&self, id: &Value, caller: &Caller, params: &Value) -> Value {
        let Some(permission) = Self::permission_param(params) else {
            return failure(id, "BadRequest", json!({ "message": "bad permission" }));
        };
        let state = self
            .permissions
            .as_ref()
            .and_then(|s| s.state(&caller.app, &permission));
        answer(id, json!({ "state": state_name(state) }))
    }

    fn check(&self, id: &Value, caller: &Caller, params: &Value) -> Value {
        let Some(permission) = Self::permission_param(params) else {
            return failure(id, "BadRequest", json!({ "message": "bad permission" }));
        };
        match self
            .permissions
            .as_ref()
            .map(|s| s.check(&caller.app, &permission))
        {
            Some(Ok(())) => answer(id, json!({ "allowed": true })),
            Some(Err(refused)) => denied(id, &refused),
            None => failure(id, "Unavailable", json!({})),
        }
    }

    fn request(&mut self, id: &Value, caller: &Caller, params: &Value) -> Value {
        let Some(permission) = Self::permission_param(params) else {
            return failure(id, "BadRequest", json!({ "message": "bad permission" }));
        };
        let now = (self.parts.clock)();
        let (Some(store), ui) = (self.permissions.as_mut(), &mut self.parts.ui) else {
            return failure(id, "Unavailable", json!({}));
        };
        let result = store.request(
            &caller.app,
            &permission,
            caller.recent_user_action,
            || ui.ask_permission(&caller.app, &permission),
            now,
        );
        match result {
            Err(refused) => denied(id, &refused),
            Ok((granted, changes)) => match self.commit_permissions(&changes) {
                Ok(()) => answer(id, json!({ "granted": granted })),
                Err(_) => failure(id, "Unavailable", json!({ "message": "cannot save" })),
            },
        }
    }

    fn first_launch(&mut self, id: &Value, caller: &Caller) -> Value {
        let now = (self.parts.clock)();
        let (Some(store), ui) = (self.permissions.as_mut(), &mut self.parts.ui) else {
            return failure(id, "Unavailable", json!({}));
        };
        let waiting = store.unasked(&caller.app);
        if waiting.is_empty() {
            return answer(id, json!({ "granted": [], "denied": [] }));
        }
        let ticked: Vec<Permission> = ui
            .permissions_dialog(&caller.app, &waiting)
            .into_iter()
            .filter(|permission| waiting.contains(permission))
            .collect();
        let changes = store.answer_dialog(&caller.app, &ticked, now);
        let names =
            |list: &[Permission]| -> Vec<String> { list.iter().map(ToString::to_string).collect() };
        let refused: Vec<Permission> = waiting
            .iter()
            .filter(|p| !ticked.contains(p))
            .cloned()
            .collect();
        match self.commit_permissions(&changes) {
            Ok(()) => answer(
                id,
                json!({ "granted": names(&ticked), "denied": names(&refused) }),
            ),
            Err(_) => failure(id, "Unavailable", json!({ "message": "cannot save" })),
        }
    }

    fn log(&mut self, entry: &AuditEntry) {
        // A log that cannot be written must not let the operation go on unrecorded.
        let _ = self.audit.append(&entry.to_json_line());
    }

    fn operation(&mut self, id: &Value, caller: &Caller, params: &Value) -> Value {
        let now = (self.parts.clock)();
        let name = params
            .get("operation")
            .and_then(Value::as_str)
            .unwrap_or("");
        let args = params.get("args").cloned().unwrap_or_else(|| json!({}));
        let Some(permissions) = self.permissions.as_ref() else {
            return failure(id, "Unavailable", json!({}));
        };
        let env = Env {
            permissions,
            installed: &self.installed,
            lists: &self.parts.lists,
        };
        let decision = check_call(name, &args, caller, &env, &mut self.limiter, now);
        let refusal_entry = |refusal: Refusal| {
            AuditEntry::new(
                now,
                caller,
                name,
                &args,
                Outcome::Refused(refusal.reason()),
                Some(refusal),
            )
        };
        let decision = match decision {
            Ok(decision) => decision,
            Err(refusal) => {
                self.log(&refusal_entry(refusal));
                return match refusal {
                    Refusal::Permission(_) => {
                        let scope = name.to_owned();
                        denied(
                            id,
                            &PermissionDenied {
                                permission: "operations".into(),
                                scope,
                                reason: refusal.reason(),
                                can_ask: matches!(
                                    refusal,
                                    Refusal::Permission(
                                        PermissionState::Denied | PermissionState::Revoked
                                    )
                                ),
                            },
                        )
                    }
                    Refusal::Operation(reason) => failure(
                        id,
                        "OperationError",
                        json!({ "operation": name, "reason": reason.as_str() }),
                    ),
                };
            }
        };
        let checked = match decision {
            Decision::Execute(checked) => checked,
            Decision::Confirm { checked, password } => {
                if let Some(reason) = self.confirm(caller, &checked, password, now) {
                    let refusal = Refusal::Operation(reason);
                    self.log(&refusal_entry(refusal));
                    return failure(
                        id,
                        "OperationError",
                        json!({ "operation": name, "reason": reason.as_str() }),
                    );
                }
                checked
            }
        };
        match self.perform(&checked, caller) {
            Ok(result) => {
                self.log(&AuditEntry::new(
                    now,
                    caller,
                    name,
                    &args,
                    Outcome::Done,
                    None,
                ));
                answer(id, result)
            }
            Err(message) => {
                self.log(&AuditEntry::new(
                    now,
                    caller,
                    name,
                    &args,
                    Outcome::Failed,
                    None,
                ));
                failure(
                    id,
                    "OperationError",
                    json!({ "operation": name, "reason": "failed", "message": message }),
                )
            }
        }
    }

    /// Shows the dialog; returns why the operation must not go on, if it must not.
    fn confirm(
        &mut self,
        caller: &Caller,
        checked: &Checked,
        password: bool,
        now: u64,
    ) -> Option<operations::Reason> {
        use operations::Reason;
        if password && !self.gate.open(now) {
            return Some(Reason::RateLimited);
        }
        let request = ConfirmRequest {
            app: &caller.app,
            operation: checked.operation.name,
            args: &checked.args,
            password,
        };
        match self.parts.ui.confirm(&request) {
            Answer::Refused => Some(Reason::UserRefused),
            Answer::Confirmed if password => Some(Reason::UserRefused),
            Answer::Confirmed => None,
            Answer::Password(typed) if password => {
                if self.parts.auth.check(&typed) {
                    self.gate.succeeded();
                    None
                } else {
                    self.gate.failed(now);
                    Some(Reason::UserRefused)
                }
            }
            Answer::Password(_) => None,
        }
    }

    /// The operations the broker does by itself; the rest go to the executor.
    fn perform(&mut self, checked: &Checked, caller: &Caller) -> Result<Value, String> {
        let args = &checked.args;
        let text = |field: &str| args.get(field).and_then(Value::as_str).unwrap_or("");
        match checked.operation.name {
            "set-security-level" => {
                let level = parse_level(text("level")).ok_or("bad level")?;
                write_atomic(&self.level_path, level_name(level).as_bytes())
                    .map_err(|err| err.to_string())?;
                self.level = level;
                let now = (self.parts.clock)();
                let line =
                    json!({ "time": now, "kind": "security-level", "level": level_name(level) });
                self.audit
                    .append(&line.to_string())
                    .map_err(|err| err.to_string())?;
                Ok(Value::Null)
            }
            "set-app-permission" => {
                let spelled = match text("scope") {
                    "" => text("permission").to_owned(),
                    scope => format!("{}:{scope}", text("permission")),
                };
                let permission = Permission::parse(&spelled).map_err(|err| err.to_string())?;
                let grant = match text("state") {
                    "granted" => true,
                    "denied" => false,
                    _ => return Err("only granted and denied can be set".into()),
                };
                let now = (self.parts.clock)();
                let store = self
                    .permissions
                    .as_mut()
                    .ok_or("permission store unavailable")?;
                let changes = store
                    .settings_set(text("app"), &permission, grant, now)
                    .map_err(|refused| refused.reason.to_owned())?;
                self.commit_permissions(&changes)
                    .map_err(|err| err.to_string())?;
                Ok(Value::Null)
            }
            "remove-app" => {
                let app = text("app");
                let store = self
                    .permissions
                    .as_mut()
                    .ok_or("permission store unavailable")?;
                let changes = store.remove_app(app);
                self.installed.remove(app).map_err(|err| err.to_string())?;
                self.commit_permissions(&changes)
                    .map_err(|err| err.to_string())?;
                Ok(Value::Null)
            }
            name => self.parts.executor.execute(name, args, &caller.app),
        }
    }
}
