//! Which probes run, in which order, and when a target is given up (FR-004, FR-008).
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use crate::scripted;

use scripted::{fixture, scan, Scripted};
use torvon_endpoint::{Behaviour, ConnectFailure, Outcome, TargetStatus};

#[test]
fn each_group_is_offered_alone_and_then_the_browser_offer() {
    let server = Scripted::new(fixture("hybrid"));
    let result = scan(&server);
    let offers = server.offers.lock().expect("lock");
    assert_eq!(offers.len(), 9);
    assert!(offers[..8].iter().all(|offer| offer.len() == 1));
    assert_eq!(offers[0], ["X25519MLKEM768"]);
    assert_eq!(
        offers[8],
        ["X25519MLKEM768", "X25519", "secp256r1", "secp384r1"]
    );
    assert_eq!(result.default_negotiated.as_deref(), Some("X25519MLKEM768"));
    assert_eq!(result.status, TargetStatus::Ok);
}

#[test]
fn a_target_that_cannot_be_reached_is_given_up_after_one_probe() {
    for (failure, status) in [
        (ConnectFailure::Refused, TargetStatus::Refused),
        (ConnectFailure::Unreachable, TargetStatus::Unreachable),
        (ConnectFailure::TimedOut, TargetStatus::Timeout),
        (ConnectFailure::NotTls, TargetStatus::TlsError),
    ] {
        let mut server = Scripted::new(fixture("hybrid"));
        server.always = Some(Outcome::Failed(failure));
        let result = scan(&server);
        assert_eq!(result.status, status);
        assert_eq!(server.offers.lock().expect("lock").len(), 1);
        assert!(result.groups.is_empty());
    }
}

#[test]
fn a_server_that_completes_no_handshake_is_not_measured() {
    for (behaviour, status) in [
        (Behaviour::Alert, TargetStatus::TlsError),
        (Behaviour::Timeout, TargetStatus::Timeout),
    ] {
        let mut server = Scripted::new(fixture("hybrid"));
        server.always = Some(Outcome::Refused(behaviour));
        assert_eq!(scan(&server).status, status);
    }
}
