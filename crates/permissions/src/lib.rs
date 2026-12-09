//! The permission model of `docs/permissions.md`: ids and scopes, the states of each
//! (app, permission) pair, the transitions, and the check of a request.
//!
//! The broker owns a [`Store`]; this crate decides, it opens no sockets and shows no
//! dialogs. When it cannot decide (an unknown app, a damaged store) the answer is refusal.

mod id;
mod store;

pub use id::{AREAS, Level, PLACES, ParseError, Permission, ScopeKind};
pub use store::{Change, PermissionDenied, State, Store};
