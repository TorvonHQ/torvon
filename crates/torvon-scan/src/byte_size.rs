//! Reads a size such as `2MiB` from the command line into bytes.

const UNITS: [(&str, u64); 3] = [("KiB", 1024), ("MiB", 1024 * 1024), ("B", 1)];

/// Parses `<number><unit>` where the unit is `B`, `KiB` or `MiB`. Returns `None` for
/// anything else, including a number without a unit and a value that overflows.
pub fn parse_byte_size(text: &str) -> Option<u64> {
    let (digits, factor) = UNITS
        .iter()
        .find_map(|(unit, factor)| text.strip_suffix(unit).map(|digits| (digits, *factor)))?;
    if digits.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    digits.parse::<u64>().ok()?.checked_mul(factor)
}

#[cfg(test)]
mod tests {
    use super::parse_byte_size;

    #[test]
    fn each_unit_is_read() {
        assert_eq!(parse_byte_size("100B"), Some(100));
        assert_eq!(parse_byte_size("512KiB"), Some(524_288));
        assert_eq!(parse_byte_size("2MiB"), Some(2_097_152));
    }

    #[test]
    fn zero_is_valid() {
        assert_eq!(parse_byte_size("0B"), Some(0));
    }

    #[test]
    fn a_missing_unit_or_number_is_refused() {
        for text in [
            "", "100", "MiB", "B", "1.5MiB", "-1B", "1 MiB", "1mib", "1GiB",
        ] {
            assert_eq!(parse_byte_size(text), None, "{text}");
        }
    }

    #[test]
    fn a_value_that_overflows_is_refused() {
        assert_eq!(parse_byte_size("18446744073709551615MiB"), None);
        assert_eq!(parse_byte_size("99999999999999999999999B"), None);
    }
}
