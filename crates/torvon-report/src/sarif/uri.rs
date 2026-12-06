//! A relative path as a SARIF `uri`.

use std::fmt::Write;

/// The path with every byte outside the URI unreserved set and `/` written as `%XX`, so a control
/// character, a bidirectional mark or a space never reaches the file as itself.
pub(super) fn percent_encoded(path: &str) -> String {
    let mut uri = String::with_capacity(path.len());
    for byte in path.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~' | b'/') {
            uri.push(char::from(byte));
        } else {
            // Writing to a String cannot fail.
            let _ = write!(uri, "%{byte:02X}");
        }
    }
    uri
}

#[cfg(test)]
mod tests {
    use super::percent_encoded;

    #[test]
    fn unreserved_bytes_and_the_separator_pass_unchanged() {
        assert_eq!(
            percent_encoded("src/a-b_c.d~e/F1.java"),
            "src/a-b_c.d~e/F1.java"
        );
    }

    #[test]
    fn every_other_byte_is_written_per_byte() {
        assert_eq!(percent_encoded("a b%\n"), "a%20b%25%0A");
        assert_eq!(percent_encoded("信"), "%E4%BF%A1");
    }
}
