//! The shape of contract 1: findings without track or status, severity `low`, the finding
//! context, and the document-level coverage.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use crate::samples;

use samples::fixed_stamp;
use serde_json::{json, Value};
use torvon_cbom::{
    from_cbom_json, normalize, to_cbom_json, validate_cbom, AssetKind, CbomContent, Context,
    ContractError, Coverage, CryptoAsset, Finding, IncompleteEntry, IncompleteReason, Location,
    Pqc, Primitive, Severity, Verdict, CONTRACT_VERSION, MAX_INCOMPLETE_ENTRIES,
};

fn protocol_content() -> CbomContent {
    let place = Location::new("src/Client.java", Some(17));
    let asset = CryptoAsset::new(
        AssetKind::Protocol,
        "TLSv1.2",
        Primitive::Unknown,
        None,
        vec![place.clone()],
    )
    .expect("valid asset");
    let finding = Finding {
        name_as_written: None,
        asset: 0,
        rule_id: "hardcoded-protocol-choice-java".to_string(),
        track: None,
        severity: Severity::Low,
        status: None,
        language: "java".to_string(),
        place: place.into(),
        recommendation: String::new(),
        context: Context::Test,
        pqc: Pqc::NotFlagged,
        family: None,
    };
    CbomContent {
        assets: vec![asset],
        findings: vec![finding],
        libraries: Vec::new(),
        coverage: None,
    }
}

fn document(content: &CbomContent) -> Value {
    let text = to_cbom_json(content, &fixed_stamp()).expect("serialize");
    serde_json::from_str(&text).expect("JSON")
}

fn names(document: &Value, pointer: &str) -> Vec<String> {
    document
        .pointer(pointer)
        .and_then(Value::as_array)
        .expect("properties")
        .iter()
        .map(|entry| entry["name"].as_str().expect("name").to_string())
        .collect()
}

#[test]
fn the_contract_is_at_version_one() {
    assert_eq!(CONTRACT_VERSION, 1);
}

#[test]
fn a_finding_without_track_and_status_is_valid_and_omits_both() {
    let content = protocol_content();
    let text = to_cbom_json(&content, &fixed_stamp()).expect("serialize");
    assert_eq!(validate_cbom(text.as_bytes()), Verdict::Valid, "{text}");
    let doc: Value = serde_json::from_str(&text).expect("JSON");
    let props = names(&doc, "/components/0/properties");
    assert!(!props.iter().any(|n| n.ends_with(":track")));
    assert!(!props.iter().any(|n| n.ends_with(":status")));
    assert!(props.contains(&"torvon:finding:0:context".to_string()));
}

#[test]
fn low_severity_and_test_context_round_trip() {
    let content = protocol_content();
    let text = to_cbom_json(&content, &fixed_stamp()).expect("serialize");
    let read = from_cbom_json(&text).expect("read back");
    assert_eq!(read.findings[0].severity, Severity::Low);
    assert_eq!(read.findings[0].context, Context::Test);
    assert_eq!(read.findings[0].track, None);
    assert_eq!(normalize(&read), normalize(&content));
}

#[test]
fn a_finding_group_without_context_reads_as_main() {
    let doc = json!({
        "metadata": {"properties": [{"name": "torvon:contract-version", "value": "1"}]},
        "components": [{
            "type": "cryptographic-asset", "name": "RSA",
            "cryptoProperties": {"assetType": "algorithm", "algorithmProperties": {"primitive": "pke"}},
            "evidence": {"occurrences": [{"location": "a.java", "line": 1}]},
            "properties": [
                {"name": "torvon:finding:0:rule-id", "value": "r"},
                {"name": "torvon:finding:0:severity", "value": "high"},
                {"name": "torvon:finding:0:language", "value": "java"},
                {"name": "torvon:finding:0:file", "value": "a.java"}
            ]
        }]
    });
    let read = from_cbom_json(&doc.to_string()).expect("read");
    assert_eq!(read.findings[0].context, Context::Main);
}

fn coverage() -> Coverage {
    Coverage {
        files_analyzed: 12,
        files_with_parse_errors: 2,
        incomplete: vec![
            IncompleteEntry {
                file: "src/gen/Big.java".to_string(),
                reason: IncompleteReason::TimeLimit,
            },
            IncompleteEntry {
                file: "a/Other.java".to_string(),
                reason: IncompleteReason::TooLarge,
            },
        ],
        incomplete_more: 3,
        searched_languages: vec!["java".to_string(), "js".to_string()],
        not_measured: vec!["Cloud".to_string(), "Binaries".to_string()],
    }
}

