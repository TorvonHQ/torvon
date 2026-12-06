//! From bytes to a JSON value: UTF-8, an optional byte-order mark, then JSON.

use super::verdict::InputProblem;
use serde_json::Value;

/// The UTF-8 byte-order mark that some Windows tools write first.
const BYTE_ORDER_MARK: &[u8] = &[0xEF, 0xBB, 0xBF];

/// Parses a CBOM document. Errors carry a position only, never the text.
pub fn parse_json(bytes: &[u8]) -> Result<Value, InputProblem> {
    let bytes = bytes.strip_prefix(BYTE_ORDER_MARK).unwrap_or(bytes);
    let text = std::str::from_utf8(bytes).map_err(|_| InputProblem::NotUtf8)?;
    serde_json::from_str(text).map_err(|error| InputProblem::NotJson {
        line: error.line(),
        column: error.column(),
    })
}

#[cfg(test)]
mod tests {
    use super::parse_json;
    use crate::validation::verdict::InputProblem;

    #[test]
    fn plain_json_is_parsed() {
        assert!(parse_json(br#"{"a":1}"#).is_ok());
    }

    #[test]
    fn one_leading_byte_order_mark_is_skipped() {
        assert!(parse_json(b"\xEF\xBB\xBF{}").is_ok());
    }

    #[test]
    fn invalid_utf8_is_reported() {
        assert_eq!(parse_json(&[0x7b, 0xff]), Err(InputProblem::NotUtf8));
    }

    #[test]
    fn a_syntax_error_reports_a_position_only() {
        let result = parse_json(b"{\n  \"a\": nope\n}");
        assert!(matches!(result, Err(InputProblem::NotJson { line: 2, .. })));
    }

    #[test]
    fn empty_input_is_not_json() {
        assert!(matches!(parse_json(b""), Err(InputProblem::NotJson { .. })));
    }
}
