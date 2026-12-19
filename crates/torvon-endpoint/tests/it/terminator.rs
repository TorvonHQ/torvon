//! Provider recognition (FR-015), driven by `corpus/endpoint/terminator/`.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use crate::der;

use std::collections::BTreeSet;
use std::path::Path;

use torvon_endpoint::{
    builtin_providers, certificate_info, identify_terminator, parse_providers, Terminator,
};

#[derive(serde::Deserialize)]
struct Case {
    issuer: String,
    sans: Vec<String>,
    #[serde(default)]
    headers: std::collections::BTreeMap<String, String>,
    expect: String,
}

fn leaf(case: &Case) -> torvon_endpoint::CertificateInfo {
    let mut info = certificate_info(0, &der::signed(&rcgen::PKCS_ECDSA_P256_SHA256));
    info.issuer.clone_from(&case.issuer);
    info.dns_names.clone_from(&case.sans);
    info
}

fn headers(case: &Case) -> Vec<(String, String)> {
    case.headers.clone().into_iter().collect()
}

#[test]
fn every_case_gives_its_provider_and_every_rule_is_exercised() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../corpus/endpoint/terminator");
    let providers = builtin_providers().expect("providers");
    let mut rules = BTreeSet::new();
    let mut unknown = 0;
    for entry in std::fs::read_dir(folder).expect("fixtures") {
        let path = entry.expect("entry").path();
        let text = std::fs::read_to_string(&path).expect("fixture");
        let case: Case = toml::from_str(&text).expect("a terminator case");
        let found = match identify_terminator(&[leaf(&case)], &headers(&case), &providers) {
            Terminator::Unknown => {
                unknown += 1;
                "unknown".to_string()
            }
            Terminator::Recognized {
                provider, evidence, ..
            } => {
                rules.extend(evidence);
                provider
            }
        };
        assert_eq!(found, case.expect, "{}", path.display());
    }
    assert_eq!(rules.len(), 12, "{rules:?}");
    assert_eq!(unknown, 12, "a near miss for every rule");
}

#[test]
fn the_names_of_a_certificate_are_read_and_no_chain_is_unknown() {
    let info = certificate_info(0, &der::signed(&rcgen::PKCS_ECDSA_P256_SHA256));
    assert_eq!(info.dns_names, ["leaf.example"]);
    let providers = builtin_providers().expect("providers");
    assert_eq!(
        identify_terminator(&[], &[], &providers),
        Terminator::Unknown
    );
}

#[test]
fn a_table_with_nothing_to_match_is_refused() {
    let entry = |value: &str| {
        format!("[[provider]]\nname = \"p\"\nkind = \"cdn\"\nevidence = [{{ id = \"i\", source = \"san\", match = \"suffix\", value = \"{value}\" }}]\n")
    };
    assert!(parse_providers(&entry(".example")).is_ok());
    assert!(parse_providers(&entry("")).is_err());
}
