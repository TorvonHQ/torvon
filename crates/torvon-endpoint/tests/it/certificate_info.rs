//! The metadata read from a certificate (FR-011, FR-014).

use crate::der;

use der::{named, rsa_of, signed, with_oid};
use torvon_endpoint::certificate_info;

#[test]
fn keys_are_named_with_their_size_or_curve() {
    for (algorithm, key, bits, curve) in [
        (&rcgen::PKCS_RSA_SHA256, "rsa", Some(2048), None),
        (&rcgen::PKCS_ECDSA_P256_SHA256, "ecdsa", None, Some("P-256")),
        (&rcgen::PKCS_ECDSA_P384_SHA384, "ecdsa", None, Some("P-384")),
        (&rcgen::PKCS_ED25519, "ed25519", None, None),
    ] {
        let info = certificate_info(0, &signed(algorithm));
        assert_eq!(info.key_algorithm, key);
        assert_eq!(info.key_bits, bits, "{key}");
        assert_eq!(info.curve.as_deref(), curve, "{key}");
    }
}

#[test]
fn post_quantum_and_unknown_algorithms_are_named_by_identifier() {
    for (oid, name) in [
        ("2.16.840.1.101.3.4.3.17", "ml-dsa-44"),
        ("2.16.840.1.101.3.4.3.18", "ml-dsa-65"),
        ("2.16.840.1.101.3.4.3.19", "ml-dsa-87"),
        ("2.16.840.1.101.3.4.3.20", "slh-dsa-sha2-128s"),
        ("2.16.840.1.101.3.4.3.31", "slh-dsa-shake-256f"),
        ("1.3.6.1.4.1.99999.7", "unknown:1.3.6.1.4.1.99999.7"),
    ] {
        let info = certificate_info(1, &with_oid(oid));
        assert_eq!(info.key_algorithm, name);
        assert_eq!(info.signature_algorithm, name);
    }
}

#[test]
fn names_dates_and_fingerprint_are_reported() {
    let der = named(&rcgen::PKCS_ECDSA_P256_SHA256, "bad\u{1b}name");
    let info = certificate_info(0, &der);
    assert_eq!(info.subject, "CN=bad?name");
    assert_eq!(info.issuer, "CN=bad?name");
    assert_eq!(info.signature_algorithm, "ecdsa-with-sha256");
    assert_eq!(info.not_before, "2026-01-02T00:00:00Z");
    assert_eq!(info.not_after, "2027-03-04T00:00:00Z");
    assert_eq!(info.sha256.len(), 64);
    assert!(info.sha256.bytes().all(|b| b.is_ascii_hexdigit()));
}

#[test]
fn bytes_that_are_not_a_certificate_are_still_listed() {
    let info = certificate_info(2, b"not a certificate");
    assert_eq!(info.position, 2);
    assert_eq!(info.key_algorithm, "unreadable");
    assert_eq!(info.sha256.len(), 64);
}

#[test]
fn the_issuer_name_is_the_organization_and_common_name() {
    let key = rcgen::KeyPair::generate().expect("a key");
    let mut params = rcgen::CertificateParams::new(Vec::<String>::new()).expect("params");
    let mut name = rcgen::DistinguishedName::new();
    name.push(rcgen::DnType::OrganizationName, "Example Trust, Inc.");
    name.push(rcgen::DnType::CommonName, "Example\u{1b}CA");
    params.distinguished_name = name;
    let certificate = params.self_signed(&key).expect("signed");
    let info = certificate_info(0, certificate.der());
    assert_eq!(info.issuer_name, "Example Trust, Inc. Example?CA");

    let der = named(&rcgen::PKCS_ECDSA_P256_SHA256, "only.example");
    assert_eq!(certificate_info(0, &der).issuer_name, "only.example");
    assert_eq!(certificate_info(0, b"junk").issuer_name, "unreadable");
}

#[test]
fn an_rsa_size_that_cannot_be_read_is_no_size() {
    let info = certificate_info(0, &rsa_of(0, "1.2.840.113549.1.1.11"));
    assert_eq!(info.key_algorithm, "rsa");
    assert_eq!(info.key_bits, None);
}

#[test]
fn a_small_rsa_key_and_weak_signature_hashes_are_read() {
    for (oid, name) in [
        ("1.2.840.113549.1.1.4", "rsa-pkcs1-md5"),
        ("1.2.840.113549.1.1.5", "rsa-pkcs1-sha1"),
    ] {
        let info = certificate_info(0, &rsa_of(128, oid));
        assert_eq!(info.key_algorithm, "rsa");
        assert_eq!(info.key_bits, Some(1024));
        assert_eq!(info.signature_algorithm, name);
    }
}
