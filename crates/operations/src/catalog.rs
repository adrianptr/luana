//! The catalog itself: section 5 of `docs/operations.md`, one row per operation.
//! A test compares this table with the document, so the two cannot drift apart.

/// Who may ask for an operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Who {
    /// System apps only (`S` in the document).
    System,
    /// Any app that holds the permission (`A`).
    Any,
}

/// What happens to a call that passed the other checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Policy {
    /// Done if the caller holds the permission.
    Allow,
    /// A system dialog, answered by the user, covers this one call.
    Confirm,
    /// Like `Confirm`, and the user types their password.
    ConfirmPassword,
    /// Refused for everybody.
    Deny,
}

/// The type of an argument and its check (section 4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArgType {
    /// One of the listed strings.
    Enum(&'static [&'static str]),
    /// An integer within the range, both ends included.
    Int(i64, i64),
    /// A boolean.
    Bool,
    /// Text of `min` to `max` characters, without control characters.
    Text(usize, usize),
    /// A host name: 1 to 63 letters, digits and `-`, not starting or ending with `-`.
    Hostname,
    /// A secret (a Wi-Fi passphrase): like text, and never logged.
    Secret,
    /// The id of an installed app.
    AppId,
    /// A file the user picked, passed as the index of a descriptor sent with the call.
    File,
    /// A value that must be in a list the system keeps.
    Listed(Kind),
}

/// The lists of the system a [`ArgType::Listed`] argument is checked against.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Wi-Fi networks seen or saved.
    Ssid,
    /// Locales and keyboard layouts.
    Locale,
    /// The tz database.
    Zone,
    /// Removable devices present.
    RemovableDevice,
}

/// A named argument; all are required.
#[derive(Debug, Clone, Copy)]
pub struct Arg {
    /// The name in the call.
    pub name: &'static str,
    /// Its type.
    pub ty: ArgType,
}

/// One row of the catalog.
#[derive(Debug, Clone, Copy)]
pub struct Operation {
    /// The name, in `kebab-case`.
    pub name: &'static str,
    /// Who may ask.
    pub who: Who,
    /// The policy.
    pub policy: Policy,
    /// The arguments.
    pub args: &'static [Arg],
}

const fn arg(name: &'static str, ty: ArgType) -> Arg {
    Arg { name, ty }
}

const fn op(name: &'static str, who: Who, policy: Policy, args: &'static [Arg]) -> Operation {
    Operation {
        name,
        who,
        policy,
        args,
    }
}

const PERMISSIONS: &[&str] = &[
    "files.read",
    "files.write",
    "network",
    "process",
    "camera",
    "microphone",
    "location",
    "clipboard.read",
    "clipboard.write",
    "notifications",
    "background",
    "devices.usb",
    "devices.bluetooth",
    "devices.handoff",
    "devices.share",
    "webview",
    "native-code",
    "operations",
];

const NO_ARGS: &[Arg] = &[];

