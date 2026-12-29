//! The CBOM of an endpoint scan (spec 005, `contracts/cbom-properties.md`).
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use crate::scripted;

use scripted::{fixture, scan, Scripted};
use serde_json::Value;
use torvon_cbom::{from_cbom_json, to_cbom_json, validate_cbom, BuildStamp, Verdict};
use torvon_endpoint::{builtin_groups, builtin_taxonomy, to_cbom, Acceptance, ProbeResult};

fn text_of(result: ProbeResult) -> String {
    let table = builtin_groups().expect("groups");
    let taxonomy = builtin_taxonomy().expect("taxonomy");
    let content = to_cbom(&[result], &table, &taxonomy).expect("content");
    let stamp = BuildStamp::fixed(1, "0.0.0").expect("a stamp");
    to_cbom_json(&content, &stamp).expect("serialize")
}

fn property<'a>(component: &'a Value, name: &str) -> Option<&'a str> {
    component["properties"]
        .as_array()?
        .iter()
        .find(|entry| entry["name"] == name)?["value"]
        .as_str()
}

#[test]
fn the_component_says_what_was_measured_and_what_was_not() {
    let mut result = scan(&Scripted::new(fixture("classical-only")));
    result.client_auth_requested = true;
    let text = text_of(result);
    assert_eq!(validate_cbom(text.as_bytes()), Verdict::Valid, "{text}");
    let document: Value = serde_json::from_str(&text).expect("JSON");
    let component = &document["components"][0];
    assert_eq!(component["bom-ref"], "endpoint:example.com:443/kx");
    for (name, value) in [
        ("torvon:source", "network"),
        ("torvon:endpoint", "example.com:443"),
        ("torvon:address", "192.0.2.1"),
        ("torvon:sni", "example.com"),
        ("torvon:status", "ok"),
        ("torvon:group:X25519", "accepted"),
        ("torvon:group:MLKEM768", "not-accepted:alert"),
        ("torvon:group:X25519Kyber768Draft00", "not-measured"),
        ("torvon:negotiated-group", "X25519"),
        ("torvon:version:1.3", "accepted"),
        ("torvon:version:1.2", "not-accepted"),
        ("torvon:rsa-key-transport", "not-accepted"),
        ("torvon:client-auth-requested", "true"),
        ("torvon:not-measured:0", "X25519Kyber768Draft00"),
        ("torvon:finding:0:rule-id", "kx-classical-only"),
        ("torvon:finding:0:endpoint", "example.com:443"),
        ("torvon:finding:0:severity", "high"),
    ] {
        assert_eq!(property(component, name), Some(value), "{name}");
    }
}

#[test]
fn the_document_reads_back_and_writes_the_same_bytes() {
    let text = text_of(scan(&Scripted::new(fixture("hybrid"))));
    let content = from_cbom_json(&text).expect("read back");
    let stamp = BuildStamp::fixed(1, "0.0.0").expect("a stamp");
    assert_eq!(to_cbom_json(&content, &stamp).expect("serialize"), text);
}

#[test]
fn every_condition_of_a_target_is_a_finding_on_its_component() {
    let mut result = scan(&Scripted::new(fixture("classical-only")));
    result.rsa_key_transport = Acceptance::Accepted;
    result.versions.push(("TLS 1.0", Acceptance::Accepted));
    let text = text_of(result);
    assert_eq!(validate_cbom(text.as_bytes()), Verdict::Valid, "{text}");
    let document: Value = serde_json::from_str(&text).expect("JSON");
    let component = &document["components"][0];
    let mut ids: Vec<&str> = (0..3)
        .filter_map(|n| property(component, &format!("torvon:finding:{n}:rule-id")))
        .collect();
    ids.sort_unstable();
    assert_eq!(
        ids,
        [
            "kx-classical-only",
            "kx-legacy-protocol",
            "kx-rsa-key-transport"
        ]
    );
}

#[test]
fn ml_kem_accepted_and_not_negotiated_marks_the_tls_component() {
    let text = text_of(scan(&Scripted::new(fixture("hybrid-not-negotiated"))));
    assert_eq!(validate_cbom(text.as_bytes()), Verdict::Valid, "{text}");
    let document: Value = serde_json::from_str(&text).expect("JSON");
    let component = &document["components"][0];
    let field = |n: usize, name: &str| property(component, &format!("torvon:finding:{n}:{name}"));
    let index = |id: &str| (0..2).find(|n| field(*n, "rule-id") == Some(id));
    let found = index("kx-mlkem-not-negotiated").expect("the finding");
    assert_eq!(field(found, "pqc"), Some("vulnerable"));
    assert_eq!(field(found, "family"), Some("elliptic-curve"));
    assert!(index("kx-hybrid-mlkem").is_some());
}
