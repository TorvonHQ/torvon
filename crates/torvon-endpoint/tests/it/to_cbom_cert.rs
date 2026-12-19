//! The certificate components of the CBOM (FR-018).
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use crate::der;
use crate::scripted;

use scripted::{fixture, scan, Scripted};
use serde_json::Value;
use torvon_cbom::{from_cbom_json, to_cbom_json, validate_cbom, BuildStamp, Verdict};
use torvon_endpoint::{
    builtin_groups, builtin_taxonomy, certificate_info, to_cbom, ChainValidation, ValidationFailure,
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
