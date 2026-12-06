//! The only gate through which text from a scanned file can reach a finding.
//!
//! A query may capture an algorithm name or a key size. Nothing else leaves the engine, and
//! what does leave is checked here: a value that could be key material, or is just not the
//! shape of a name, is dropped. A finding is never built from a value that fails.

/// Longest algorithm name kept, in bytes.
const MAX_ALGORITHM_BYTES: usize = 64;

/// A hex run this long (128 bits) looks like key material and not like a name.
const KEY_LIKE_HEX_RUN: usize = 32;

/// A run of letters and digits this long, holding both, looks like encoded key material. The
/// longest real algorithm names, such as `PBEWithHmacSHA512AndAES`, stay under it.
const KEY_LIKE_MIXED_RUN: usize = 30;

/// Largest key size kept, in bits.
const MAX_KEY_BITS: u32 = 65_536;

/// The algorithm name in `text` (a string literal or identifier, quotes allowed), or `None`
/// when it is not safe to keep.
#[must_use]
pub fn algorithm(text: &str) -> Option<String> {
    let name = unquote(text);
    if name.is_empty() || name.len() > MAX_ALGORITHM_BYTES {
        return None;
    }
    if !name.chars().all(allowed_char) || looks_like_key(name) {
        return None;
    }
    Some(name.to_string())
}

/// The key size in bits in an integer literal, or `None` for anything else or a value outside
/// 1 to 65536. Accepts decimal digits with `_` separators, an `L` suffix and `0x` hex.
#[must_use]
pub fn key_size(text: &str) -> Option<u32> {
    let literal = text.trim().trim_end_matches(['L', 'l']).replace('_', "");
    let value = match literal
        .strip_prefix("0x")
        .or_else(|| literal.strip_prefix("0X"))
    {
        Some(hex) => u32::from_str_radix(hex, 16).ok()?,
        None if literal.bytes().all(|b| b.is_ascii_digit()) && !literal.is_empty() => {
            literal.parse().ok()?
        }
        None => return None,
    };
    (1..=MAX_KEY_BITS).contains(&value).then_some(value)
}

fn unquote(text: &str) -> &str {
    match text
        .strip_prefix('"')
        .and_then(|rest| rest.strip_suffix('"'))
    {
        Some(inner) => inner,
        None => text,
    }
}

fn allowed_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-' | '/' | '+' | ':' | '(' | ')')
}

fn looks_like_key(name: &str) -> bool {
    name.split(|c: char| !c.is_ascii_alphanumeric()).any(|run| {
        (run.len() >= KEY_LIKE_HEX_RUN && is_hex(run))
            || (run.len() >= KEY_LIKE_MIXED_RUN && is_mixed(run))
    })
}

fn is_hex(run: &str) -> bool {
    run.bytes().all(|b| b.is_ascii_hexdigit())
}

fn is_mixed(run: &str) -> bool {
    run.bytes().any(|b| b.is_ascii_digit()) && run.bytes().any(|b| b.is_ascii_alphabetic())
}

#[cfg(test)]
mod tests {
    use super::{algorithm, key_size};

    #[test]
    fn real_algorithm_names_are_kept() {
        for name in [
            "SHA256withRSA",
            "RSA",
            "TLSv1.2",
            "AES/CBC/PKCS5Padding",
            "TLS_ECDHE_RSA_WITH_AES_256_GCM_SHA384",
            "ECDHE-RSA-AES256-GCM-SHA384",
            "PBKDF2WithHmacSHA256",
            "PBEWithHmacSHA512AndAES_256",
        ] {
            assert_eq!(algorithm(name).as_deref(), Some(name), "{name}");
        }
    }

    #[test]
    fn quotes_around_a_literal_are_removed() {
        assert_eq!(algorithm("\"TLSv1.2\"").as_deref(), Some("TLSv1.2"));
    }

    #[test]
    fn values_that_are_not_names_are_dropped() {
        let long = "A".repeat(65);
        for bad in [
            "",
            "has space",
            "line\nbreak",
            "tab\t",
            long.as_str(),
            "a;b",
            "\"\"",
        ] {
            assert_eq!(algorithm(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn a_value_that_looks_like_key_material_is_dropped() {
        for bad in [
            "00112233445566778899aabbccddeeff",
            "MIIEvQIBADANBgkqhkiG9w0BAQEFAASC",
            "dGhpcyBpcyBhIHNlY3JldCBrZXkxMjM0NTY",
        ] {
            assert_eq!(algorithm(bad), None, "{bad}");
        }
    }

    #[test]
    fn key_sizes_are_read_from_integer_literals() {
        assert_eq!(key_size("2048"), Some(2048));
        assert_eq!(key_size("2048L"), Some(2048));
        assert_eq!(key_size("1_024"), Some(1024));
        assert_eq!(key_size("0x800"), Some(2048));
        assert_eq!(key_size(" 4096 "), Some(4096));
        assert_eq!(key_size("65536"), Some(65_536));
    }

    #[test]
    fn key_sizes_outside_the_range_or_not_numbers_are_dropped() {
        for bad in [
            "0",
            "70000",
            "-1",
            "",
            "12a",
            "0x",
            "1.5",
            "1e3",
            "2E3",
            "99999999999999999999",
        ] {
            assert_eq!(key_size(bad), None, "{bad:?}");
        }
    }
}
