//! Checks of argument values (section 4 of `docs/operations.md`).

use serde_json::Value;

use crate::catalog::ArgType;
use crate::check::Environment;

/// Descriptors that can accompany one call.
const MAX_DESCRIPTORS: i64 = 8;
/// Longest secret.
const MAX_SECRET: usize = 256;

fn plain_text(text: &str, min: usize, max: usize) -> bool {
    let length = text.chars().count();
    length >= min && length <= max && !text.chars().any(char::is_control)
}

fn hostname(text: &str) -> bool {
    (1..=63).contains(&text.len())
        && !text.starts_with('-')
        && !text.ends_with('-')
        && text
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
}

/// Whether `value` satisfies `ty`.
pub(crate) fn valid(ty: ArgType, value: &Value, env: &dyn Environment) -> bool {
    match ty {
        ArgType::Enum(choices) => value.as_str().is_some_and(|text| choices.contains(&text)),
        ArgType::Int(min, max) => value
            .as_i64()
            .is_some_and(|number| (min..=max).contains(&number)),
        ArgType::Bool => value.is_boolean(),
        ArgType::Text(min, max) => value
            .as_str()
            .is_some_and(|text| plain_text(text, min, max)),
        ArgType::Hostname => value.as_str().is_some_and(hostname),
        ArgType::Secret => value
            .as_str()
            .is_some_and(|text| plain_text(text, 0, MAX_SECRET)),
        ArgType::AppId => value.as_str().is_some_and(|id| env.is_installed(id)),
        ArgType::File => value
            .as_i64()
            .is_some_and(|index| (0..MAX_DESCRIPTORS).contains(&index)),
        ArgType::Listed(kind) => value.as_str().is_some_and(|text| env.is_listed(kind, text)),
    }
}
