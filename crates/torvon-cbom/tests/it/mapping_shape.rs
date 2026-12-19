//! The serialized shape follows the contract mapping.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use crate::samples;

use samples::{fixed_stamp, sample_content};
use serde_json::{json, Value};
use std::collections::BTreeSet;
use torvon_cbom::{
    contract_version_of, from_document, to_cbom_json, validate_cbom, Verdict, CONTRACT_VERSION,
};

fn document() -> Value {
    let text = to_cbom_json(&sample_content(), &fixed_stamp()).expect("serialize");
    serde_json::from_str(&text).expect("JSON")
}

fn property<'a>(properties: &'a Value, name: &str) -> Option<&'a str> {
    properties
        .as_array()?
        .iter()
        .find(|entry| entry["name"] == name)
        .and_then(|entry| entry["value"].as_str())
}

#[test]
fn assets_are_cryptographic_asset_components_with_evidence() {
    let document = document();
    let components = document["components"].as_array().expect("components");
    assert_eq!(components.len(), 4);
    for component in components {
        assert_eq!(component["type"], "cryptographic-asset");
        assert!(component["cryptoProperties"]["assetType"].is_string());
        assert!(!component["evidence"]["occurrences"]
            .as_array()
            .expect("occurrences")
            .is_empty());
    }
    let rsa = components
        .iter()
        .find(|c| c["name"] == "RSA" && c["cryptoProperties"]["assetType"] == "algorithm")
        .expect("RSA algorithm");
    assert_eq!(
        rsa["cryptoProperties"]["algorithmProperties"]["primitive"],
        "pke"
    );
    assert_eq!(
        rsa["evidence"]["occurrences"],
        json!([
            {"location": "src/A.java", "line": 12},
            {"location": "src/B.java", "line": 30}
        ])
    );
}

#[test]
fn findings_become_indexed_torvon_properties() {
    let document = document();
    let rsa = document["components"]
        .as_array()
        .expect("components")
        .iter()
        .find(|c| c["name"] == "RSA" && c["cryptoProperties"]["assetType"] == "algorithm")
        .expect("RSA algorithm");
    let properties = &rsa["properties"];
    assert_eq!(property(properties, "torvon:key-size"), Some("2048"));
    let found: Vec<String> = properties
        .as_array()
        .expect("properties")
        .iter()
        .filter_map(|entry| entry["name"].as_str())
        .filter(|name| name.ends_with(":rule-id"))
        .map(str::to_string)
        .collect();
    assert_eq!(found.len(), 2, "{found:?}");
    let first = &found[0];
    let prefix = first.trim_end_matches("rule-id");
    for field in ["track", "severity", "status", "language", "file", "line"] {
        assert!(
            property(properties, &format!("{prefix}{field}")).is_some(),
            "{field}"
        );
    }
}

#[test]
fn a_finding_without_a_line_has_no_line_property() {
    let text = to_cbom_json(&sample_content(), &fixed_stamp()).expect("serialize");
    assert!(text.contains("torvon:finding:"));
    let document = document();
    let certificate = document["components"]
        .as_array()
        .expect("components")
        .iter()
        .find(|c| c["cryptoProperties"]["assetType"] == "certificate")
        .expect("certificate");
    let lines = certificate["properties"]
        .as_array()
        .expect("properties")
        .iter()
        .filter(|entry| entry["name"].as_str().is_some_and(|n| n.ends_with(":line")))
        .count();
    assert_eq!(lines, 0);
}

#[test]
fn metadata_names_the_tool_the_cyclonedx_version_and_the_contract_version() {
    let document = document();
    let tool = &document["metadata"]["tools"]["components"][0];
    assert_eq!(tool["name"], "torvon");
    assert_eq!(tool["version"], "0.0.0");
    assert_eq!(
        property(&tool["properties"], "torvon:cyclonedx-version"),
        Some("1.6")
    );
    assert_eq!(document["specVersion"], "1.6");
    assert_eq!(
        property(
            &document["metadata"]["properties"],
            "torvon:contract-version"
        ),
        Some(CONTRACT_VERSION.to_string().as_str())
    );
    assert_eq!(contract_version_of(&document), Some(CONTRACT_VERSION));
}

/// Collects every object key of a document.
fn keys(value: &Value, found: &mut BTreeSet<String>) {
    match value {
        Value::Object(map) => {
            for (key, inner) in map {
                found.insert(key.clone());
                keys(inner, found);
            }
        }
        Value::Array(items) => items.iter().for_each(|item| keys(item, found)),
        _ => {}
    }
}

#[test]
fn key_and_certificate_assets_carry_metadata_only() {
    let mut found = BTreeSet::new();
    keys(&document(), &mut found);
    let allowed: BTreeSet<String> = [
        "algorithmProperties",
        "assetType",
        "bom-ref",
        "bomFormat",
        "components",
        "cryptoProperties",
        "evidence",
        "line",
        "location",
        "metadata",
        "name",
        "occurrences",
        "parameterSetIdentifier",
        "primitive",
        "properties",
        "serialNumber",
        "specVersion",
        "timestamp",
        "tools",
        "type",
        "value",
        "version",
    ]
    .iter()
    .map(ToString::to_string)
    .collect();
    let extra: Vec<_> = found.difference(&allowed).collect();
    assert!(extra.is_empty(), "unexpected fields: {extra:?}");
    let text = document().to_string();
    for marker in ["BEGIN", "PRIVATE KEY", "CERTIFICATE-----"] {
        assert!(!text.contains(marker), "{marker}");
    }
}

#[test]
fn unknown_torvon_names_are_still_read_and_valid() {
    let mut document = document();
    document["components"][0]["properties"] = json!([
        {"name": "torvon:future-thing", "value": "x"}
    ]);
    let text = document.to_string();
    assert_eq!(validate_cbom(text.as_bytes()), Verdict::Valid, "{text}");
    assert!(from_document(&document).is_ok());
}
