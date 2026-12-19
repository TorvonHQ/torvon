//! The class each server takes (FR-010), driven by the fixtures of `corpus/endpoint/probe/`.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use crate::scripted;

use scripted::{fixture, scan, Scripted};
use torvon_endpoint::{
    builtin_groups, builtin_taxonomy, classify, Acceptance, GroupAnswer, ProbeResult,
};

fn classes_of(result: &ProbeResult) -> Vec<String> {
    let table = builtin_groups().expect("groups");
    let taxonomy = builtin_taxonomy().expect("taxonomy");
    let found = classify(result, &table, &taxonomy);
    found
        .row
        .into_iter()
        .chain(found.transport_failure)
        .map(|class| class.id.clone())
        .collect()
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
