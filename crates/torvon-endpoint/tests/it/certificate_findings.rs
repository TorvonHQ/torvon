//! The certificate findings, driven by `corpus/endpoint/certificate/`.
#![allow(clippy::expect_used, clippy::panic)] // integration tests fail loudly when setup fails

use crate::scripted;

use std::path::Path;

use scripted::{fixture, scan, Scripted};
use torvon_endpoint::{
    builtin_taxonomy, certificate_class, certificate_findings, parse_target, CertificateInfo,
    ChainPath, ChainStep, ChainValidation, P256Ca, P256Evidence, P256Result, ProbeResult,
    PublicTrust, TargetOrigin, TrustSource, ValidationFailure,
};

#[derive(serde::Deserialize)]
struct Case {
    chain: Vec<String>,
    #[serde(default)]
    expect_class: Option<String>,
    absent_classes: Vec<String>,
    #[serde(default)]
    public_trust: Option<String>,
    #[serde(default)]
    p256_ca: Option<String>,
    #[serde(default)]
    p256_evidence: Option<String>,
    #[serde(default)]
    validation: Option<String>,
    #[serde(default)]
    not_after: Option<String>,
    /// RSA key sizes by position; `0` for a size that was not read.
    #[serde(default)]
    key_bits: Vec<u32>,
    #[serde(default)]
    signatures: Vec<String>,
    /// The positions whose certificate is its own issuer.
    #[serde(default)]
    self_issued: Vec<usize>,
    /// `""` when no server name was sent.
    #[serde(default)]
    server_name: Option<String>,
    #[serde(default)]
    trust_source: Option<String>,
    /// Every rule id of the certificates, in order.
    #[serde(default)]
    expect_findings: Option<Vec<String>>,
}

/// Puts the facts a case states on a measured result. A word it does not know fails the test.
fn state(result: &mut ProbeResult, case: &Case) {
    result.public_trust = match case.public_trust.as_deref() {
        Some("indicated") => PublicTrust::Indicated,
        Some("not-indicated") | None => PublicTrust::NotIndicated,
        Some(other) => panic!("public trust {other}"),
    };
    let found = match case.p256_ca.as_deref() {
        Some("issuer") => P256Result::Issuer,
        Some("upper-ca") => P256Result::UpperCa,
        Some("not-found") => P256Result::NotFound,
        Some("not-measured") | None => P256Result::NotMeasured,
        Some(other) => panic!("p256 result {other}"),
    };
    let evidence = case.p256_evidence.as_deref().map(|word| match word {
        "certificate" => P256Evidence::Certificate,
        "signature-algorithm" => P256Evidence::SignatureAlgorithm,
        other => panic!("evidence {other}"),
    });
    result.p256_ca = P256Ca {
        result: found,
        evidence,
    };
    result.validation = match case.validation.as_deref() {
        Some("expired") => ChainValidation::Invalid(ValidationFailure::Expired),
        Some("untrusted-issuer") => ChainValidation::Invalid(ValidationFailure::UntrustedIssuer),
        Some("name-mismatch") => ChainValidation::Invalid(ValidationFailure::NameMismatch),
        Some("bad-signature") => ChainValidation::Invalid(ValidationFailure::BadSignature),
        Some("not-verifiable") => ChainValidation::NotVerifiable("unsupported"),
        Some("valid") | None => ChainValidation::Valid,
        Some(other) => panic!("validation {other}"),
    };
    if let (Some(until), Some(leaf)) = (&case.not_after, result.chain.first_mut()) {
        leaf.not_after.clone_from(until);
    }
    state_chain(result, case);
}

/// The sizes, signatures and path of the certificates, and how the target was reached.
fn state_chain(result: &mut ProbeResult, case: &Case) {
    for (certificate, bits) in result.chain.iter_mut().zip(&case.key_bits) {
        certificate.key_bits = (*bits > 0).then_some(*bits);
    }
    for (certificate, signature) in result.chain.iter_mut().zip(&case.signatures) {
        certificate.signature_algorithm.clone_from(signature);
    }
    let steps = (0..result.chain.len()).map(|position| ChainStep {
        position,
        signs_leaf: position == 1,
        self_issued: case.self_issued.contains(&position),
        signer_sent: position + 1 < result.chain.len(),
    });
    result.chain_path = ChainPath {
        steps: steps.collect(),
    };
    if case.server_name.as_deref() == Some("") {
        let by_address = parse_target("192.0.2.1", TargetOrigin::Argument(0));
        result.target = by_address.expect("a target");
    }
    result.trust_source = match case.trust_source.as_deref() {
        Some("file") => TrustSource::File,
        Some("system") | None => TrustSource::System,
        Some(other) => panic!("trust source {other}"),
    };
}

fn certificate(position: usize, key: &str) -> CertificateInfo {
    CertificateInfo {
        position,
        subject: "CN=leaf.example".to_string(),
        issuer_name: "CN".to_string(),
        issuer: "CN=issuer.example".to_string(),
        key_algorithm: key.to_string(),
        key_bits: None,
        curve: None,
        dns_names: Vec::new(),
        signature_algorithm: key.to_string(),
        not_before: "2026-01-02T00:00:00Z".to_string(),
        not_after: "2027-03-04T00:00:00Z".to_string(),
        sha256: "00".repeat(32),
    }
}

#[test]
fn every_case_gives_the_findings_it_expects() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../corpus/endpoint/certificate");
    let taxonomy = builtin_taxonomy().expect("taxonomy");
    let mut seen = 0;
    for entry in std::fs::read_dir(folder).expect("fixtures") {
        let path = entry.expect("entry").path();
        let text = std::fs::read_to_string(&path).expect("fixture");
        let case: Case = toml::from_str(&text).expect("a certificate case");
        let mut result = scan(&Scripted::new(fixture("hybrid")));
        result.chain = case
            .chain
            .iter()
            .enumerate()
            .map(|(position, key)| certificate(position, key))
            .collect();
        state(&mut result, &case);
        if let Some(expected) = &case.expect_findings {
            let ids: Vec<&str> = certificate_findings(&result, &taxonomy)
                .iter()
                .map(|finding| finding.class.id.as_str())
                .collect();
            assert_eq!(&ids, expected, "{}", path.display());
            let claimed = ids
                .iter()
                .any(|id| case.absent_classes.iter().any(|a| a == id));
            assert!(!claimed, "{}", path.display());
        }
        let found = certificate_class(&result, &taxonomy).map(|class| class.id.clone());
        assert_eq!(found, case.expect_class, "{}", path.display());
        let claimed = found.is_some_and(|id| case.absent_classes.contains(&id));
        assert!(!claimed, "{}", path.display());
        seen += 1;
    }
    assert!(seen >= 15);
}
