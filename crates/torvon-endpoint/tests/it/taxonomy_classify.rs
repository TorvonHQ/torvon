//! The class each server takes (FR-010), driven by the fixtures of `corpus/endpoint/probe/`.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use crate::scripted;

use scripted::{fixture, scan, Scripted};
use torvon_endpoint::{
    builtin_groups, builtin_taxonomy, classify, Acceptance, GroupAnswer, ProbeResult, TargetStatus,
};

fn classes_of(result: &ProbeResult) -> Vec<String> {
    let table = builtin_groups().expect("groups");
    let taxonomy = builtin_taxonomy().expect("taxonomy");
    let found = classify(result, &table, &taxonomy);
    found.rows.iter().map(|class| class.id.clone()).collect()
}

#[test]
fn every_fixture_gets_the_classes_it_expects_and_none_it_forbids() {
    for name in [
        "hybrid",
        "pure-mlkem",
        "classical-only",
        "tls12-only",
        "hybrid-offer-reset",
        "rsa-key-transport",
        "legacy-protocol",
        "legacy-classical",
        "hybrid-not-negotiated",
        "secp256r1mlkem768-not-negotiated",
    ] {
        let server = fixture(name);
        let expected: Vec<String> = std::iter::once(server.expect_class.clone())
            .chain(server.expect_also.clone())
            .collect();
        let absent = server.absent_classes.clone();
        let found = classes_of(&scan(&Scripted::new(server)));
        assert_eq!(found, expected, "{name}");
        assert!(found.iter().all(|c| !absent.contains(c)), "{name}");
    }
}

#[test]
fn a_tls_1_2_server_is_recorded_as_not_accepting_tls_1_3() {
    let result = scan(&Scripted::new(fixture("tls12-only")));
    assert!(result
        .versions
        .contains(&("TLS 1.3", Acceptance::NotAccepted)));
    assert!(result.versions.contains(&("TLS 1.2", Acceptance::Accepted)));
}

#[test]
fn a_group_that_was_not_measured_is_never_read_as_absent() {
    let mut result = scan(&Scripted::new(fixture("classical-only")));
    for (name, answer) in &mut result.groups {
        if name == "MLKEM768" {
            *answer = GroupAnswer::NotMeasured("the connection could not be made");
        }
    }
    assert!(classes_of(&result).is_empty());
}

#[test]
fn a_group_that_was_not_measured_is_never_read_as_accepted() {
    let mut result = scan(&Scripted::new(fixture("hybrid")));
    for (_, answer) in &mut result.groups {
        if *answer == GroupAnswer::Accepted {
            *answer = GroupAnswer::NotMeasured("the connection could not be made");
        }
    }
    assert!(!classes_of(&result).contains(&"kx-hybrid-mlkem".to_string()));
}

/// A hybrid server whose ML-KEM answers were never measured.
fn undecided_groups() -> ProbeResult {
    let mut result = scan(&Scripted::new(fixture("hybrid")));
    for (_, answer) in &mut result.groups {
        *answer = GroupAnswer::NotMeasured("the connection could not be made");
    }
    result
}

#[test]
fn undecided_groups_do_not_hide_the_other_findings() {
    let mut result = undecided_groups();
    result.rsa_key_transport = Acceptance::Accepted;
    result.versions = vec![("TLS 1.1", Acceptance::Accepted)];
    assert_eq!(
        classes_of(&result),
        ["kx-rsa-key-transport", "kx-legacy-protocol"]
    );
}

#[test]
fn a_check_that_was_not_measured_gives_no_finding() {
    let mut result = undecided_groups();
    result.rsa_key_transport = Acceptance::NotMeasured("no answer");
    result.versions = vec![("TLS 1.0", Acceptance::NotMeasured("no answer"))];
    assert!(classes_of(&result).is_empty());
}

#[test]
fn a_target_that_was_not_measured_has_no_finding() {
    let mut result = scan(&Scripted::new(fixture("rsa-key-transport")));
    result.status = TargetStatus::Refused;
    assert!(classes_of(&result).is_empty());
}

#[test]
fn a_dropped_large_client_hello_keeps_the_taxonomy_order() {
    let mut result = scan(&Scripted::new(fixture("hybrid-offer-reset")));
    result.rsa_key_transport = Acceptance::Accepted;
    assert_eq!(
        classes_of(&result),
        ["kx-rsa-key-transport", "kx-large-client-hello"]
    );
}

#[test]
fn each_fixture_has_the_most_severe_finding_it_should() {
    for (name, most_severe) in [
        ("hybrid", "kx-hybrid-mlkem"),
        ("pure-mlkem", "kx-mlkem-not-negotiated"),
        ("classical-only", "kx-classical-only"),
        ("tls12-only", "kx-classical-only"),
        ("hybrid-offer-reset", "kx-large-client-hello"),
        ("rsa-key-transport", "kx-rsa-key-transport"),
        ("legacy-protocol", "kx-legacy-protocol"),
        ("legacy-classical", "kx-classical-only"),
        ("hybrid-not-negotiated", "kx-mlkem-not-negotiated"),
        (
            "secp256r1mlkem768-not-negotiated",
            "kx-mlkem-not-negotiated",
        ),
    ] {
        let found = classes_of(&scan(&Scripted::new(fixture(name))));
        assert_eq!(
            found.first().map(String::as_str),
            Some(most_severe),
            "{name}"
        );
    }
}

#[test]
fn a_browser_offer_that_did_not_complete_says_nothing_about_negotiation() {
    let mut result = scan(&Scripted::new(fixture("hybrid-not-negotiated")));
    result.default_negotiated = None;
    assert_eq!(classes_of(&result), ["kx-hybrid-mlkem"]);
}
