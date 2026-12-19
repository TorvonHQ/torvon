//! `pqc` and `family` in the CBOM.
#![allow(clippy::expect_used, clippy::unwrap_used)] // tests fail loudly

use crate::samples;

use samples::{fixed_stamp, sample_content};
use serde_json::Value;
use torvon_cbom::{from_cbom_json, to_cbom_json, CbomContent, Family, Pqc};

fn document(content: &CbomContent) -> Value {
    let text = to_cbom_json(content, &fixed_stamp()).unwrap();
    serde_json::from_str(&text).unwrap()
}

fn component<'a>(document: &'a Value, name: &str, kind: &str) -> &'a Value {
    document["components"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["name"] == name && c["cryptoProperties"]["assetType"] == kind)
        .unwrap()
}

fn values(component: &Value, suffix: &str) -> Vec<String> {
    component["properties"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|p| p["name"].as_str().unwrap().ends_with(suffix))
        .map(|p| p["value"].as_str().unwrap().to_string())
        .collect()
}

fn marked(pqc: Pqc, family: Option<Family>) -> CbomContent {
    let mut content = sample_content();
    for finding in &mut content.findings {
        finding.pqc = pqc;
        finding.family = family;
    }
    content
}

#[test]
fn a_vulnerable_finding_writes_both_properties_and_level_zero_on_algorithms_only() {
    let document = document(&marked(Pqc::Vulnerable, Some(Family::Rsa)));
    let algorithm = component(&document, "RSA", "algorithm");
    assert!(values(algorithm, ":pqc").iter().all(|v| v == "vulnerable"));
    assert!(values(algorithm, ":family").iter().all(|v| v == "rsa"));
    assert!(!values(algorithm, ":pqc").is_empty());
    assert_eq!(
        algorithm["cryptoProperties"]["algorithmProperties"]["nistQuantumSecurityLevel"],
        0
    );
    let key = component(&document, "RSA", "related-crypto-material");
    assert!(key["cryptoProperties"]["algorithmProperties"].is_null());
}

#[test]
fn other_values_write_no_family_and_no_level() {
    for pqc in [Pqc::NotFlagged, Pqc::PostQuantum, Pqc::Hybrid] {
        let document = document(&marked(pqc, None));
        let algorithm = component(&document, "RSA", "algorithm");
        assert!(values(algorithm, ":pqc").iter().all(|v| v == pqc.as_str()));
        assert!(values(algorithm, ":family").is_empty());
        assert!(
            algorithm["cryptoProperties"]["algorithmProperties"]["nistQuantumSecurityLevel"]
                .is_null()
        );
    }
}

#[test]
fn both_values_are_read_back() {
    let content = marked(Pqc::Vulnerable, Some(Family::EllipticCurve));
    let text = to_cbom_json(&content, &fixed_stamp()).unwrap();
    let read = from_cbom_json(&text).unwrap();
    assert!(read
        .findings
        .iter()
        .all(|f| f.pqc == Pqc::Vulnerable && f.family == Some(Family::EllipticCurve)));
}

#[test]
fn an_absent_property_reads_as_not_flagged_with_no_family() {
    let mut document = document(&marked(Pqc::Vulnerable, Some(Family::Dsa)));
    for component in document["components"].as_array_mut().unwrap() {
        component["properties"].as_array_mut().unwrap().retain(|p| {
            let name = p["name"].as_str().unwrap();
            !name.ends_with(":pqc") && !name.ends_with(":family")
        });
    }
    let read = from_cbom_json(&document.to_string()).unwrap();
    assert!(read
        .findings
        .iter()
        .all(|f| f.pqc == Pqc::NotFlagged && f.family.is_none()));
}

#[test]
fn texts_are_the_documented_ones() {
    let pqc: Vec<_> = Pqc::ALL.iter().map(|v| v.as_str()).collect();
    assert_eq!(pqc, ["vulnerable", "post-quantum", "hybrid", "not-flagged"]);
    let families: Vec<_> = Family::ALL.iter().map(|v| v.as_str()).collect();
    assert_eq!(
        families,
        [
            "rsa",
            "elliptic-curve",
            "diffie-hellman",
            "dsa",
            "elgamal",
            "unknown"
        ]
    );
}
