//! A finding is about a file or about a network endpoint, never both and never neither
//! (spec 005, `contracts/cbom-properties.md`).
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use crate::samples;

use samples::{fixed_stamp, sample_content};
use serde_json::{json, Value};
use torvon_cbom::{
    from_cbom_json, to_cbom_json, validate_cbom, AssetKind, CbomContent, Context, CryptoAsset,
    EndpointRef, Finding, Place, Pqc, Primitive, Severity, Verdict,
};

fn endpoint_content() -> CbomContent {
    let endpoint = EndpointRef::new("api.example.com:443").expect("a valid endpoint");
    let place = Place::Endpoint(endpoint);
    let asset = CryptoAsset::new(
        AssetKind::Protocol,
        "TLS",
        Primitive::Unknown,
        None,
        vec![place.as_location()],
    )
    .expect("valid asset");
    let finding = Finding {
        name_as_written: None,
        asset: 0,
        rule_id: "kx-classical-only".to_string(),
        track: None,
        severity: Severity::High,
        status: None,
        language: "tls".to_string(),
        place,
        recommendation: "Enable a hybrid ML-KEM group.".to_string(),
        context: Context::Main,
        pqc: Pqc::Vulnerable,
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

fn properties(document: &Value) -> Vec<(String, String)> {
    document["components"][0]["properties"]
        .as_array()
        .expect("properties")
        .iter()
        .map(|entry| {
            (
                entry["name"].as_str().expect("name").to_string(),
                entry["value"].as_str().expect("value").to_string(),
            )
        })
        .collect()
}

fn names(document: &Value) -> Vec<String> {
    properties(document)
        .into_iter()
        .map(|(name, _)| name)
        .collect()
}

fn verdict_of(document: &Value) -> Verdict {
    validate_cbom(document.to_string().as_bytes())
}

#[test]
fn an_endpoint_finding_is_written_with_the_endpoint_property_and_no_file() {
    let document = document(&endpoint_content());
    let found = properties(&document);
    assert!(found.contains(&(
        "torvon:finding:0:endpoint".to_string(),
        "api.example.com:443".to_string()
    )));
    let names = names(&document);
    assert!(!names.contains(&"torvon:finding:0:file".to_string()));
    assert!(!names.contains(&"torvon:finding:0:line".to_string()));
}

#[test]
fn an_endpoint_finding_round_trips() {
    let content = endpoint_content();
    let text = to_cbom_json(&content, &fixed_stamp()).expect("serialize");
    let back = from_cbom_json(&text).expect("read back");
    assert_eq!(back.findings, content.findings);
    assert_eq!(
        back.findings[0].place,
        Place::Endpoint(EndpointRef::new("api.example.com:443").expect("endpoint"))
    );
}

#[test]
fn the_asset_of_an_endpoint_finding_is_located_at_the_endpoint() {
    let document = document(&endpoint_content());
    assert_eq!(
        document["components"][0]["evidence"]["occurrences"],
        json!([{"location": "api.example.com:443"}])
    );
}

#[test]
fn a_finding_with_a_file_place_or_an_endpoint_place_validates() {
    assert_eq!(verdict_of(&document(&endpoint_content())), Verdict::Valid);
    assert_eq!(verdict_of(&document(&sample_content())), Verdict::Valid);
}

fn with_property(mut document: Value, name: &str, value: &str) -> Value {
    document["components"][0]["properties"]
        .as_array_mut()
        .expect("properties")
        .push(json!({"name": name, "value": value}));
    document
}

fn without_property(mut document: Value, name: &str) -> Value {
    document["components"][0]["properties"]
        .as_array_mut()
        .expect("properties")
        .retain(|entry| entry["name"] != name);
    document
}

#[test]
fn a_finding_with_both_places_is_rejected() {
    let both = with_property(
        document(&endpoint_content()),
        "torvon:finding:0:file",
        "src/A.java",
    );
    assert!(matches!(verdict_of(&both), Verdict::Invalid { .. }));
}

#[test]
fn a_finding_with_neither_place_is_rejected() {
    let neither = without_property(document(&endpoint_content()), "torvon:finding:0:endpoint");
    assert!(matches!(verdict_of(&neither), Verdict::Invalid { .. }));
}

#[test]
fn an_empty_endpoint_is_rejected_by_the_model() {
    assert!(EndpointRef::new("").is_none());
    assert!(EndpointRef::new("   ").is_none());
}

#[test]
fn the_output_for_a_file_finding_has_no_endpoint_property() {
    let names = names(&document(&sample_content()));
    assert!(names.iter().all(|name| !name.ends_with(":endpoint")));
}

#[test]
fn an_endpoint_cbom_stays_at_contract_version_one() {
    let document = document(&endpoint_content());
    assert_eq!(
        document["metadata"]["properties"][0],
        json!({"name": "torvon:contract-version", "value": "1"})
    );
}
