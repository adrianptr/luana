//! Errors of the `.pak` reader, named as in section 9 of `docs/pak-format.md`.

use std::fmt;
use std::io;

/// Why a package was refused or could not be read.
#[derive(Debug)]
#[non_exhaustive]
pub enum PakError {
    /// A structure that does not close, or a ZIP feature that is not accepted.
    Malformed(&'static str),
    /// An entry name that breaks the rules of section 3.
    UnsafeName(String),
    /// A repeated name, or two names that differ only in case.
    Duplicate(String),
    /// A limit of section 3 was passed; the text says which.
    LimitExceeded(&'static str),
    /// The local header and the central directory disagree on a field.
    HeaderMismatch(&'static str),
    /// The CRC-32 or the size of an entry does not match what it declares.
    CrcMismatch(String),
    /// The package has no signing block.
    NoSignature,
    /// The signing block is malformed or the signature does not verify.
    BadSignature(&'static str),
    /// The app id is bound to another key.
    IdKeyMismatch,
    /// There is no `package.json` at the root.
    NoManifest,
    /// `package.json` fails the manifest checks.
    BadManifest(String),
    /// The file could not be read.
    Io(io::Error),
}

impl fmt::Display for PakError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Malformed(why) => write!(f, "malformed package: {why}"),
            Self::UnsafeName(name) => write!(f, "unsafe entry name: {name:?}"),
            Self::Duplicate(name) => write!(f, "repeated entry name: {name:?}"),
            Self::LimitExceeded(limit) => write!(f, "limit exceeded: {limit}"),
            Self::HeaderMismatch(field) => {
                write!(f, "local header and central directory disagree on {field}")
            }
            Self::CrcMismatch(name) => write!(f, "contents of {name:?} do not match its header"),
            Self::NoSignature => write!(f, "the package has no signature"),
            Self::BadSignature(why) => write!(f, "bad signature: {why}"),
            Self::IdKeyMismatch => write!(f, "the app id is bound to another key"),
            Self::NoManifest => write!(f, "no package.json at the root"),
            Self::BadManifest(why) => write!(f, "bad package.json: {why}"),
            Self::Io(err) => write!(f, "cannot read the package: {err}"),
        }
    }
}

impl std::error::Error for PakError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(err) => Some(err),
            _ => None,
        }
    }
}

impl From<io::Error> for PakError {
    fn from(err: io::Error) -> Self {
        Self::Io(err)
    }
}
