//! The part of `package.json` the installer needs (the full format is `docs/manifest.md`,
//! Phase 4; the permission catalog check is added there).

use std::cmp::Ordering;

/// Longest app id.
const MAX_ID: usize = 128;

/// A version `major.minor.patch`, numbers only.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Version(pub u32, pub u32, pub u32);

impl Version {
    /// Parses `1.2.3`; anything else is refused.
    pub fn parse(text: &str) -> Option<Self> {
        let mut parts = text.split('.');
        let mut number = || {
            let part = parts.next()?;
            let plain = !part.is_empty()
                && part.len() <= 9
                && part.bytes().all(|byte| byte.is_ascii_digit());
            plain.then(|| part.parse().ok()).flatten()
        };
        let version = Self(number()?, number()?, number()?);
        parts.next().is_none().then_some(version)
    }
}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Version {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.0, self.1, self.2).cmp(&(other.0, other.1, other.2))
    }
}

impl std::fmt::Display for Version {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}.{}.{}", self.0, self.1, self.2)
    }
}

/// What the installer reads from `package.json`.
#[derive(Debug, Clone)]
pub struct Manifest {
    /// The app id: lowercase reverse-domain name, also a directory name of the store.
    pub id: String,
    /// The name shown to the user.
    pub name: String,
    /// The version.
    pub version: Version,
}

/// Whether `id` is a valid app id: at least two dot-separated segments of lowercase
/// letters, digits and `-`, none empty or starting with `-`.
pub(crate) fn valid_id(id: &str) -> bool {
    id.len() <= MAX_ID
        && id.split('.').count() >= 2
        && id.split('.').all(|segment| {
            !segment.is_empty()
                && !segment.starts_with('-')
                && segment
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        })
}

impl Manifest {
    /// Reads and checks the bytes of `package.json`.
    pub fn parse(bytes: &[u8]) -> Result<Self, String> {
        let value: serde_json::Value =
            serde_json::from_slice(bytes).map_err(|err| format!("not valid JSON: {err}"))?;
        let text = |field: &str| {
            value
                .get(field)
                .and_then(serde_json::Value::as_str)
                .map(str::to_owned)
                .ok_or_else(|| format!("`{field}` is missing or not a string"))
        };
        let id = text("id")?;
        if !valid_id(&id) {
            return Err(format!("`id` {id:?} is not a valid app id"));
        }
        let version = text("version")?;
        let version = Version::parse(&version)
            .ok_or_else(|| format!("`version` {version:?} is not major.minor.patch"))?;
        Ok(Self {
            id,
            name: text("name")?,
            version,
        })
    }
}
