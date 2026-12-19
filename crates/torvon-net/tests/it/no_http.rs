//! Without the HTTP probe, nothing is sent after a handshake (`--no-http-probe`).
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use std::net::{IpAddr, Ipv4Addr};
use std::sync::atomic::Ordering;
use std::thread;
use std::time::Duration;

use torvon_endpoint::{
    builtin_groups, parse_target, HandshakeProbe, Outcome, ProbeRequest, TargetOrigin,
};
use torvon_net::test_server::{start, Options};
use torvon_net::RustlsProbe;

#[test]
fn a_probe_sends_no_application_data() {
    let server = start(Options::default());
    let table = builtin_groups().expect("groups");
    let target = parse_target(
        &format!("localhost:{}", server.port),
        TargetOrigin::Argument(0),
    )
    .expect("a target");
    let outcome = RustlsProbe::new(&table).probe(&ProbeRequest {
        target: &target,
        address: IpAddr::V4(Ipv4Addr::LOCALHOST),
        groups: vec!["X25519".to_string()],
        allow_tls12: true,
        head_request: false,
        timeout: Duration::from_secs(5),
    });
    assert!(matches!(outcome, Outcome::Completed { .. }), "{outcome:?}");
    // The server counts when the connection closes, which the probe has already done.
    thread::sleep(Duration::from_millis(200));
    assert_eq!(server.application_bytes.load(Ordering::SeqCst), 0);
}
