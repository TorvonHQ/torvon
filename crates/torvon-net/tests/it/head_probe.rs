//! One `HEAD /` over the established connection; only the status line and headers are read
//! (FR-006, US3 scenario 3).
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use crate::server;

use std::sync::atomic::Ordering;
use std::thread;
use std::time::Duration;

use server::{localhost, start, Options};
use torvon_endpoint::{
    builtin_groups, parse_target, HandshakeProbe, Outcome, ProbeRequest, TargetOrigin,
};
use torvon_net::test_server::Server;
use torvon_net::RustlsProbe;

fn answering(response: &str) -> Server {
    start(Options {
        http_response: Some(response.to_string()),
        ..Options::default()
    })
}

/// The headers one probe of `server` reads.
fn headers(server: &Server, head_request: bool) -> Vec<(String, String)> {
    let table = builtin_groups().expect("groups");
    let target = parse_target(
        &format!("localhost:{}", server.port),
        TargetOrigin::Argument(0),
    )
    .expect("a target");
    let outcome = RustlsProbe::new(&table).probe(&ProbeRequest {
        target: &target,
        address: localhost(),
        groups: vec!["X25519".to_string()],
        allow_tls12: true,
        head_request,
        timeout: Duration::from_secs(2),
    });
    let Outcome::Completed {
        response_headers, ..
    } = outcome
    else {
        unreachable!("the handshake completes: {outcome:?}");
    };
    response_headers
}

#[test]
fn one_head_request_is_sent_and_the_headers_are_read() {
    let server =
        answering("HTTP/1.1 200 OK\r\nCF-Ray: abc\r\nServer:  x\u{1b}[31m \r\n\r\nbody: no\r\n");
    let read = headers(&server, true);
    assert_eq!(
        read,
        [
            ("cf-ray".to_string(), "abc".to_string()),
            ("server".to_string(), "x?[31m".to_string())
        ]
    );
    thread::sleep(Duration::from_millis(200));
    let request = String::from_utf8(server.request.lock().expect("lock").clone()).expect("text");
    let expected = format!("HEAD / HTTP/1.1\r\nHost: localhost:{}\r\n", server.port);
    assert!(request.starts_with(&expected), "{request}");
    assert_eq!(request.matches("HEAD ").count(), 1);
}

#[test]
fn a_redirect_is_not_followed() {
    let server = answering("HTTP/1.1 301 Moved\r\nLocation: https://other.example/\r\n\r\n");
    assert_eq!(headers(&server, true).len(), 1);
    assert_eq!(server.offered.lock().expect("lock").len(), 1);
}

#[test]
fn nothing_past_sixteen_kilobytes_is_read() {
    let long = "a".repeat(20_000);
    let server = answering(&format!(
        "HTTP/1.1 200 OK\r\nfirst: 1\r\nbig: {long}\r\nlast: 2\r\n\r\n"
    ));
    assert_eq!(
        headers(&server, true),
        [("first".to_string(), "1".to_string())]
    );
}

#[test]
fn a_server_that_never_answers_gives_no_headers() {
    let server = start(Options::default());
    assert!(headers(&server, true).is_empty());
}

#[test]
fn without_the_flag_nothing_is_sent() {
    let server = answering("HTTP/1.1 200 OK\r\n\r\n");
    assert!(headers(&server, false).is_empty());
    thread::sleep(Duration::from_millis(200));
    assert_eq!(server.application_bytes.load(Ordering::SeqCst), 0);
}
