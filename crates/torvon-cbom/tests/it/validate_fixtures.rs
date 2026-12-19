//! Verdicts for the fixtures in `fixtures/cbom/`, plus the leak and size guards.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use std::path::PathBuf;
use std::time::{Duration, Instant};
use torvon_cbom::{validate_cbom, InputProblem, Verdict};

const FAKE_SECRET: &str = "FAKE-SECRET-DO-NOT-USE";

fn fixture(name: &str) -> Vec<u8> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/cbom")
        .join(name);
    std::fs::read(&path).expect("fixture exists")
}

fn pointers(verdict: &Verdict) -> Vec<String> {
    match verdict {
        Verdict::Invalid { violations, .. } => {
            violations.iter().map(|v| v.pointer.clone()).collect()
        }
        _ => Vec::new(),
    }
}

fn rendered(verdict: &Verdict) -> String {
    format!("{verdict:?}")
}

#[test]
fn a_conforming_document_is_valid() {
    assert_eq!(validate_cbom(&fixture("valid.json")), Verdict::Valid);
}

#[test]
fn a_leading_byte_order_mark_is_accepted() {
    assert_eq!(validate_cbom(&fixture("bom.utf8bom.json")), Verdict::Valid);
}

#[test]
fn a_schema_violation_is_located() {
    let verdict = validate_cbom(&fixture("bad-schema.json"));
    assert_eq!(pointers(&verdict), vec!["/version".to_string()]);
}

#[test]
fn another_spec_version_is_rejected_and_named() {
    let verdict = validate_cbom(&fixture("spec-1-5.json"));
    assert!(pointers(&verdict).contains(&"/specVersion".to_string()));
    assert!(rendered(&verdict).contains("1.5"));
}

#[test]
fn text_that_is_not_json_reports_a_position() {
    let verdict = validate_cbom(&fixture("not-json.txt"));
    assert!(matches!(
        verdict,
        Verdict::Unreadable(InputProblem::NotJson { line, .. }) if line >= 1
    ));
}

#[test]
fn bytes_that_are_not_utf8_are_reported() {
    let verdict = validate_cbom(&[0xff, 0xfe, 0x00, 0x7b]);
    assert_eq!(verdict, Verdict::Unreadable(InputProblem::NotUtf8));
}

#[test]
fn an_empty_file_is_not_json() {
    assert!(matches!(
        validate_cbom(&fixture("empty.json")),
        Verdict::Unreadable(InputProblem::NotJson { .. })
    ));
}

#[test]
fn a_root_array_violates_the_schema_at_the_root() {
    let verdict = validate_cbom(&fixture("root-array.json"));
    assert!(pointers(&verdict).contains(&String::new()));
}

#[test]
fn deep_nesting_fails_safely() {
    assert!(matches!(
        validate_cbom(&fixture("deep.json")),
        Verdict::Unreadable(InputProblem::NotJson { .. })
    ));
}

#[test]
fn incomplete_torvon_properties_are_located_on_the_component() {
    let verdict = validate_cbom(&fixture("torvon-incomplete.json"));
    assert!(pointers(&verdict).contains(&"/components/0/properties".to_string()));
}

#[test]
fn no_message_repeats_a_value_from_the_document() {
    let verdict = validate_cbom(&fixture("secret-in-field.json"));
    assert!(matches!(verdict, Verdict::Invalid { .. }));
    assert!(!rendered(&verdict).contains(FAKE_SECRET));
}

#[test]
fn a_one_megabyte_document_validates_quickly() {
    let components = (0..10_000)
        .map(|i| {
            format!(
                r#"{{"type":"cryptographic-asset","name":"RSA-2048-{i:05}","cryptoProperties":{{"assetType":"algorithm"}}}}"#
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    let document = format!(
        r#"{{"bomFormat":"CycloneDX","specVersion":"1.6","version":1,"components":[{components}]}}"#
    );
    assert!(document.len() >= 1_000_000);
    let started = Instant::now();
    let verdict = validate_cbom(document.as_bytes());
    assert_eq!(verdict, Verdict::Valid);
    assert!(started.elapsed() < Duration::from_secs(5));
}
