//! The table of research R1b: a dropped large `ClientHello` is not a refusal (FR-027).
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use crate::scripted;

use scripted::{fixture, scan, Scripted};
use torvon_cbom::Severity;
use torvon_endpoint::{builtin_groups, builtin_taxonomy, classify};

const HYBRIDS: [&str; 3] = ["X25519MLKEM768", "SecP256r1MLKEM768", "SecP384r1MLKEM1024"];

fn failure(hybrid: &str, x25519: &str) -> Option<Severity> {
    let mut server = fixture("classical-only");
    for name in ["MLKEM768", "MLKEM1024"] {
        server
            .answers
            .insert(name.to_string(), "closed".to_string());
    }
    for name in HYBRIDS {
        server.answers.insert(name.to_string(), hybrid.to_string());
    }
    server
        .answers
        .insert("X25519".to_string(), x25519.to_string());
    let result = scan(&Scripted::new(server));
    let table = builtin_groups().expect("groups");
    let taxonomy = builtin_taxonomy().expect("taxonomy");
    classify(&result, &table, &taxonomy)
        .rows
        .into_iter()
        .find(|class| class.id == "kx-large-client-hello")
        .map(|class| class.severity)
}

#[test]
fn a_dropped_hybrid_offer_beside_a_working_x25519_is_a_transport_failure() {
    assert_eq!(failure("reset", "accepted"), Some(Severity::High));
    assert_eq!(failure("timeout", "accepted"), Some(Severity::High));
}

#[test]
fn an_alert_is_a_refusal() {
    assert_eq!(failure("alert", "accepted"), None);
    assert_eq!(failure("closed", "accepted"), None);
}

#[test]
fn when_x25519_fails_too_nothing_is_said_about_the_client_hello() {
    assert_eq!(failure("reset", "reset"), None);
    assert_eq!(failure("timeout", "alert"), None);
}

#[test]
fn a_drop_beside_an_alerted_large_offer_is_not_blamed_on_the_size() {
    let mut server = fixture("hybrid-offer-reset");
    server
        .answers
        .insert("MLKEM768".to_string(), "alert".to_string());
    let result = scan(&Scripted::new(server));
    let table = builtin_groups().expect("groups");
    let taxonomy = builtin_taxonomy().expect("taxonomy");
    let found = classify(&result, &table, &taxonomy);
    assert!(found.rows.is_empty(), "a dropped offer is not a refusal");
}
