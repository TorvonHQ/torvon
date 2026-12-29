//! The P-256 result over the CA keys of a chain (FR-004, FR-005).
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use crate::der;

use der::Ca;
use rcgen::{
    PKCS_ECDSA_P256_SHA256 as P256, PKCS_ECDSA_P384_SHA384 as P384, PKCS_RSA_SHA256 as RSA,
};
use torvon_endpoint::{
    certificate_info, chain_path, p256_ca, CertificateBytes, CertificateInfo, P256Ca, P256Evidence,
    PublicTrust,
};

const PUBLIC: PublicTrust = PublicTrust::Indicated;

/// The result for `chain`, after `change` edits what was read from it.
fn found_after(
    chain: &[&[u8]],
    trust: PublicTrust,
    change: impl Fn(&mut Vec<CertificateInfo>),
) -> (&'static str, Option<&'static str>) {
    let sent: Vec<CertificateBytes> = chain
        .iter()
        .map(|der| CertificateBytes::new(der.to_vec()))
        .collect();
    let mut read: Vec<CertificateInfo> = chain
        .iter()
        .enumerate()
        .map(|(position, der)| certificate_info(position, der))
        .collect();
    change(&mut read);
    let P256Ca { result, evidence } = p256_ca(&chain_path(&sent), &read, trust);
    (result.as_str(), evidence.map(P256Evidence::as_str))
}

fn found(chain: &[&[u8]], trust: PublicTrust) -> (&'static str, Option<&'static str>) {
    found_after(chain, trust, |_| {})
}

const SEEN: Option<&str> = Some("certificate");
const SIGNED: Option<&str> = Some("signature-algorithm");

#[test]
fn a_sent_ca_key_decides_whatever_the_policy() {
    for trust in [PUBLIC, PublicTrust::NotIndicated] {
        let ca = Ca::root("CA", &P256);
        assert_eq!(found(&[&ca.leaf(&[]), &ca.der], trust), ("issuer", SEEN));
        for other in [&P384, &RSA] {
            let ca = Ca::root("CA", other);
            assert_eq!(found(&[&ca.leaf(&[]), &ca.der], trust), ("not-found", None));
        }
    }
}

#[test]
fn a_sent_curve_that_is_not_named_is_not_measured() {
    let ca = Ca::root("CA", &P384);
    let spelled = der::explicit_curve("CA");
    let leaf = ca.leaf_without_key_identifier();
    assert_eq!(found(&[&leaf, &spelled], PUBLIC), ("not-measured", None));
}

#[test]
fn a_signer_that_was_not_sent_is_read_from_the_signature() {
    let p256 = Ca::root("CA", &P256).leaf(&[]);
    assert_eq!(found(&[&p256], PUBLIC), ("issuer", SIGNED));
    let p384 = Ca::root("CA", &P384).leaf(&[]);
    assert_eq!(found(&[&p384], PUBLIC), ("not-found", None));
    let sha512 = |read: &mut Vec<CertificateInfo>| {
        read[0].signature_algorithm = "ecdsa-with-sha512".to_string();
    };
    assert_eq!(found_after(&[&p384], PUBLIC, sha512), ("not-found", None));
    let rsa = Ca::root("CA", &RSA).leaf(&[]);
    for trust in [PUBLIC, PublicTrust::NotIndicated] {
        assert_eq!(found(&[&rsa], trust), ("not-found", None));
    }
}

#[test]
fn an_ecdsa_signature_says_nothing_without_public_trust() {
    for algorithm in [&P256, &P384] {
        let leaf = Ca::root("CA", algorithm).leaf(&[]);
        let found = found(&[&leaf], PublicTrust::NotIndicated);
        assert_eq!(found, ("not-measured", None));
    }
    let odd = |read: &mut Vec<CertificateInfo>| {
        read[0].signature_algorithm = "unknown:1.2.3".to_string();
    };
    let leaf = Ca::root("CA", &P384).leaf(&[]);
    assert_eq!(found_after(&[&leaf], PUBLIC, odd), ("not-measured", None));
}

#[test]
fn a_p256_key_above_the_issuer_is_upper_ca() {
    let root = Ca::root("Root", &P256);
    let ca = root.intermediate("Issuing CA", &P384);
    let leaf = ca.leaf(&[]);
    assert_eq!(found(&[&leaf, &ca.der], PUBLIC), ("upper-ca", SIGNED));
    assert_eq!(
        found(&[&leaf, &ca.der, &root.der], PUBLIC),
        ("upper-ca", SEEN)
    );
}

#[test]
fn the_issuer_comes_before_an_upper_ca() {
    let root = Ca::root("Root", &P256);
    let ca = root.intermediate("Issuing CA", &P256);
    let chain = [&ca.leaf(&[])[..], &ca.der, &root.der];
    assert_eq!(found(&chain, PUBLIC), ("issuer", SEEN));
}

#[test]
fn a_certificate_comes_before_a_signature_as_evidence() {
    // Two certificates of one CA key: one signed by a P-256 CA that was not sent.
    let other = Ca::root("Other Root", &P256);
    let root = Ca::root("Root", &P256);
    let ca = root.intermediate("Issuing CA", &P384);
    let crossed = other.cross_sign(&ca);
    let chain = [&ca.leaf(&[])[..], &ca.der, &crossed, &root.der];
    assert_eq!(found(&chain, PUBLIC), ("upper-ca", SEEN));
}

#[test]
fn the_sent_key_decides_over_the_signature() {
    let ca = Ca::root("CA", &P384);
    let sha256 = |read: &mut Vec<CertificateInfo>| {
        read[0].signature_algorithm = "ecdsa-with-sha256".to_string();
    };
    let chain = [&ca.leaf(&[])[..], &ca.der];
    assert_eq!(found_after(&chain, PUBLIC, sha256), ("not-found", None));
}

#[test]
fn a_self_signed_leaf_has_no_ca_and_an_unreadable_one_is_not_measured() {
    let own = der::self_signed_leaf(&["2.23.140.1.2.1"]);
    assert_eq!(found(&[&own], PUBLIC), ("not-found", None));
    assert_eq!(found(&[b"junk"], PUBLIC), ("not-measured", None));
    assert_eq!(found(&[], PUBLIC), ("not-measured", None));
}

#[test]
fn the_key_of_the_leaf_is_never_a_ca_key() {
    let ca = Ca::root("CA", &P384);
    let chain = [&ca.p256_leaf()[..], &ca.der];
    assert_eq!(found(&chain, PUBLIC), ("not-found", None));
}
