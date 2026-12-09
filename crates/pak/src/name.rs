//! Rules for entry names (section 3 of `docs/pak-format.md`).

use crate::error::PakError;

/// Longest path segment, in bytes.
const MAX_SEGMENT: usize = 255;
/// Longest whole path, in bytes.
const MAX_PATH: usize = 1024;

/// Checks a name taken from an archive and returns it as text.
///
/// A name ending in `/` is a directory entry. The rules: valid UTF-8, no control
/// characters, relative, no `\`, no empty, `.` or `..` segment, no drive letter.
pub(crate) fn validate(raw: &[u8]) -> Result<&str, PakError> {
    let unsafe_name = || PakError::UnsafeName(String::from_utf8_lossy(raw).into_owned());
    let name = std::str::from_utf8(raw).map_err(|_| unsafe_name())?;
    if name.is_empty() || name.len() > MAX_PATH || name.starts_with('/') {
        return Err(unsafe_name());
    }
    if name.chars().any(|c| c == '\\' || c.is_control()) {
        return Err(unsafe_name());
    }
    let path = name.strip_suffix('/').unwrap_or(name);
    for (index, segment) in path.split('/').enumerate() {
        let drive_letter = index == 0
            && segment.len() == 2
            && segment.ends_with(':')
            && segment.as_bytes()[0].is_ascii_alphabetic();
        if segment.is_empty()
            || segment == "."
            || segment == ".."
            || segment.len() > MAX_SEGMENT
            || drive_letter
        {
            return Err(unsafe_name());
        }
    }
    Ok(name)
}

/// The name without the trailing `/` of a directory entry.
pub(crate) fn without_slash(name: &str) -> &str {
    name.strip_suffix('/').unwrap_or(name)
}
