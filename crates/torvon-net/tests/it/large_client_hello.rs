//! The probe says how a server did not answer: reset, alert, close or silence (FR-027).
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use crate::server;

use std::io::{Read, Write};
use std::net::{Ipv4Addr, TcpListener};
use std::thread;
use std::time::Duration;

use rustls::crypto::aws_lc_rs::kx_group;
use server::{probe, start, Options};
use torvon_endpoint::{Behaviour, ConnectFailure, Outcome};

/// A listener that reads one `ClientHello`, sends `reply` and then waits `hold` before closing.
fn scripted(reply: &'static [u8], hold: Duration) -> u16 {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).expect("bind");
    let port = listener.local_addr().expect("address").port();
    thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let mut hello = [0u8; 4096];
            let _ = stream.read(&mut hello);
            let _ = stream.write_all(reply);
            thread::sleep(hold);
        }
    });
    port
}

#[test]
fn a_reset_of_the_large_offer_beside_a_working_small_one_is_told_apart() {
    let server = start(Options {
        groups: vec![kx_group::X25519MLKEM768, kx_group::X25519],
        drop_large_hello: true,
        ..Options::default()
    });
    assert_eq!(
        probe(server.port, &["X25519MLKEM768"], false),
        Outcome::Refused(Behaviour::Reset)
    );
    assert!(matches!(
        probe(server.port, &["X25519"], true),
        Outcome::Completed { .. }
    ));
}

#[test]
fn an_alert_a_close_and_bytes_that_are_not_tls_are_different_answers() {
    // A fatal handshake_failure alert.
    let alert = scripted(&[21, 3, 3, 0, 2, 2, 40], Duration::from_millis(200));
    assert_eq!(
        probe(alert, &["X25519"], true),
        Outcome::Refused(Behaviour::Alert)
    );
    let closed = scripted(&[], Duration::ZERO);
    assert_eq!(
        probe(closed, &["X25519"], true),
        Outcome::Refused(Behaviour::Closed)
    );
    let http = scripted(
        b"HTTP/1.1 400 Bad Request\r\n\r\n",
        Duration::from_millis(200),
    );
    assert_eq!(
        probe(http, &["X25519"], true),
        Outcome::Failed(ConnectFailure::NotTls)
    );
}

#[test]
fn silence_is_a_timeout_and_a_closed_port_is_a_refusal() {
    let silent = scripted(&[], Duration::from_secs(10));
    assert_eq!(
        probe(silent, &["X25519"], true),
        Outcome::Refused(Behaviour::Timeout)
    );
    let unused = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).expect("bind");
    let port = unused.local_addr().expect("address").port();
    drop(unused);
    assert_eq!(
        probe(port, &["X25519"], true),
        Outcome::Failed(ConnectFailure::Refused)
    );
}
