//! Permission ids and scopes: sections 2 and 3 of `docs/permissions.md`.

use std::fmt;

use operations::{Operation, Policy, Who};

/// How a permission is shown and warned about; it never changes how it is checked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Level {
    /// No special warning.
    Normal,
    /// Personal data or devices.
    Sensitive,
    /// Can do serious harm.
    Critical,
}

/// What follows the `:` of an id.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ScopeKind {
    /// No scope.
    None,
    /// A place (section 3.1).
    Place,
    /// A host (section 3.2).
    Host,
    /// An operation of the catalog (`docs/operations.md`).
    Operation,
}

/// The areas of the catalog (section 3), with their scope and level.
pub const AREAS: &[(&str, ScopeKind, Level)] = &[
    ("files.read", ScopeKind::Place, Level::Sensitive),
    ("files.write", ScopeKind::Place, Level::Sensitive),
    ("network", ScopeKind::Host, Level::Normal),
    ("process", ScopeKind::None, Level::Critical),
    ("camera", ScopeKind::None, Level::Sensitive),
    ("microphone", ScopeKind::None, Level::Sensitive),
    ("location", ScopeKind::None, Level::Sensitive),
    ("clipboard.read", ScopeKind::None, Level::Sensitive),
    ("clipboard.write", ScopeKind::None, Level::Normal),
    ("notifications", ScopeKind::None, Level::Normal),
    ("background", ScopeKind::None, Level::Normal),
    ("devices.usb", ScopeKind::None, Level::Sensitive),
    ("devices.bluetooth", ScopeKind::None, Level::Sensitive),
    ("devices.handoff", ScopeKind::None, Level::Sensitive),
    ("devices.share", ScopeKind::None, Level::Sensitive),
    ("webview", ScopeKind::None, Level::Normal),
    ("native-code", ScopeKind::None, Level::Critical),
    ("operations", ScopeKind::Operation, Level::Critical),
];

/// The places of section 3.1.
pub const PLACES: &[&str] = &[
    "documents",
    "downloads",
    "pictures",
    "music",
    "videos",
    "desktop",
    "external",
    "home",
];

/// Why an id is not valid.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError(pub String);

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid permission: {}", self.0)
    }
}

impl std::error::Error for ParseError {}

/// A permission: an area and, for most, a scope.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Permission {
    area: &'static str,
    kind: ScopeKind,
    level: Level,
    scope: Option<String>,
}

fn error(why: &str) -> ParseError {
    ParseError(why.to_owned())
}

/// Splits `host[:port]`.
fn split_port(scope: &str) -> Result<(&str, Option<u16>), ParseError> {
    match scope.split_once(':') {
        None => Ok((scope, None)),
        Some((host, port)) => {
            let number: u16 = port.parse().map_err(|_| error("bad port"))?;
            if number == 0 || number.to_string() != port {
                return Err(error("bad port"));
            }
            Ok((host, Some(number)))
        }
    }
}

fn valid_label(label: &str) -> bool {
    (1..=63).contains(&label.len())
        && !label.starts_with('-')
        && !label.ends_with('-')
        && label
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// A host of section 3.2: lowercase ASCII (already in IDNA form), no IP literal.
fn valid_host(host: &str, wildcard_allowed: bool) -> bool {
    // A wildcard needs two labels after it: `*.com` would cover a whole top-level domain.
    let name = match host.strip_prefix("*.") {
        Some(rest) if wildcard_allowed => rest,
        _ => host,
    };
    let labels: Vec<&str> = name.split('.').collect();
    let numeric_end = labels
        .last()
        .is_some_and(|last| last.bytes().all(|b| b.is_ascii_digit()));
    name.len() <= 253
        && labels.len() >= 2
        && !numeric_end
        && labels.iter().all(|label| valid_label(label))
}

impl Permission {
    /// Parses `area` or `area:scope`; a request to the broker uses the same form.
    pub fn parse(text: &str) -> Result<Self, ParseError> {
        let (area_text, scope) = match text.split_once(':') {
            Some((area, scope)) => (area, Some(scope)),
            None => (text, None),
        };
        let &(area, kind, level) = AREAS
            .iter()
            .find(|(name, ..)| *name == area_text)
            .ok_or_else(|| error("not in the catalog"))?;
        let scope = match (kind, scope) {
            (ScopeKind::None, None) => None,
            (ScopeKind::None, Some(_)) => return Err(error("this permission has no scope")),
            (_, None) => return Err(error("a scope is needed")),
            (ScopeKind::Place, Some(place)) if PLACES.contains(&place) => Some(place),
            (ScopeKind::Place, Some(_)) => return Err(error("unknown place")),
            (ScopeKind::Host, Some(host)) => {
                let ok = match host {
                    "local" | "*" => true,
                    _ => {
                        let (name, _) = split_port(host)?;
                        valid_host(name, true)
                    }
                };
                if !ok {
                    return Err(error("bad host"));
                }
                Some(host)
            }
            (ScopeKind::Operation, Some(name)) => {
                let usable = Operation::find(name)
                    .is_some_and(|op| op.who == Who::Any && op.policy != Policy::Deny);
                if !usable {
                    return Err(error("no such operation for apps"));
                }
                Some(name)
            }
        };
        Ok(Self {
            area,
            kind,
            level,
            scope: scope.map(str::to_owned),
        })
    }

    /// The area, e.g. `files.read`.
    pub fn area(&self) -> &'static str {
        self.area
    }

    /// The scope, if any.
    pub fn scope(&self) -> Option<&str> {
        self.scope.as_deref()
    }

    /// The level, raised for the scopes that deserve it (`home`, any host).
    pub fn level(&self) -> Level {
        match self.scope.as_deref() {
            Some("home" | "*") => Level::Critical,
            _ => self.level,
        }
    }

    /// Whether a grant of `self` covers a request for `requested`.
    pub fn covers(&self, requested: &Self) -> bool {
        if self.area != requested.area {
            return false;
        }
        let (Some(granted), Some(asked)) = (self.scope.as_deref(), requested.scope.as_deref())
        else {
            return self.scope.is_none() && requested.scope.is_none();
        };
        match self.kind {
            ScopeKind::None => true,
            // `home` is everything in the user's folder, but not removable media.
            ScopeKind::Place => granted == asked || (granted == "home" && asked != "external"),
            ScopeKind::Operation => granted == asked,
            ScopeKind::Host => host_covers(granted, asked),
        }
    }

    /// Whether this is a permission a request can name: no wildcard host.
    pub fn is_concrete(&self) -> bool {
        self.scope
            .as_deref()
            .is_none_or(|scope| !scope.contains('*') || self.kind != ScopeKind::Host)
    }
}

fn host_covers(granted: &str, asked: &str) -> bool {
    if granted == "*" {
        return true;
    }
    if granted == "local" || asked == "local" {
        return granted == asked;
    }
    let (Ok((grant_host, grant_port)), Ok((ask_host, ask_port))) =
        (split_port(granted), split_port(asked))
    else {
        return false;
    };
    // A grant without a port covers the default port only; one with a port, that port.
    if grant_port != ask_port {
        return false;
    }
    match grant_host.strip_prefix("*.") {
        Some(domain) => ask_host == domain || ask_host.ends_with(&format!(".{domain}")),
        None => grant_host == ask_host,
    }
}

impl fmt::Display for Permission {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.scope {
            Some(scope) => write!(f, "{}:{scope}", self.area),
            None => f.write_str(self.area),
        }
    }
}
