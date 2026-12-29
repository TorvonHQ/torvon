//! A check this version does not perform is listed, never missing (FR-026).
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use crate::scripted;

use scripted::{fixture, scan, Scripted};
use torvon_endpoint::{
    builtin_groups, not_probed, parse_target, Acceptance, ConnectFailure, GroupAnswer, Outcome,
    TargetOrigin, TargetStatus,
};

/// What no scan looks at, after the group that is never probed.
const ALWAYS: [&str; 9] = [
    "X25519Kyber768Draft00",
    "The origin server behind a CDN or proxy that ends the TLS connection.",
    "Addresses of a name other than the one probed.",
    "Key exchange groups outside the probed set, such as MLKEM512, secp521r1 and x448.",
    "Cipher suites, session resumption and client certificate authentication paths.",
    "STARTTLS and protocols other than TLS.",
    "Certificate revocation.",
    "Certificates of the chain are judged only for P-256 CA keys, weak RSA keys, RSA PKCS#1 v1.5 signatures with MD5 or SHA-1, ECDSA signatures with SHA-1 and the validation verdict, and leaf keys such as DSA get no key finding.",
    "Paths a client may build with certificates the server did not send, and certificates the server may hold for other clients.",
];
const LEGACY: [&str; 4] = ["TLS 1.0", "TLS 1.1", "TLS 1.2", "TLS 1.2 RSA key transport"];

fn everything() -> Vec<&'static str> {
    LEGACY.iter().chain(&ALWAYS).copied().collect()
}

#[test]
fn a_target_that_answers_every_check_lists_only_the_limits() {
    let result = scan(&Scripted::new(fixture("hybrid")));
    assert_eq!(result.not_measured, ALWAYS);
    assert_eq!(result.rsa_key_transport, Acceptance::NotAccepted);
    assert!(result.groups.iter().any(|(name, answer)| {
        name == "X25519Kyber768Draft00" && matches!(answer, GroupAnswer::NotMeasured(_))
    }));
}

#[test]
fn a_check_the_server_did_not_answer_is_listed() {
    let mut server = Scripted::new(fixture("hybrid"));
    server
        .fixture
        .legacy
        .insert("TLS 1.1".to_string(), "silent".to_string());
    assert_eq!(scan(&server).not_measured[0], "TLS 1.1");
}

#[test]
fn a_server_that_only_speaks_an_old_version_is_measured() {
    let mut server = Scripted::new(fixture("legacy-classical"));
    server.always = Some(Outcome::Refused(torvon_endpoint::Behaviour::Alert));
    let result = scan(&server);
    assert_eq!(result.status, TargetStatus::Ok);
    assert!(result.versions.contains(&("TLS 1.0", Acceptance::Accepted)));
}

#[test]
fn an_unreachable_target_lists_them_too() {
    let mut server = Scripted::new(fixture("hybrid"));
    server.always = Some(Outcome::Failed(ConnectFailure::Unreachable));
    assert_eq!(scan(&server).not_measured, everything());
}

#[test]
fn a_target_that_is_never_probed_lists_them_too() {
    let table = builtin_groups().expect("groups");
    let target = parse_target("example.com", TargetOrigin::Argument(0)).expect("a target");
    let result = not_probed(&table, target, TargetStatus::Invalid, "not read");
    assert_eq!(result.not_measured, everything());
}
