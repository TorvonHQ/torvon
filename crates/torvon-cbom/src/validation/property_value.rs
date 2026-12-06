//! Shape tests for the text values of `torvon:` properties.

/// A property as a name and a value.
pub type Property = (String, String);

/// Longest finding or incomplete index accepted, in digits.
const MAX_INDEX_DIGITS: usize = 9;

/// A non-empty run of at most ten ASCII digits.
pub fn is_decimal(text: &str) -> bool {
    !text.is_empty() && text.len() <= 10 && text.bytes().all(|b| b.is_ascii_digit())
}

/// A decimal integer without leading zeros, short enough to print.
pub fn is_index(text: &str) -> bool {
    is_decimal(text) && text.len() <= MAX_INDEX_DIGITS && (text == "0" || !text.starts_with('0'))
}

#[cfg(test)]
mod tests {
    use super::{is_decimal, is_index};

    #[test]
    fn decimals_are_short_runs_of_digits() {
        assert!(is_decimal("0"));
        assert!(is_decimal("2048"));
        assert!(!is_decimal(""));
        assert!(!is_decimal("12a"));
        assert!(!is_decimal("12345678901"));
    }

    #[test]
    fn indexes_have_no_leading_zeros() {
        assert!(is_index("0"));
        assert!(is_index("17"));
        assert!(!is_index("007"));
        assert!(!is_index("1234567890"));
    }
}
