//! The mode a cipher name states. Only the name is read: the default of a provider is never
//! assumed.

use torvon_cbom::{Mode, Primitive};

/// The mode of `name`, for a block cipher or an authenticated cipher.
#[must_use]
pub fn mode_of(name: &str, primitive: Primitive) -> Option<Mode> {
    if !matches!(primitive, Primitive::BlockCipher | Primitive::Ae) {
        return None;
    }
    let lower = name.to_ascii_lowercase();
    match lower.as_str() {
        "aesgcm" => return Some(Mode::Gcm),
        "aesccm" => return Some(Mode::Ccm),
        _ => {}
    }
    let tokens: Vec<&str> = lower.split(['/', '-', '_']).collect();
    // GCM-SIV is not GCM, and CBC with ciphertext stealing is not plain CBC.
    if tokens.contains(&"siv") || tokens.contains(&"cts") {
        return Some(Mode::Other);
    }
    tokens.into_iter().find_map(mode_of_token)
}

fn mode_of_token(token: &str) -> Option<Mode> {
    // CFB and OFB state their segment size after the name: `CFB8`.
    match token.trim_end_matches(|c: char| c.is_ascii_digit()) {
        "cfb" => Some(Mode::Cfb),
        "ofb" => Some(Mode::Ofb),
        _ => match token {
            "cbc" => Some(Mode::Cbc),
            "ecb" => Some(Mode::Ecb),
            "ccm" => Some(Mode::Ccm),
            "gcm" => Some(Mode::Gcm),
            "ctr" => Some(Mode::Ctr),
            "xts" | "ocb" | "eax" | "pcbc" | "cts" | "kw" | "kwp" => Some(Mode::Other),
            _ => None,
        },
    }
}
