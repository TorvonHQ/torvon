//! Probe helpers over the crate's test server.
#![allow(clippy::expect_used)] // test support fails loudly when setup fails
#![allow(dead_code, unused_imports)] // each test file uses a different part

use std::net::{IpAddr, Ipv4Addr};
use std::time::Duration;

use torvon_endpoint::{
    builtin_groups, parse_target, HandshakeProbe, Outcome, ProbeRequest, Target, TargetOrigin,
};
use torvon_net::RustlsProbe;

pub use torvon_net::test_server::{start, ClientAuth, Options, Server};

pub fn localhost() -> IpAddr {
    IpAddr::V4(Ipv4Addr::LOCALHOST)
}

pub fn target(port: u16) -> Target {
    parse_target(&format!("127.0.0.1:{port}"), TargetOrigin::Argument(0)).expect("a target")
}

/// Probes the server on `port` with an offer of `groups`.
pub fn probe(port: u16, groups: &[&str], allow_tls12: bool) -> Outcome {
    let table = builtin_groups().expect("groups");
    let target = target(port);
    RustlsProbe::new(&table).probe(&ProbeRequest {
        target: &target,
        address: localhost(),
        groups: groups.iter().map(|g| (*g).to_string()).collect(),
        allow_tls12,
        head_request: false,
        timeout: Duration::from_secs(3),
    })
}
