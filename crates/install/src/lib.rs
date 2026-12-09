//! Installation of `.pak` packages (`docs/pak-format.md` section 6, `docs/security-levels.md`).
//!
//! This is the logic of `luana-install`, a function of the broker. It decides nothing by
//! itself that the documents do not say: the state of a package and the security level
//! give a [`Decision`], the binding of the app id to the key can refuse it, and only then
//! is the package moved into the [`Store`].

mod decision;
mod install;
mod manifest;
mod store;

pub use decision::{AppState, Decision, SecurityLevel, decide};
pub use install::{ConsentRequest, InstallError, Installed, Trust, install};
pub use manifest::{Manifest, Version, valid_id};
pub use store::{Record, Store};
