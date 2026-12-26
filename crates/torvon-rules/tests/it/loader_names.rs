//! The list of equivalent algorithm names.

use torvon_rules::{builtin_rules, load_names, Language, ProblemKind, RuleSet, MAX_FILE_BYTES};

#[test]
fn the_built_in_names_resolve_in_any_letter_case() {
    let set = builtin_rules().expect("the catalogue loads");
    let cases = [
        ("md5", "MD5"),
        ("MD5Cng", "MD5"),
        ("sha1", "SHA-1"),
        ("SHA-1", "SHA-1"),
        ("SHA1Managed", "SHA-1"),
        ("SHA224", "SHA-224"),
        ("sha256", "SHA-256"),
        ("SHA384CryptoServiceProvider", "SHA-384"),
        ("SHA512Cng", "SHA-512"),
        ("sha512-224", "SHA-512/224"),
        ("SHA512/256", "SHA-512/256"),
        ("SHA3_256", "SHA3-256"),
        ("rsa", "RSA"),
        ("RSAOpenSsl", "RSA"),
        ("dsa", "DSA"),
        ("ec", "EC"),
        ("ECDsaCng", "ECDSA"),
        ("ECDiffieHellman", "ECDH"),
        ("dh", "DH"),
        ("DiffieHellman", "DH"),
        ("arcfour", "RC4"),
        ("DESede", "3DES"),
        ("des3", "3DES"),
        ("AesManaged", "AES"),
        ("AesGcm", "AES-GCM"),
        ("AesCcm", "AES-CCM"),
        ("ChaCha20Poly1305", "ChaCha20-Poly1305"),
        ("SHA1WithRSA", "SHA1withRSA"),
        ("RSA-SHA1", "SHA1withRSA"),
        ("sha1WithRSAEncryption", "SHA1withRSA"),
        ("ecdsa-with-SHA256", "SHA256withECDSA"),
    ];
    for (written, canonical) in cases {
        let found = set.names().canonical(written, Language::Js);
        assert_eq!(found, Some(canonical), "{written}");
    }
}

#[test]
fn a_name_that_is_not_listed_and_a_name_of_another_language_stay() {
    let set = builtin_rules().expect("the catalogue loads");
    assert_eq!(set.names().canonical("SHA", Language::Java), Some("SHA-1"));
    assert_eq!(set.names().canonical("SHA", Language::Csharp), None);
    assert_eq!(
        set.names().canonical("AES/GCM/NoPadding", Language::Java),
        None
    );
    assert_eq!(set.names().canonical("aes-256-gcm", Language::Js), None);
}

fn refused(text: &str) -> ProblemKind {
    load_names(text.as_bytes()).expect_err("refused")[0].kind
}

#[test]
fn a_written_name_with_two_canonical_names_is_refused() {
    let two = |second: &str| {
        format!(
            "schema = 1\n[[name]]\ncanonical = \"A\"\nwritten = [\"x\"]\n[[name]]\ncanonical = \"B\"\nwritten = [\"X\"]\n{second}"
        )
    };
    assert_eq!(refused(&two("")), ProblemKind::Inconsistent);
    assert_eq!(
        refused(&two("language = \"java\"\n")),
        ProblemKind::Inconsistent
    );
}

#[test]
fn unknown_keys_and_oversized_files_are_refused() {
    let unknown = "schema = 1\n[[name]]\ncanonical = \"A\"\nwritten = []\nother = 1\n";
    assert_eq!(refused(unknown), ProblemKind::UnknownField);
    assert_eq!(refused("schema = 2\n"), ProblemKind::UnknownSchema);
    assert_eq!(
        refused(&" ".repeat(MAX_FILE_BYTES + 1)),
        ProblemKind::OverLimit
    );
}
