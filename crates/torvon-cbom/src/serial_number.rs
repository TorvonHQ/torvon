//! CBOM serial numbers: derived from the content when reproducible, random otherwise.

use sha2::{Digest, Sha256};
use uuid::Builder;

/// Bytes of a UUID.
const UUID_BYTES: usize = 16;

/// `urn:uuid:` serial derived from `canonical` text. The same text gives the same serial.
pub fn derived(canonical: &str) -> String {
    let digest = Sha256::digest(canonical.as_bytes());
    let mut bytes = [0_u8; UUID_BYTES];
    bytes.copy_from_slice(&digest[..UUID_BYTES]);
    urn(Builder::from_custom_bytes(bytes))
}

/// `urn:uuid:` serial made from fresh random bytes (version 4).
pub fn random(entropy: [u8; UUID_BYTES]) -> String {
    urn(Builder::from_random_bytes(entropy))
}

fn urn(builder: Builder) -> String {
    format!("urn:uuid:{}", builder.into_uuid().hyphenated())
}

#[cfg(test)]
mod tests {
    use super::{derived, random};

    fn is_serial(text: &str) -> bool {
        let Some(rest) = text.strip_prefix("urn:uuid:") else {
            return false;
        };
        rest.len() == 36
            && rest
                .chars()
                .all(|c| c == '-' || c.is_ascii_digit() || ('a'..='f').contains(&c))
    }

    #[test]
    fn the_same_text_gives_the_same_serial() {
        assert_eq!(derived("x"), derived("x"));
        assert_ne!(derived("x"), derived("y"));
        assert!(is_serial(&derived("x")));
    }

    #[test]
    fn a_random_serial_is_well_formed_and_follows_the_entropy() {
        assert!(is_serial(&random([7; 16])));
        assert_ne!(random([7; 16]), random([8; 16]));
    }
}
