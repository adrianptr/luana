//! The broker (decisions D-005, D-063, D-080): the one process that decides what an app may
//! do and that performs what needs privileges.
//!
//! Layers, from the socket inwards: [`peer`] says who is connected, from the kernel and
//! never from the message; [`Broker::handle`] answers one request, using the permission
//! store, the catalog of operations and the installed apps; [`AuditLog`] records what the
//! documents say it must. The dialogs, the password and the operations that need helper
//! programs are behind traits, so the decisions can be tested without any of them.

mod audit_log;
mod core;
pub mod peer;
mod server;

pub use audit_log::AuditLog;
pub use core::{Answer, Auth, Broker, ConfirmRequest, Executor, Parts, Ui};
pub use peer::Peer;
pub use server::serve;
