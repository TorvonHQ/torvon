//! Algorithm and curve names by object identifier, as data.

use crate::sanitise::sanitise;

/// Public key algorithms of the classical families.
const KEYS: [(&str, &str); 5] = [
    ("1.2.840.113549.1.1.1", "rsa"),
    ("1.2.840.113549.1.1.10", "rsa"),
    ("1.2.840.10045.2.1", "ecdsa"),
    ("1.3.101.112", "ed25519"),
    ("1.3.101.113", "ed448"),
];

/// Signature algorithms of the classical families.
const SIGNATURES: [(&str, &str); 12] = [
    ("1.2.840.113549.1.1.4", "rsa-pkcs1-md5"),
    ("1.2.840.113549.1.1.5", "rsa-pkcs1-sha1"),
    ("1.2.840.113549.1.1.10", "rsa-pss"),
    ("1.2.840.113549.1.1.11", "rsa-pkcs1-sha256"),
    ("1.2.840.113549.1.1.12", "rsa-pkcs1-sha384"),
    ("1.2.840.113549.1.1.13", "rsa-pkcs1-sha512"),
    ("1.2.840.10045.4.1", "ecdsa-with-sha1"),
    ("1.2.840.10045.4.3.2", "ecdsa-with-sha256"),
    ("1.2.840.10045.4.3.3", "ecdsa-with-sha384"),
    ("1.2.840.10045.4.3.4", "ecdsa-with-sha512"),
    ("1.3.101.112", "ed25519"),
    ("1.3.101.113", "ed448"),
];

/// Post-quantum signature algorithms: one identifier names the key and the signature.
const POST_QUANTUM: [(&str, &str); 15] = [
    ("2.16.840.1.101.3.4.3.17", "ml-dsa-44"),
    ("2.16.840.1.101.3.4.3.18", "ml-dsa-65"),
    ("2.16.840.1.101.3.4.3.19", "ml-dsa-87"),
    ("2.16.840.1.101.3.4.3.20", "slh-dsa-sha2-128s"),
    ("2.16.840.1.101.3.4.3.21", "slh-dsa-sha2-128f"),
    ("2.16.840.1.101.3.4.3.22", "slh-dsa-sha2-192s"),
    ("2.16.840.1.101.3.4.3.23", "slh-dsa-sha2-192f"),
    ("2.16.840.1.101.3.4.3.24", "slh-dsa-sha2-256s"),
    ("2.16.840.1.101.3.4.3.25", "slh-dsa-sha2-256f"),
    ("2.16.840.1.101.3.4.3.26", "slh-dsa-shake-128s"),
    ("2.16.840.1.101.3.4.3.27", "slh-dsa-shake-128f"),
    ("2.16.840.1.101.3.4.3.28", "slh-dsa-shake-192s"),
    ("2.16.840.1.101.3.4.3.29", "slh-dsa-shake-192f"),
    ("2.16.840.1.101.3.4.3.30", "slh-dsa-shake-256s"),
    ("2.16.840.1.101.3.4.3.31", "slh-dsa-shake-256f"),
];

/// Named elliptic curves.
const CURVES: [(&str, &str); 4] = [
    ("1.2.840.10045.3.1.7", "P-256"),
    ("1.3.132.0.34", "P-384"),
    ("1.3.132.0.35", "P-521"),
    ("1.3.132.0.10", "secp256k1"),
];

fn find(table: &[(&str, &'static str)], oid: &str) -> Option<&'static str> {
    table
        .iter()
        .find(|(id, _)| *id == oid)
        .map(|(_, name)| *name)
}

/// The name, or `unknown:<oid>`: never dropped and never guessed.
fn named(found: Option<&'static str>, oid: &str) -> String {
    found.map_or_else(|| sanitise(&format!("unknown:{oid}")), str::to_string)
}

pub(crate) fn key_algorithm(oid: &str) -> String {
    named(find(&KEYS, oid).or_else(|| find(&POST_QUANTUM, oid)), oid)
}

pub(crate) fn signature_algorithm(oid: &str) -> String {
    named(
        find(&SIGNATURES, oid).or_else(|| find(&POST_QUANTUM, oid)),
        oid,
    )
}

pub(crate) fn curve(oid: &str) -> String {
    named(find(&CURVES, oid), oid)
}
