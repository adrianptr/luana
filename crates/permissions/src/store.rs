//! States and transitions: section 5 of `docs/permissions.md`, and the decision of
//! section 6.

use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::io::{self, Write};
use std::path::Path;

use crate::id::Permission;

/// The state of one (app, permission) pair.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    /// Declared, not asked yet.
    Unasked,
    /// Given by the user.
    Granted,
    /// Deselected, refused or revoked.
    Denied,
    /// Refused twice: the app cannot ask again.
    Blocked,
}

impl State {
    fn as_str(self) -> &'static str {
        match self {
            Self::Unasked => "unasked",
            Self::Granted => "granted",
            Self::Denied => "denied",
            Self::Blocked => "blocked",
        }
    }

    fn parse(text: &str) -> Option<Self> {
        [Self::Unasked, Self::Granted, Self::Denied, Self::Blocked]
            .into_iter()
            .find(|state| state.as_str() == text)
    }
}

/// The error of a refused call (section 12).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PermissionDenied {
    /// The area that was needed.
    pub permission: String,
    /// What was asked.
    pub scope: String,
    /// `not-declared`, `unasked`, `denied`, `blocked`, `revoked`, `out-of-scope` or
    /// `no-user-action`.
    pub reason: &'static str,
    /// Whether `system.permissions.request` can still be tried.
    pub can_ask: bool,
}

impl PermissionDenied {
    fn new(requested: &Permission, reason: &'static str, can_ask: bool) -> Self {
        Self {
            permission: requested.area().to_owned(),
            scope: requested.scope().unwrap_or_default().to_owned(),
            reason,
            can_ask,
        }
    }
}

/// A change of state, for the audit log (section 11: sensitive and critical ones).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    /// The app.
    pub app: String,
    /// The permission.
    pub permission: Permission,
    /// The state before, `None` if it did not exist.
    pub from: Option<State>,
    /// The state after, `None` if it was removed.
    pub to: Option<State>,
}

#[derive(Debug, Clone)]
struct Entry {
    permission: Permission,
    state: State,
    refusals: u8,
    /// Set when the user revoked it from Settings, to answer `revoked` instead of `denied`.
    revoked: bool,
    changed: u64,
}

/// The broker's store of permissions, kept in one file.
#[derive(Debug, Default)]
pub struct Store {
    apps: HashMap<String, BTreeMap<String, Entry>>,
}

const FORMAT_VERSION: u64 = 1;
/// The second refusal blocks (D-065).
const BLOCKING_REFUSALS: u8 = 2;

impl Store {
    /// An empty store.
    pub fn new() -> Self {
        Self::default()
    }

    fn set(
        &mut self,
        app: &str,
        permission: &Permission,
        state: State,
        refusals: u8,
        revoked: bool,
        now: u64,
    ) -> Change {
        let entries = self.apps.entry(app.to_owned()).or_default();
        let from = entries
            .get(&permission.to_string())
            .map(|entry| entry.state);
        entries.insert(
            permission.to_string(),
            Entry {
                permission: permission.clone(),
                state,
                refusals,
                revoked,
                changed: now,
            },
        );
        Change {
            app: app.to_owned(),
            permission: permission.clone(),
            from,
            to: Some(state),
        }
    }

    /// Sets what an app declares, at installation and at every update (section 5.3):
    /// new permissions start `unasked` (`granted` for a system app), the ones no longer
    /// declared are removed with their state, the others keep theirs.
    pub fn declare(
        &mut self,
        app: &str,
        declared: &[Permission],
        system: bool,
        now: u64,
    ) -> Vec<Change> {
        let mut changes = Vec::new();
        let keep: Vec<String> = declared.iter().map(Permission::to_string).collect();
        if let Some(entries) = self.apps.get_mut(app) {
            let gone: Vec<String> = entries
                .keys()
                .filter(|key| !keep.contains(key))
                .cloned()
                .collect();
            for key in gone {
                if let Some(entry) = entries.remove(&key) {
                    changes.push(Change {
                        app: app.to_owned(),
                        permission: entry.permission,
                        from: Some(entry.state),
                        to: None,
                    });
                }
            }
        }
        let state = if system {
            State::Granted
        } else {
            State::Unasked
        };
        for permission in declared {
            if self.state(app, permission).is_none() {
                changes.push(self.set(app, permission, state, 0, false, now));
            }
        }
        // An app with nothing declared still exists in the store.
        self.apps.entry(app.to_owned()).or_default();
        changes
    }

