//! The audit entry of one call (section 7 of `docs/operations.md`).

use crate::catalog::{Operation, Policy};
use crate::check::{Caller, CallerClass, Refusal};

/// How a call ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    /// Done.
    Done,
    /// Refused, with the reason text.
    Refused(&'static str),
    /// Allowed and tried, but failed.
    Failed,
}

/// One line of the audit log.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuditEntry {
    /// Seconds since 1970.
    pub time: u64,
    /// The app id.
    pub app: String,
    /// `system` or `app`.
    pub class: &'static str,
    /// The operation name, as asked (cleaned and cut if it is not in the catalog).
    pub operation: String,
    /// Names of the arguments of the catalog that were given; never their values.
    pub arguments: Vec<&'static str>,
    /// The policy, when the operation exists.
    pub policy: Option<&'static str>,
    /// How it ended.
    pub outcome: &'static str,
    /// Whether it looks like an attack.
    pub attack: bool,
}

const MAX_NAME: usize = 64;

fn policy_name(policy: Policy) -> &'static str {
    match policy {
        Policy::Allow => "allow",
        Policy::Confirm => "confirm",
        Policy::ConfirmPassword => "confirm+pw",
        Policy::Deny => "deny",
    }
}

impl AuditEntry {
    /// Builds the entry of a call.
    pub fn new(
        time: u64,
        caller: &Caller,
        name: &str,
        args: &serde_json::Value,
        outcome: Outcome,
        refusal: Option<Refusal>,
    ) -> Self {
        let operation = Operation::find(name);
        let arguments = operation.map_or_else(Vec::new, |found| {
            found
                .args
                .iter()
                .map(|arg| arg.name)
                .filter(|arg| args.get(*arg).is_some())
                .collect()
        });
        // A name that is not in the catalog comes from the app: keep it harmless.
        let clean: String = name
            .chars()
            .map(|c| if c.is_control() { '?' } else { c })
            .take(MAX_NAME)
            .collect();
        Self {
            time,
            app: caller.app.clone(),
            class: match caller.class {
                CallerClass::System => "system",
                CallerClass::App => "app",
            },
            operation: clean,
            arguments,
            policy: operation.map(|found| policy_name(found.policy)),
            outcome: match outcome {
                Outcome::Done => "done",
                Outcome::Refused(reason) => reason,
                Outcome::Failed => "failed",
            },
            attack: refusal.is_some_and(Refusal::is_attack),
        }
    }

    /// The entry as one line of JSON.
    pub fn to_json_line(&self) -> String {
        serde_json::json!({
            "time": self.time,
            "app": self.app,
            "class": self.class,
            "operation": self.operation,
            "arguments": self.arguments,
            "policy": self.policy,
            "outcome": self.outcome,
            "attack": self.attack,
        })
        .to_string()
    }
}