/// The fixed catalog (D-080).
pub const CATALOG: &[Operation] = &[
    // 5.1 Security and apps
    op(
        "set-security-level",
        Who::System,
        Policy::ConfirmPassword,
        &[arg("level", ArgType::Enum(&["high", "medium", "low"]))],
    ),
    op(
        "install-package",
        Who::System,
        Policy::Allow,
        &[arg("package", ArgType::File)],
    ),
    op(
        "remove-app",
        Who::System,
        Policy::Confirm,
        &[arg("app", ArgType::AppId), arg("keep-data", ArgType::Bool)],
    ),
    op(
        "allow-unverified-app",
        Who::System,
        Policy::Confirm,
        &[arg("app", ArgType::AppId), arg("allowed", ArgType::Bool)],
    ),
    op(
        "set-app-permission",
        Who::System,
        Policy::Allow,
        &[
            arg("app", ArgType::AppId),
            arg("permission", ArgType::Enum(PERMISSIONS)),
            arg("scope", ArgType::Text(0, 128)),
            arg("state", ArgType::Enum(&["granted", "denied", "unasked"])),
        ],
    ),
    // 5.2 System updates and data
    op(
        "apply-system-update",
        Who::System,
        Policy::ConfirmPassword,
        &[arg("bundle", ArgType::File)],
    ),
    op(
        "rollback-system",
        Who::System,
        Policy::ConfirmPassword,
        NO_ARGS,
    ),
    op("erase-data", Who::System, Policy::ConfirmPassword, NO_ARGS),
    op(
        "export-logs",
        Who::System,
        Policy::Confirm,
        &[arg("destination", ArgType::File)],
    ),
    // 5.3 Power, time and language
    op("suspend", Who::Any, Policy::Allow, NO_ARGS),
    op("reboot", Who::Any, Policy::Confirm, NO_ARGS),
    op("power-off", Who::Any, Policy::Confirm, NO_ARGS),
    op(
        "set-timezone",
        Who::System,
        Policy::Allow,
        &[arg("zone", ArgType::Listed(Kind::Zone))],
    ),
    op(
        "set-clock",
        Who::System,
        Policy::Confirm,
        &[arg("time", ArgType::Int(0, 4_102_444_800))],
    ),
    op(
        "set-locale",
        Who::System,
        Policy::Allow,
        &[
            arg("locale", ArgType::Listed(Kind::Locale)),
            arg("keyboard", ArgType::Listed(Kind::Locale)),
        ],
    ),
    op(
        "set-hostname",
        Who::System,
        Policy::Allow,
        &[arg("name", ArgType::Hostname)],
    ),
    // 5.4 Network and storage
    op(
        "connect-wifi",
        Who::System,
        Policy::Allow,
        &[
            arg("ssid", ArgType::Listed(Kind::Ssid)),
            arg("secret", ArgType::Secret),
        ],
    ),
    op(
        "forget-network",
        Who::System,
        Policy::Allow,
        &[arg("ssid", ArgType::Listed(Kind::Ssid))],
    ),
    op(
        "set-network-enabled",
        Who::Any,
        Policy::Confirm,
        &[
            arg(
                "kind",
                ArgType::Enum(&["wifi", "bluetooth", "mobile", "ethernet"]),
            ),
            arg("on", ArgType::Bool),
        ],
    ),
    op(
        "mount-removable",
        Who::Any,
        Policy::Confirm,
        &[arg("device", ArgType::Listed(Kind::RemovableDevice))],
    ),
    op(
        "unmount-removable",
        Who::Any,
        Policy::Allow,
        &[arg("device", ArgType::Listed(Kind::RemovableDevice))],
    ),
    op(
        "format-removable",
        Who::System,
        Policy::ConfirmPassword,
        &[
            arg("device", ArgType::Listed(Kind::RemovableDevice)),
            arg("label", ArgType::Text(0, 11)),
        ],
    ),
    op(
        "set-brightness",
        Who::Any,
        Policy::Allow,
        &[arg("percent", ArgType::Int(0, 100))],
    ),
    // 5.5 Never allowed
    op("become-root", Who::System, Policy::Deny, NO_ARGS),
    op("run-as-root", Who::System, Policy::Deny, NO_ARGS),
    op("load-kernel-module", Who::System, Policy::Deny, NO_ARGS),
    op("write-sysctl", Who::System, Policy::Deny, NO_ARGS),
    op("write-boot-config", Who::System, Policy::Deny, NO_ARGS),
    op(
        "disable-signature-check",
        Who::System,
        Policy::Deny,
        NO_ARGS,
    ),
    op("change-project-keys", Who::System, Policy::Deny, NO_ARGS),
    op("mount-arbitrary", Who::System, Policy::Deny, NO_ARGS),
    op("bind-privileged-port", Who::System, Policy::Deny, NO_ARGS),
    op("change-security-policy", Who::System, Policy::Deny, NO_ARGS),
];

impl Operation {
    /// Finds an operation by name.
    pub fn find(name: &str) -> Option<&'static Self> {
        CATALOG.iter().find(|operation| operation.name == name)
    }
}