#[test]
fn coverage_is_written_to_the_metadata_in_a_stable_order() {
    let mut content = protocol_content();
    content.coverage = Some(coverage());
    let doc = document(&content);
    let props = names(&doc, "/metadata/properties");
    assert_eq!(
        props,
        [
            "torvon:contract-version",
            "torvon:files-analyzed",
            "torvon:files-with-parse-errors",
            "torvon:incomplete:0:file",
            "torvon:incomplete:0:reason",
            "torvon:incomplete:1:file",
            "torvon:incomplete:1:reason",
            "torvon:incomplete-more",
            "torvon:searched-languages",
            "torvon:not-measured:0",
            "torvon:not-measured:1",
        ]
    );
    let values: Vec<&str> = doc["metadata"]["properties"]
        .as_array()
        .expect("properties")
        .iter()
        .map(|entry| entry["value"].as_str().expect("value"))
        .collect();
    assert_eq!(values[3], "a/Other.java");
    assert_eq!(values[4], "too-large");
    assert_eq!(values[5], "src/gen/Big.java");
    let text = doc.to_string();
    assert_eq!(validate_cbom(text.as_bytes()), Verdict::Valid, "{text}");
}

#[test]
fn coverage_round_trips() {
    let mut content = protocol_content();
    content.coverage = Some(coverage());
    let text = to_cbom_json(&content, &fixed_stamp()).expect("serialize");
    let read = from_cbom_json(&text).expect("read back");
    assert_eq!(normalize(&read), normalize(&content));
}

#[test]
fn no_coverage_means_no_coverage_properties() {
    let doc = document(&protocol_content());
    let props = names(&doc, "/metadata/properties");
    assert_eq!(props, ["torvon:contract-version"]);
}

#[test]
fn output_does_not_depend_on_the_order_of_incomplete_entries() {
    let mut first = protocol_content();
    first.coverage = Some(coverage());
    let mut second = first.clone();
    if let Some(c) = second.coverage.as_mut() {
        c.incomplete.reverse();
    }
    let a = to_cbom_json(&first, &fixed_stamp()).expect("serialize");
    let b = to_cbom_json(&second, &fixed_stamp()).expect("serialize");
    assert_eq!(a, b);
}

#[test]
fn coverage_changes_the_serial_number() {
    let plain = document(&protocol_content());
    let mut with = protocol_content();
    with.coverage = Some(coverage());
    assert_ne!(plain["serialNumber"], document(&with)["serialNumber"]);
}

#[test]
fn too_many_or_too_long_incomplete_entries_are_refused() {
    let mut content = protocol_content();
    let many = Coverage {
        incomplete: (0..=MAX_INCOMPLETE_ENTRIES)
            .map(|n| IncompleteEntry {
                file: format!("f{n}.java"),
                reason: IncompleteReason::TimeLimit,
            })
            .collect(),
        ..Coverage::default()
    };
    content.coverage = Some(many);
    assert_eq!(content.check(), Err(ContractError::TooManyIncomplete));
    let long = Coverage {
        incomplete: vec![IncompleteEntry {
            file: "x".repeat(1025),
            reason: IncompleteReason::TimeLimit,
        }],
        ..Coverage::default()
    };
    content.coverage = Some(long);
    assert_eq!(content.check(), Err(ContractError::IncompletePathTooLong));
}

fn v1_document(with_track: bool, version: &str) -> String {
    let mut props = vec![
        json!({"name": "torvon:finding:0:rule-id", "value": "r"}),
        json!({"name": "torvon:finding:0:severity", "value": "high"}),
        json!({"name": "torvon:finding:0:language", "value": "java"}),
        json!({"name": "torvon:finding:0:file", "value": "a.java"}),
    ];
    if with_track {
        props.push(json!({"name": "torvon:finding:0:track", "value": "B"}));
        props.push(json!({"name": "torvon:finding:0:status", "value": "long-lived-forgeable"}));
    }
    json!({
        "bomFormat": "CycloneDX", "specVersion": "1.6", "version": 1,
        "serialNumber": "urn:uuid:3e671687-395b-41f5-a30f-a58921a69b79",
        "metadata": {"properties": [{"name": "torvon:contract-version", "value": version}]},
        "components": [{
            "type": "cryptographic-asset", "bom-ref": "x", "name": "RSA",
            "cryptoProperties": {"assetType": "algorithm", "algorithmProperties": {"primitive": "pke"}},
            "evidence": {"occurrences": [{"location": "a.java", "line": 1}]},
            "properties": props
        }]
    })
    .to_string()
}

#[test]
fn track_and_status_are_optional() {
    for with_track in [true, false] {
        let text = v1_document(with_track, "1");
        assert_eq!(validate_cbom(text.as_bytes()), Verdict::Valid, "{text}");
        let read = from_cbom_json(&text).expect("read");
        assert_eq!(read.findings[0].track.is_some(), with_track);
    }
}

#[test]
fn only_contract_version_one_is_accepted() {
    for version in ["0", "2", "99"] {
        let text = v1_document(true, version);
        assert!(
            matches!(validate_cbom(text.as_bytes()), Verdict::Invalid { .. }),
            "version {version}"
        );
    }
}

#[test]
fn an_incomplete_entry_without_a_reason_is_refused() {
    let mut doc: Value = serde_json::from_str(&v1_document(true, "1")).expect("JSON");
    doc["metadata"]["properties"] = json!([
        {"name": "torvon:contract-version", "value": "1"},
        {"name": "torvon:incomplete:0:file", "value": "a.java"}
    ]);
    assert!(matches!(
        validate_cbom(doc.to_string().as_bytes()),
        Verdict::Invalid { .. }
    ));
}
