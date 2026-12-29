//! Each group probe is answered `Accepted` only for the group the server allows (FR-007), and
//! offers that group alone.
#![allow(clippy::expect_used, clippy::panic)] // integration tests fail loudly

use crate::server;

use std::time::Duration;

use rustls::crypto::aws_lc_rs::kx_group;
use server::{localhost, probe, start, target, ClientAuth, Options, Server};
use torvon_endpoint::{
    builtin_groups, GroupAnswer, NoProbeProgress, Outcome, Position, ProbeResult, Scanner,
    TargetStatus,
};
use torvon_net::RustlsProbe;

static TLS12: &[&rustls::SupportedProtocolVersion] = &[&rustls::version::TLS12];
static TLS13: &[&rustls::SupportedProtocolVersion] = &[&rustls::version::TLS13];

fn scan(server: &Server) -> ProbeResult {
    let table = builtin_groups().expect("groups");
    let probe = RustlsProbe::new(&table);
    let scanner = Scanner {
        table: &table,
        probe: &probe,
        first_reply: &torvon_net::HandBuiltProbe,
        progress: &NoProbeProgress,
        timeout: Duration::from_secs(3),
        http_probe: false,
        trust: torvon_endpoint::TrustSource::System,
    };
    scanner.scan(
        target(server.port),
        &[localhost()],
        Position { index: 1, count: 1 },
    )
}

fn accepted(result: &ProbeResult) -> Vec<&str> {
    result
        .groups
        .iter()
        .filter(|(_, answer)| *answer == GroupAnswer::Accepted)
        .map(|(name, _)| name.as_str())
        .collect()
}

#[test]
fn a_server_with_one_group_accepts_only_that_group() {
    let cases = [
        ("X25519MLKEM768", kx_group::X25519MLKEM768),
        ("SecP256r1MLKEM768", kx_group::SECP256R1MLKEM768),
        ("SecP384r1MLKEM1024", kx_group::SECP384R1MLKEM1024),
        ("MLKEM768", kx_group::MLKEM768),
        ("MLKEM1024", kx_group::MLKEM1024),
        ("X25519", kx_group::X25519),
        ("secp256r1", kx_group::SECP256R1),
        ("secp384r1", kx_group::SECP384R1),
    ];
    for (name, group) in cases {
        let server = start(Options {
            groups: vec![group],
            ..Options::default()
        });
        let result = scan(&server);
        assert_eq!(result.status, TargetStatus::Ok, "{name}");
        assert_eq!(accepted(&result), [name]);
        let offered = server.offered.lock().expect("lock");
        assert!(
            offered[..8].iter().all(|groups| groups.len() == 1),
            "{name}"
        );
    }
}

#[test]
fn a_tls_1_2_server_accepts_no_ml_kem_group() {
    let server = start(Options {
        groups: vec![kx_group::X25519],
        versions: TLS12,
        ..Options::default()
    });
    let result = scan(&server);
    assert_eq!(accepted(&result), ["X25519"]);
}

#[test]
fn a_request_for_a_client_certificate_is_recorded_and_does_not_hide_the_group() {
    for client_auth in [ClientAuth::Optional, ClientAuth::Required] {
        for versions in [TLS13, TLS12] {
            let server = start(Options {
                versions,
                client_auth,
                ..Options::default()
            });
            let outcome = probe(server.port, &["X25519"], true);
            let Outcome::Completed {
                negotiated_group,
                chain,
                client_auth_requested,
                ..
            } = outcome
            else {
                panic!("not completed: {outcome:?}");
            };
            assert_eq!(negotiated_group, "X25519");
            assert_eq!(chain.len(), 1);
            assert!(client_auth_requested);
        }
    }
}
