//! A check this version does not perform is listed, never missing (FR-026).
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

mod scripted;

use scripted::{fixture, scan, Scripted};
use torvon_endpoint::{
    builtin_groups, not_probed, parse_target, Acceptance, ConnectFailure, GroupAnswer, Outcome,
    TargetOrigin, TargetStatus,
};

const CHECKS: [&str; 12] = [
    "TLS 1.0",
    "TLS 1.1",
    "TLS 1.2",
    "TLS 1.2 RSA key transport",
    "X25519Kyber768Draft00",
    "The origin server behind a CDN or proxy that ends the TLS connection.",
    "Addresses of a name other than the one probed.",
    "Key exchange groups outside the probed set, such as MLKEM512, secp521r1 and x448.",
    "Cipher suites, session resumption and client certificate authentication paths.",
    "STARTTLS and protocols other than TLS.",
    "Certificate revocation.",
    "Certificates other than the leaf, and leaf keys such as DSA, get no finding.",
];

#[test]
fn a_measured_target_lists_the_checks_of_the_release() {
    let result = scan(&Scripted::new(fixture("hybrid")));
    assert_eq!(result.not_measured, CHECKS);
    assert!(matches!(
        result.rsa_key_transport,
        Acceptance::NotMeasured(_)
    ));
    assert!(result.groups.iter().any(|(name, answer)| {
        name == "X25519Kyber768Draft00" && matches!(answer, GroupAnswer::NotMeasured(_))
    }));
}

#[test]
fn an_unreachable_target_lists_them_too() {
    let mut server = Scripted::new(fixture("hybrid"));
    server.always = Some(Outcome::Failed(ConnectFailure::Unreachable));
    assert_eq!(scan(&server).not_measured, CHECKS);
}

#[test]
fn a_target_that_is_never_probed_lists_them_too() {
    let table = builtin_groups().expect("groups");
    let target = parse_target("example.com", TargetOrigin::Argument(0)).expect("a target");
    let result = not_probed(&table, target, TargetStatus::Invalid, "not read");
    assert_eq!(result.not_measured, CHECKS);
}
