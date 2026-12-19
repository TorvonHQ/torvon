//! The group a browser-like offer negotiates is recorded apart from the accepted groups (FR-008).
#![allow(clippy::expect_used, clippy::panic)] // integration tests fail loudly

use crate::server;

use rustls::crypto::aws_lc_rs::kx_group;
use server::{probe, start, Options};
use torvon_endpoint::{builtin_groups, Outcome};

fn negotiated(outcome: Outcome) -> String {
    match outcome {
        Outcome::Completed {
            negotiated_group, ..
        } => negotiated_group,
        other => panic!("not completed: {other:?}"),
    }
}

#[test]
fn a_hybrid_group_a_browser_does_not_offer_is_accepted_but_not_negotiated() {
    let server = start(Options {
        groups: vec![kx_group::SECP256R1MLKEM768, kx_group::X25519],
        ..Options::default()
    });
    let table = builtin_groups().expect("groups");
    let offer: Vec<&str> = table.browser_default().iter().map(String::as_str).collect();
    assert_eq!(negotiated(probe(server.port, &offer, true)), "X25519");
    assert_eq!(
        negotiated(probe(server.port, &["SecP256r1MLKEM768"], false)),
        "SecP256r1MLKEM768"
    );
}
