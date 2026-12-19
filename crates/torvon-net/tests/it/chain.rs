//! Chain validation against the trust store in use (FR-013). It is recorded, never fatal.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use std::net::{IpAddr, Ipv4Addr};
use std::time::Duration;

use torvon_endpoint::{
    builtin_groups, parse_target, ChainValidation, HandshakeProbe, Outcome, ProbeRequest,
    TargetOrigin, TrustSource, ValidationFailure,
};
use torvon_net::test_server::{start, Identity, Options};
use torvon_net::{RustlsProbe, TrustAnchors};

/// The verdict and the chain length of one handshake with `server`, checked against `anchors`.
fn measure(port: u16, host: &str, anchors: &TrustAnchors) -> (ChainValidation, usize) {
    let table = builtin_groups().expect("groups");
    let target =
        parse_target(&format!("{host}:{port}"), TargetOrigin::Argument(0)).expect("a target");
    let outcome = RustlsProbe::new(&table)
        .checking_against(anchors)
        .probe(&ProbeRequest {
            target: &target,
            address: IpAddr::V4(Ipv4Addr::LOCALHOST),
            groups: vec!["X25519".to_string()],
            allow_tls12: true,
            head_request: false,
            timeout: Duration::from_secs(5),
        });
    let Outcome::Completed {
        validation, chain, ..
    } = outcome
    else {
        unreachable!("the handshake completes: {outcome:?}");
    };
    (validation, chain.len())
}

#[test]
fn a_chain_is_valid_only_against_its_own_authority() {
    let server = start(Options {
        identity: Identity::SignedByTestCa,
        ..Options::default()
    });
    let ca = server.ca_pem.clone().expect("a test CA");
    let trusted = TrustAnchors::from_pem(ca.as_bytes()).expect("anchors");
    assert_eq!(trusted.source(), TrustSource::File);
    assert_eq!(
        measure(server.port, "localhost", &trusted),
        (ChainValidation::Valid, 2)
    );
    assert_eq!(
        measure(server.port, "other.example", &trusted).0,
        ChainValidation::Invalid(ValidationFailure::NameMismatch)
    );
    let stranger = start(Options {
        identity: Identity::SignedByTestCa,
        ..Options::default()
    });
    let other = stranger.ca_pem.expect("another CA");
    let other = TrustAnchors::from_pem(other.as_bytes()).expect("anchors");
    let (verdict, length) = measure(server.port, "localhost", &other);
    assert!(
        matches!(verdict, ChainValidation::Invalid(_)),
        "{verdict:?}"
    );
    assert_eq!(length, 2, "the chain is still reported");
}

#[test]
fn text_that_holds_no_certificate_gives_no_anchors() {
    assert!(TrustAnchors::from_pem(b"not a certificate").is_none());
    assert!(TrustAnchors::from_pem(b"").is_none());
}

#[test]
fn a_server_with_an_ml_dsa_certificate_presents_it_because_it_is_offered() {
    let server = start(Options {
        identity: Identity::MlDsaWhenOffered,
        ..Options::default()
    });
    let ca = server.ca_pem.clone().expect("a test CA");
    let trusted = TrustAnchors::from_pem(ca.as_bytes()).expect("anchors");
    let table = builtin_groups().expect("groups");
    let target = parse_target(
        &format!("localhost:{}", server.port),
        TargetOrigin::Argument(0),
    )
    .expect("a target");
    let outcome = RustlsProbe::new(&table)
        .checking_against(&trusted)
        .probe(&ProbeRequest {
            target: &target,
            address: IpAddr::V4(Ipv4Addr::LOCALHOST),
            groups: vec!["X25519".to_string()],
            allow_tls12: false,
            head_request: false,
            timeout: Duration::from_secs(5),
        });
    let Outcome::Completed { chain, .. } = outcome else {
        unreachable!("the handshake completes: {outcome:?}");
    };
    let leaf = torvon_endpoint::certificate_info(0, chain[0].as_slice());
    assert_eq!(leaf.key_algorithm, "ml-dsa-44");
}