    /// The permissions waiting for the dialog of the first launch or of an update.
    pub fn unasked(&self, app: &str) -> Vec<Permission> {
        self.apps.get(app).map_or_else(Vec::new, |entries| {
            entries
                .values()
                .filter(|entry| entry.state == State::Unasked)
                .map(|entry| entry.permission.clone())
                .collect()
        })
    }

    /// The answer of the dialog (section 5.1): the `unasked` permissions that were left
    /// ticked become `granted`, the others `denied`, which counts as one refusal.
    pub fn answer_dialog(&mut self, app: &str, ticked: &[Permission], now: u64) -> Vec<Change> {
        self.unasked(app)
            .iter()
            .map(|permission| {
                if ticked.contains(permission) {
                    self.set(app, permission, State::Granted, 0, false, now)
                } else {
                    self.set(app, permission, State::Denied, 1, false, now)
                }
            })
            .collect()
    }

    /// The state of a declared permission.
    pub fn state(&self, app: &str, permission: &Permission) -> Option<State> {
        self.entry(app, permission).map(|entry| entry.state)
    }

    fn entry(&self, app: &str, permission: &Permission) -> Option<&Entry> {
        self.apps.get(app)?.get(&permission.to_string())
    }

    /// `system.permissions.request` (section 5.2): `ask` shows the dialog and returns the
    /// user's answer; it is called only if the permission is `denied`, not `blocked`, and
    /// the call came from a user action. Returns whether the permission is now granted.
    pub fn request(
        &mut self,
        app: &str,
        permission: &Permission,
        user_action: bool,
        ask: impl FnOnce() -> bool,
        now: u64,
    ) -> Result<(bool, Vec<Change>), PermissionDenied> {
        let Some(entry) = self.entry(app, permission) else {
            return Err(PermissionDenied::new(permission, "not-declared", false));
        };
        match entry.state {
            State::Granted => return Ok((true, Vec::new())),
            State::Blocked => return Err(PermissionDenied::new(permission, "blocked", false)),
            // Before the first dialog the host asks, not the app.
            State::Unasked => return Err(PermissionDenied::new(permission, "unasked", false)),
            State::Denied => {}
        }
        if !user_action {
            return Err(PermissionDenied::new(permission, "no-user-action", true));
        }
        let refusals = entry.refusals;
        if ask() {
            Ok((
                true,
                vec![self.set(app, permission, State::Granted, 0, false, now)],
            ))
        } else {
            let refusals = refusals.saturating_add(1);
            let state = if refusals >= BLOCKING_REFUSALS {
                State::Blocked
            } else {
                State::Denied
            };
            Ok((
                false,
                vec![self.set(app, permission, state, refusals, false, now)],
            ))
        }
    }

    /// The user's choice in Settings: it is not a refusal, and it resets the counter.
    /// Giving a permission works from every state; revoking only changes a granted one.
    pub fn settings_set(
        &mut self,
        app: &str,
        permission: &Permission,
        grant: bool,
        now: u64,
    ) -> Result<Vec<Change>, PermissionDenied> {
        let Some(entry) = self.entry(app, permission) else {
            return Err(PermissionDenied::new(permission, "not-declared", false));
        };
        let state = entry.state;
        Ok(if grant {
            vec![self.set(app, permission, State::Granted, 0, false, now)]
        } else if state == State::Granted {
            vec![self.set(app, permission, State::Denied, 0, true, now)]
        } else {
            Vec::new()
        })
    }

