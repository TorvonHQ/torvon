//! Fixed message texts and pointer sanitizing.
//!
//! Messages are chosen by the kind of problem and never quote the document, so a
//! field that holds key material cannot leak through an error line.

/// A required property is absent.
pub const MISSING_PROPERTY: &str = "required property is missing";
/// The value has the wrong JSON type.
pub const WRONG_TYPE: &str = "value has the wrong type";
/// The value is not one of the allowed values.
pub const NOT_ALLOWED_VALUE: &str = "value is not one of the allowed values";
/// The object has a property the schema does not allow.
pub const UNEXPECTED_PROPERTY: &str = "unexpected property";
/// The text does not match the required pattern or format.
pub const PATTERN_MISMATCH: &str = "value does not match the required pattern";
/// A number or length is outside the allowed range.
pub const OUT_OF_RANGE: &str = "value is out of range";
/// Any other schema rule.
pub const RULE_BROKEN: &str = "value breaks a schema rule";

/// Longest pointer segment printed, in characters.
const MAX_SEGMENT_CHARS: usize = 64;

/// Cuts every segment of a JSON pointer at 64 characters and replaces anything that is not
/// visible ASCII (control, bidirectional and other format characters) with `?`.
pub fn safe_pointer(raw: &str) -> String {
    raw.split('/')
        .map(safe_segment)
        .collect::<Vec<_>>()
        .join("/")
}

fn safe_segment(segment: &str) -> String {
    let mut out = String::new();
    for (count, ch) in segment.chars().enumerate() {
        if count == MAX_SEGMENT_CHARS {
            out.push_str("...");
            break;
        }
        out.push(if ch.is_ascii_graphic() { ch } else { '?' });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::safe_pointer;

    #[test]
    fn a_plain_pointer_is_unchanged() {
        assert_eq!(safe_pointer("/components/0/name"), "/components/0/name");
        assert_eq!(safe_pointer(""), "");
    }

    #[test]
    fn a_long_segment_is_cut() {
        let long = format!("/{}", "FAKE-SECRET-DO-NOT-USE".repeat(10));
        let safe = safe_pointer(&long);
        assert!(safe.ends_with("..."));
        assert!(safe.chars().count() <= 1 + 64 + 3);
    }

    #[test]
    fn anything_but_visible_ascii_is_replaced() {
        let safe = safe_pointer("/a\u{1b}b\nc\u{202e}d e");
        assert_eq!(safe, "/a?b?c?d?e");
    }
}
