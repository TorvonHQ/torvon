//! The leaf key finding (FR-012), driven by `corpus/endpoint/certificate/`.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use crate::scripted;

use std::path::Path;

use scripted::{fixture, scan, Scripted};
use torvon_endpoint::{builtin_taxonomy, certificate_class, CertificateInfo};

#[derive(serde::Deserialize)]
struct Case {
    chain: Vec<String>,
    #[serde(default)]
    expect_class: Option<String>,
    absent_classes: Vec<String>,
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
fn every_case_gives_the_class_of_its_leaf() {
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
        let found = certificate_class(&result, &taxonomy).map(|class| class.id.clone());
        assert_eq!(found, case.expect_class, "{}", path.display());
        let claimed = found.is_some_and(|id| case.absent_classes.contains(&id));
        assert!(!claimed, "{}", path.display());
        seen += 1;
    }
    assert!(seen >= 5);
}