    /// The decision of section 6: allowed only if some granted permission of the app covers
    /// the request. The reason of a refusal says what is missing.
    pub fn check(&self, app: &str, requested: &Permission) -> Result<(), PermissionDenied> {
        let refuse = |reason, can_ask| Err(PermissionDenied::new(requested, reason, can_ask));
        let Some(entries) = self.apps.get(app) else {
            return refuse("not-declared", false);
        };
        if !requested.is_concrete() {
            return refuse("out-of-scope", false);
        }
        let same_area: Vec<&Entry> = entries
            .values()
            .filter(|entry| entry.permission.area() == requested.area())
            .collect();
        if same_area.is_empty() {
            return refuse("not-declared", false);
        }
        let covering: Vec<&&Entry> = same_area
            .iter()
            .filter(|entry| entry.permission.covers(requested))
            .collect();
        if covering.iter().any(|entry| entry.state == State::Granted) {
            return Ok(());
        }
        // Not granted: report the best state among the entries that would have covered it.
        match covering.first() {
            None => refuse("out-of-scope", false),
            Some(entry) => match entry.state {
                State::Unasked => refuse("unasked", false),
                State::Blocked => refuse("blocked", false),
                _ if entry.revoked => refuse("revoked", true),
                _ => refuse("denied", true),
            },
        }
    }

    /// Forgets an app (removal).
    pub fn remove_app(&mut self, app: &str) -> Vec<Change> {
        self.apps
            .remove(app)
            .into_iter()
            .flat_map(BTreeMap::into_values)
            .map(|entry| Change {
                app: app.to_owned(),
                permission: entry.permission,
                from: Some(entry.state),
                to: None,
            })
            .collect()
    }

    /// Every permission of an app with its state, for Settings.
    pub fn list(&self, app: &str) -> Vec<(Permission, State)> {
        self.apps.get(app).map_or_else(Vec::new, |entries| {
            entries
                .values()
                .map(|entry| (entry.permission.clone(), entry.state))
                .collect()
        })
    }

    /// Writes the store to `path` atomically, readable by the broker only.
    pub fn save(&self, path: &Path) -> io::Result<()> {
        let apps: serde_json::Map<String, serde_json::Value> = self
            .apps
            .iter()
            .map(|(app, entries)| {
                let list: Vec<_> = entries
                    .values()
                    .map(|entry| {
                        serde_json::json!({
                            "permission": entry.permission.to_string(),
                            "state": entry.state.as_str(),
                            "refusals": entry.refusals,
                            "revoked": entry.revoked,
                            "changed": entry.changed,
                        })
                    })
                    .collect();
                (app.clone(), serde_json::Value::Array(list))
            })
            .collect();
        let text = serde_json::json!({ "version": FORMAT_VERSION, "apps": apps }).to_string();
        let temp = path.with_extension("tmp");
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(&temp)?;
        file.write_all(text.as_bytes())?;
        file.sync_all()?;
        fs::rename(temp, path)
    }

    /// Reads the store. A missing file is an empty store; a damaged one is an error, and
    /// the broker then refuses everything (section 6, point 6).
    pub fn load(path: &Path) -> io::Result<Self> {
        let bad = |why: &str| io::Error::new(io::ErrorKind::InvalidData, why.to_owned());
        let bytes = match fs::read(path) {
            Ok(bytes) => bytes,
            Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(Self::new()),
            Err(err) => return Err(err),
        };
        let value: serde_json::Value =
            serde_json::from_slice(&bytes).map_err(|_| bad("damaged store"))?;
        if value.get("version").and_then(serde_json::Value::as_u64) != Some(FORMAT_VERSION) {
            return Err(bad("unknown store version"));
        }
        let apps = value
            .get("apps")
            .and_then(|apps| apps.as_object())
            .ok_or_else(|| bad("no apps"))?;
        let mut store = Self::new();
        for (app, list) in apps {
            let entries = store.apps.entry(app.clone()).or_default();
            for item in list.as_array().ok_or_else(|| bad("bad list"))? {
                let text = |field: &str| item.get(field).and_then(|v| v.as_str());
                let permission = text("permission")
                    .and_then(|text| Permission::parse(text).ok())
                    .ok_or_else(|| bad("bad permission"))?;
                let state = text("state")
                    .and_then(State::parse)
                    .ok_or_else(|| bad("bad state"))?;
                let refusals = item.get("refusals").and_then(|v| v.as_u64()).unwrap_or(0);
                entries.insert(
                    permission.to_string(),
                    Entry {
                        permission,
                        state,
                        refusals: u8::try_from(refusals).unwrap_or(u8::MAX),
                        revoked: item
                            .get("revoked")
                            .and_then(|v| v.as_bool())
                            .unwrap_or(false),
                        changed: item.get("changed").and_then(|v| v.as_u64()).unwrap_or(0),
                    },
                );
            }
        }
        Ok(store)
    }
}
