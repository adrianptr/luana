//! The checks of a call, in the order of section 1 of `docs/operations.md`.

use serde_json::Value;

use crate::catalog::{Kind, Operation, Policy, Who};
use crate::limits::RateLimiter;
use crate::value;

/// Who is asking, as the broker knows it from the connection (never from the message).
#[derive(Debug, Clone)]
pub struct Caller {
    /// The app id.
    pub app: String,
    /// System app or other app.
    pub class: CallerClass,
    /// Whether the user acted in the app shortly before the call.
    pub recent_user_action: bool,
}

/// The classes of section 2.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CallerClass {
    /// Signed with a project key.
    System,
    /// Any other app.
    App,
}

/// The state of the permission `operations:<name>` for an app (`docs/permissions.md`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PermissionState {
    /// The manifest does not declare it.
    NotDeclared,
    /// Declared, not asked yet.
    Unasked,
    /// The user denied it.
    Denied,
    /// Blocked after refusals.
    Blocked,
    /// Granted.
    Granted,
    /// Granted and then revoked.
    Revoked,
}

/// What the checks need to know about the system.
pub trait Environment {
    /// The state of `operations:<operation>` for `app`.
    fn permission(&self, app: &str, operation: &str) -> PermissionState;
    /// Whether an app with this id is installed.
    fn is_installed(&self, id: &str) -> bool;
    /// Whether the value is in the list of the system.
    fn is_listed(&self, kind: Kind, value: &str) -> bool;
}

/// Why an operation was refused, other than for a permission (section 6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reason {
    /// Not in the catalog.
    NotInCatalog,
    /// A system operation asked by another app.
    SystemOnly,
    /// A `deny` operation.
    DeniedByPolicy,
    /// An argument is missing, unknown or invalid.
    BadArguments,
    /// The user refused in the dialog.
    UserRefused,
    /// No user action before the call.
    NoUserAction,
    /// Too many confirmations.
    RateLimited,
    /// Allowed and tried, but did not succeed.
    Failed,
}

impl Reason {
    /// The text of the `reason` field.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::NotInCatalog => "not-in-catalog",
            Self::SystemOnly => "system-only",
            Self::DeniedByPolicy => "denied-by-policy",
            Self::BadArguments => "bad-arguments",
            Self::UserRefused => "user-refused",
            Self::NoUserAction => "no-user-action",
            Self::RateLimited => "rate-limited",
            Self::Failed => "failed",
        }
    }
}

/// A refused call: a `PermissionDenied` or an `OperationError` for the app.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    /// The permission is not granted; the state says why.
    Permission(PermissionState),
    /// Any other reason.
    Operation(Reason),
}

impl Refusal {
    /// The `reason` text for the app and for the audit log.
    pub fn reason(self) -> &'static str {
        match self {
            Self::Operation(reason) => reason.as_str(),
            Self::Permission(PermissionState::NotDeclared) => "not-declared",
            Self::Permission(PermissionState::Unasked) => "unasked",
            Self::Permission(PermissionState::Denied) => "denied",
            Self::Permission(PermissionState::Blocked) => "blocked",
            Self::Permission(PermissionState::Revoked) => "revoked",
            Self::Permission(PermissionState::Granted) => "granted",
        }
    }

    /// Whether the audit log marks this call as an attack attempt (section 7).
    pub fn is_attack(self) -> bool {
        matches!(
            self,
            Self::Operation(Reason::NotInCatalog | Reason::SystemOnly | Reason::DeniedByPolicy)
                | Self::Permission(PermissionState::NotDeclared)
        )
    }
}

/// A call that passed every check.
#[derive(Debug, Clone)]
pub struct Checked {
    /// The operation.
    pub operation: &'static Operation,
    /// The arguments, checked.
    pub args: Value,
}

/// What the broker does next.
#[derive(Debug, Clone)]
pub enum Decision {
    /// Perform the operation.
    Execute(Checked),
    /// Show the confirmation dialog first; with the password if `password` is true.
    Confirm {
        /// The call, to perform if the user confirms.
        checked: Checked,
        /// Whether the user must type their password.
        password: bool,
    },
}

/// Checks a call: the operation exists, the caller may ask and holds the permission, the
/// arguments are valid, and the policy and the limits allow it.
pub fn check_call(
    name: &str,
    args: &Value,
    caller: &Caller,
    env: &dyn Environment,
    limiter: &mut RateLimiter,
    now: u64,
) -> Result<Decision, Refusal> {
    let operation = Operation::find(name).ok_or(Refusal::Operation(Reason::NotInCatalog))?;
    // Nobody can hold a permission for these, so they are refused before anything else.
    if operation.policy == Policy::Deny {
        return Err(Refusal::Operation(Reason::DeniedByPolicy));
    }
    if operation.who == Who::System && caller.class != CallerClass::System {
        return Err(Refusal::Operation(Reason::SystemOnly));
    }
    if caller.class == CallerClass::App {
        match env.permission(&caller.app, name) {
            PermissionState::Granted => {}
            state => return Err(Refusal::Permission(state)),
        }
    }
    check_arguments(operation, args, env)?;
    let checked = Checked {
        operation,
        args: args.clone(),
    };
    match operation.policy {
        Policy::Allow => Ok(Decision::Execute(checked)),
        Policy::Confirm | Policy::ConfirmPassword => {
            if caller.class == CallerClass::App && !caller.recent_user_action {
                return Err(Refusal::Operation(Reason::NoUserAction));
            }
            if !limiter.allow(&caller.app, now) {
                return Err(Refusal::Operation(Reason::RateLimited));
            }
            Ok(Decision::Confirm {
                checked,
                password: operation.policy == Policy::ConfirmPassword,
            })
        }
        Policy::Deny => Err(Refusal::Operation(Reason::DeniedByPolicy)),
    }
}

/// The arguments must be an object with exactly the arguments of the operation.
fn check_arguments(
    operation: &Operation,
    args: &Value,
    env: &dyn Environment,
) -> Result<(), Refusal> {
    let bad = Refusal::Operation(Reason::BadArguments);
    let object = args.as_object().ok_or(bad)?;
    if object.len() != operation.args.len() {
        return Err(bad);
    }
    for arg in operation.args {
        let given = object.get(arg.name).ok_or(bad)?;
        if !value::valid(arg.ty, given, env) {
            return Err(bad);
        }
    }
    Ok(())
}
