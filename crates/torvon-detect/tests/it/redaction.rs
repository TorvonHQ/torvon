//! No key or certificate byte reaches any output.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use crate::support;

use support::{scan, stamp, tree};
use torvon_cbom::{to_cbom_json, AssetKind};

/// The marker lines written in `corpus/trees/secrets`, as stand-ins for key material.
const MARKERS: [&str; 3] = [
    "SECRETMARKERINCOMMENT7c41d9e2a0b8",
    "SECRETMARKERINSTRING5b83f6d1c2e4",
    "SECRETMARKERCERTIFICATE1a2b3c4d5e6f",
];

/// True when any 16-byte slice of `marker` appears in `haystack`.
fn leaks(haystack: &str, marker: &str) -> bool {
    marker
        .as_bytes()
        .windows(16)
        .any(|slice| haystack.as_bytes().windows(16).any(|part| part == slice))
}

#[test]
fn the_secrets_are_found_and_none_of_their_bytes_is_in_the_cbom() {
    let outcome = scan(&tree("secrets"));
    let count = |kind| {
        outcome
            .content
            .assets
            .iter()
            .filter(|asset| asset.kind == kind)
            .count()
    };
    assert!(
        count(AssetKind::Key) >= 1,
        "the private key rule finds a header"
    );
    assert!(
        count(AssetKind::Certificate) >= 1,
        "the certificate rule finds a header"
    );
    let text = to_cbom_json(&outcome.content, &stamp()).expect("serialize");
    for marker in MARKERS {
        assert!(!leaks(&text, marker), "the CBOM leaks {marker}");
    }
}

#[test]
fn the_summary_and_the_incomplete_list_hold_no_source_text() {
    let outcome = scan(&tree("secrets"));
    let shown = format!("{:?}", outcome.summary);
    for marker in MARKERS {
        assert!(!leaks(&shown, marker), "the summary leaks {marker}");
    }
}

#[test]
fn a_finding_of_a_secret_rule_names_the_kind_of_object_and_the_line_only() {
    let outcome = scan(&tree("secrets"));
    for finding in &outcome.content.findings {
        let asset = &outcome.content.assets[finding.asset];
        let expected = match asset.kind {
            AssetKind::Key => "private-key",
            AssetKind::Certificate => "certificate",
            _ => "",
        };
        assert_eq!(asset.algorithm, expected);
        assert_eq!(asset.key_size, None);
        assert!(finding.place.line().is_some());
    }
}
