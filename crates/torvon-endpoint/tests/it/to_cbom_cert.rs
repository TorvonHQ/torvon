//! The certificate components of the CBOM (FR-018).
#![allow(clippy::expect_used, clippy::panic)] // integration tests fail loudly when setup fails

use crate::der;
use crate::scripted;

use scripted::{fixture, scan, Scripted};
use serde_json::Value;
use torvon_cbom::{from_cbom_json, to_cbom_json, validate_cbom, BuildStamp, Verdict};
use torvon_endpoint::{
    builtin_groups, builtin_taxonomy, certificate_info, to_cbom, ChainPath, ChainStep,
    ChainValidation, P256Ca, P256Evidence, P256Result, ProbeResult, PublicTrust, ValidationFailure,
};

fn property<'a>(component: &'a Value, name: &str) -> Option<&'a str> {
    component["properties"]
        .as_array()?
        .iter()
        .find(|entry| entry["name"] == name)?["value"]
        .as_str()
}

#[test]
fn each_certificate_is_a_component_and_only_the_leaf_has_a_finding() {
    let mut result = scan(&Scripted::new(fixture("hybrid")));
    result.chain = vec![
        certificate_info(0, &der::signed(&rcgen::PKCS_RSA_SHA256)),
        certificate_info(1, &der::signed(&rcgen::PKCS_ECDSA_P256_SHA256)),
    ];
    result.validation = ChainValidation::Invalid(ValidationFailure::UntrustedIssuer);
    let table = builtin_groups().expect("groups");
    let taxonomy = builtin_taxonomy().expect("taxonomy");
    let content = to_cbom(&[result], &table, &taxonomy).expect("content");
    let stamp = BuildStamp::fixed(1, "0.0.0").expect("a stamp");
    let text = to_cbom_json(&content, &stamp).expect("serialize");
    assert_eq!(validate_cbom(text.as_bytes()), Verdict::Valid, "{text}");
    let again = from_cbom_json(&text).expect("read back");
    assert_eq!(to_cbom_json(&again, &stamp).expect("serialize"), text);

    let document: Value = serde_json::from_str(&text).expect("JSON");
    let components = document["components"].as_array().expect("components");
    let by_ref = |reference: &str| {
        components
            .iter()
            .find(|c| c["bom-ref"] == reference)
            .expect("component")
    };
    let leaf = by_ref("endpoint:example.com:443/cert/0");
    for (name, value) in [
        ("torvon:chain-position", "0"),
        ("torvon:validation", "invalid"),
        ("torvon:validation-reason", "untrusted-issuer"),
        ("torvon:key-size", "2048"),
        ("torvon:cert:key-algorithm", "rsa"),
        ("torvon:cert:subject", "CN=leaf.example"),
        ("torvon:cert:not-after", "2027-03-04T00:00:00Z"),
    ] {
        assert_eq!(property(leaf, name), Some(value), "{name}");
    }
    // The index of a finding depends on the order of the whole document.
    assert!(leaf["properties"]
        .to_string()
        .contains("cert-classical-key"));
    assert_eq!(
        leaf["cryptoProperties"]["certificateProperties"]["subjectName"],
        "CN=leaf.example"
    );
    let second = by_ref("endpoint:example.com:443/cert/1");
    assert_eq!(property(second, "torvon:cert:curve"), Some("P-256"));
    assert_eq!(property(second, "torvon:validation"), None);
    assert!(!second["properties"].to_string().contains("torvon:finding"));
}

/// The certificate components of `result`, by position.
fn certificates_of(result: ProbeResult) -> Vec<Value> {
    let table = builtin_groups().expect("groups");
    let taxonomy = builtin_taxonomy().expect("taxonomy");
    let content = to_cbom(&[result], &table, &taxonomy).expect("content");
    let stamp = BuildStamp::fixed(1, "0.0.0").expect("a stamp");
    let text = to_cbom_json(&content, &stamp).expect("serialize");
    assert_eq!(validate_cbom(text.as_bytes()), Verdict::Valid, "{text}");
    let document: Value = serde_json::from_str(&text).expect("JSON");
    let components = document["components"].as_array().expect("components");
    let mut certificates: Vec<Value> = components
        .iter()
        .filter(|c| c["bom-ref"].as_str().is_some_and(|r| r.contains("/cert/")))
        .cloned()
        .collect();
    // The document orders components by name; the tests read them by position.
    certificates.sort_by_key(|c| c["bom-ref"].as_str().map(str::to_string));
    certificates
}

