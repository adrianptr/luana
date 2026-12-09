//! Who is on the other end of the socket (`docs/permissions.md`, section 6, point 1).
//!
//! The kernel reports the process (`SO_PEERCRED`); its control group, which only the system
//! can set, names the app. Nothing the peer writes is used to say who it is.

use std::os::unix::net::UnixStream;

use rustix::net::sockopt::socket_peercred;

/// The peer of a connection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Peer {
    /// A process of the app with this id.
    App(String),
    /// The app host, which speaks for an app and reports the user's gestures.
    Host,
    /// Anything else: refused.
    Unknown,
}

const APP_PREFIX: &str = "/luana.slice/luana-app-";
const APP_SUFFIX: &str = ".scope";
const HOST_PATH: &str = "/luana.slice/luana-host.service";

/// Reads the peer from the lines of `/proc/<pid>/cgroup`.
///
/// The whole path must match: a process in a sub-group of an app, or in a group that only
/// ends in a good-looking name, is [`Peer::Unknown`], so nobody can borrow an identity by
/// creating a group.
pub fn from_cgroup(text: &str) -> Peer {
    let Some(path) = text.lines().find_map(|line| line.strip_prefix("0::")) else {
        return Peer::Unknown;
    };
    if path == HOST_PATH {
        return Peer::Host;
    }
    path.strip_prefix(APP_PREFIX)
        .and_then(|rest| rest.strip_suffix(APP_SUFFIX))
        .filter(|id| install::valid_id(id))
        .map_or(Peer::Unknown, |id| Peer::App(id.to_owned()))
}

/// Identifies the peer of a connected socket.
pub fn identify(stream: &UnixStream) -> Peer {
    let Ok(credentials) = socket_peercred(stream) else {
        return Peer::Unknown;
    };
    let pid = credentials.pid.as_raw_nonzero().get();
    std::fs::read_to_string(format!("/proc/{pid}/cgroup"))
        .map_or(Peer::Unknown, |text| from_cgroup(&text))
}
