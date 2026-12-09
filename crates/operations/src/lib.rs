//! The catalog of system operations and the checks of a call (`docs/operations.md`,
//! decisions D-080 and D-081).
//!
//! Nobody has root: what needs privileges is a named operation of [`CATALOG`], which is
//! compiled in and cannot be changed by any file or message. [`check_call`] runs the checks
//! of section 1 of the document in order and says what the broker must do next; it does
//! not perform anything itself.

mod audit;
mod catalog;
mod check;
mod limits;
mod value;

pub use audit::{AuditEntry, Outcome};
pub use catalog::{Arg, ArgType, CATALOG, Kind, Operation, Policy, Who};
pub use check::{
    Caller, CallerClass, Checked, Decision, Environment, PermissionState, Reason, Refusal,
    check_call,
};
pub use limits::{PasswordGate, RateLimiter};