/// The certificate components of a scan whose chain has the given P-256 result.
fn certificates_with(result_of_chain: P256Ca) -> Vec<Value> {
    let mut result = scan(&Scripted::new(fixture("hybrid")));
    result.chain = vec![
        certificate_info(0, &der::signed(&rcgen::PKCS_RSA_SHA256)),
        certificate_info(1, &der::signed(&rcgen::PKCS_ECDSA_P256_SHA256)),
    ];
    result.public_trust = PublicTrust::Indicated;
    result.p256_ca = result_of_chain;
    certificates_of(result)
}

#[test]
fn the_leaf_carries_the_p256_result_and_its_finding() {
    let certificates = certificates_with(P256Ca {
        result: P256Result::Issuer,
        evidence: Some(P256Evidence::SignatureAlgorithm),
    });
    let [leaf, issuer] = certificates.as_slice() else {
        panic!("two certificates");
    };
    assert_eq!(property(leaf, "torvon:public-trust"), Some("indicated"));
    assert_eq!(property(leaf, "torvon:p256-ca"), Some("issuer"));
    let evidence = property(leaf, "torvon:p256-ca-evidence");
    assert_eq!(evidence, Some("signature-algorithm"));
    let properties = leaf["properties"].as_array().expect("properties");
    let has = |ending: &str, value: &str| {
        properties
            .iter()
            .any(|p| p["name"].as_str().is_some_and(|n| n.ends_with(ending)) && p["value"] == value)
    };
    assert!(has(":rule-id", "cert-p256-issuer"));
    assert!(has(":pqc", "vulnerable"));
    assert!(has(":family", "elliptic-curve"));
    let other = issuer["properties"].to_string();
    assert!(!other.contains("torvon:public-trust") && !other.contains("torvon:p256-ca"));
    assert!(!other.contains("torvon:finding"));
}

#[test]
fn a_result_without_a_p256_key_has_no_evidence() {
    let certificates = certificates_with(P256Ca {
        result: P256Result::NotFound,
        evidence: None,
    });
    let leaf = &certificates[0];
    assert_eq!(property(leaf, "torvon:p256-ca"), Some("not-found"));
    assert_eq!(property(leaf, "torvon:p256-ca-evidence"), None);
    assert!(!leaf["properties"].to_string().contains("cert-p256"));
}

/// The rule, `pqc` and family of each finding of the certificate at `position`.
fn findings_at(certificates: &[Value], position: usize) -> Vec<[String; 3]> {
    let properties = certificates[position]["properties"]
        .as_array()
        .expect("properties");
    let read = |name: &str| {
        let found = properties.iter().find(|p| p["name"] == name);
        found.map(|p| p["value"].as_str().unwrap_or_default().to_string())
    };
    (0..8)
        .filter_map(|n| {
            let field = |f: &str| read(&format!("torvon:finding:{n}:{f}"));
            let family = field("family").unwrap_or_default();
            Some([field("rule-id")?, field("pqc")?, family])
        })
        .collect()
}

#[test]
fn weak_and_invalid_findings_are_on_their_components() {
    let mut result = scan(&Scripted::new(fixture("hybrid")));
    let weak = der::rsa_of(128, "1.2.840.113549.1.1.5");
    let strong = der::rsa_of(256, "1.2.840.113549.1.1.11");
    result.chain = vec![certificate_info(0, &strong), certificate_info(1, &weak)];
    let step = |position| ChainStep {
        position,
        signs_leaf: position == 1,
        self_issued: false,
        signer_sent: position == 0,
    };
    result.chain_path = ChainPath {
        steps: vec![step(0), step(1)],
    };
    result.validation = ChainValidation::Invalid(ValidationFailure::Expired);
    let certificates = certificates_of(result);
    let rows = |found: &[[String; 3]]| -> Vec<String> {
        let mut rows: Vec<String> = found
            .iter()
            .map(|f| f.join(" ").trim().to_string())
            .collect();
        rows.sort();
        rows
    };
    assert_eq!(
        rows(&findings_at(&certificates, 1)),
        [
            "cert-weak-key vulnerable rsa",
            "cert-weak-signature vulnerable rsa"
        ]
    );
    assert!(rows(&findings_at(&certificates, 0)).contains(&"cert-expired not-flagged".to_string()));
}
