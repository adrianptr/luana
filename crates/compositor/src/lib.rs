//! The Luana Wayland compositor, on Smithay (D-007, D-013).
//!
//! This crate is the part of the compositor that speaks the Wayland protocol and keeps the
//! list of windows: [`Server`] listens on a socket, serves `wl_compositor`, `wl_shm` and
//! `xdg_shell`, and reports the windows apps have opened. Showing them on a screen (DRM,
//! the renderer) is the job of the next layers, which need the system libraries of the
//! image and are tested there (D-083).

mod screen;
mod server;
mod state;

pub use screen::{Frame, Screen};
pub use server::Server;
pub use state::WindowInfo;
