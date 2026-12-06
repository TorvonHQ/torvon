//! The official 1.6 schema does not pin `specVersion`, so this check does.

use super::verdict::Violation;
use crate::CYCLONEDX_SPEC_VERSION;
use serde_json::Value;

/// Longest version text that is echoed back.
const MAX_ECHOED_CHARS: usize = 16;

/// A violation at `/specVersion` when the document declares another version.
pub fn check(document: &Value) -> Option<Violation> {
    let found = document.get("specVersion")?.as_str()?;
    if found == CYCLONEDX_SPEC_VERSION {
        return None;
    }
    let message = if looks_like_version(found) {
        format!("specVersion is {found}, expected {CYCLONEDX_SPEC_VERSION}")
    } else {
        format!("unrecognized specVersion, expected {CYCLONEDX_SPEC_VERSION}")
    };
    Some(Violation::new("/specVersion", message))
}

/// Digits separated by single dots, short enough to be a version and not a payload.
fn looks_like_version(text: &str) -> bool {
    !text.is_empty()
        && text.chars().count() <= MAX_ECHOED_CHARS
        && text
            .split('.')
            .all(|part| !part.is_empty() && part.chars().all(|c| c.is_ascii_digit()))
}

#[cfg(test)]
mod tests {
    use super::check;
    use serde_json::json;

    #[test]
    fn the_supported_version_passes() {
        assert!(check(&json!({"specVersion": "1.6"})).is_none());
    }

    #[test]
    fn another_version_is_named() {
        let violation = check(&json!({"specVersion": "1.5"})).expect("violation");
        assert_eq!(violation.pointer, "/specVersion");
        assert!(violation.message.contains("1.5"));
    }

    #[test]
    fn text_that_is_not_a_version_is_not_echoed() {
        let violation =
            check(&json!({"specVersion": "FAKE-SECRET-DO-NOT-USE"})).expect("violation");
        assert!(!violation.message.contains("FAKE"));
    }

    #[test]
    fn a_missing_or_mistyped_version_is_left_to_the_schema() {
        assert!(check(&json!({})).is_none());
        assert!(check(&json!({"specVersion": 1.6})).is_none());
    }
}
