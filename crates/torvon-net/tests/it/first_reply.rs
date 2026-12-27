//! The first answer to a hand-built `ClientHello` (research R1a): old protocol versions and RSA
//! key transport. No handshake is completed.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use crate::server;

use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use server::{localhost, probe, start, target, Options};
use torvon_endpoint::{
    Acceptance, Behaviour, Ended, FirstReplyProbe, LegacyOffer, LegacyReply, LegacyRequest, Outcome,
};
use torvon_net::test_server::TLS12_ONLY;
use torvon_net::HandBuiltProbe;

#[derive(Clone)]
enum Then {
    Close,
    Silence,
}

/// Reads one `ClientHello`, answers `reply`, and hands the hello back.
fn scripted(reply: Vec<u8>, then: Then) -> (u16, mpsc::Receiver<Vec<u8>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = listener.local_addr().expect("address").port();
    let (send, receive) = mpsc::channel();
    thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let mut header = [0u8; 5];
            if stream.read_exact(&mut header).is_err() {
                continue;
            }
            let mut hello = vec![0; usize::from(u16::from_be_bytes([header[3], header[4]]))];
            let _ = stream.read_exact(&mut hello);
            let _ = send.send(hello);
            let _ = stream.write_all(&reply);
            if matches!(then, Then::Silence) {
                thread::sleep(Duration::from_secs(2));
            }
        }
    });
    (port, receive)
}

fn record(kind: u8, payload: &[u8]) -> Vec<u8> {
    let length = u16::try_from(payload.len()).expect("short").to_be_bytes();
    [&[kind, 3, 3, length[0], length[1]], payload].concat()
}

/// A `ServerHello` choosing `version` and `suite`.
fn server_hello(version: u16, suite: u16) -> Vec<u8> {
    let mut body = version.to_be_bytes().to_vec();
    body.extend([7; 32]);
    body.push(0);
    body.extend(suite.to_be_bytes());
    body.push(0);
    let length = u8::try_from(body.len()).expect("short");
    record(22, &[&[2, 0, 0, length][..], &body].concat())
}

fn ask(port: u16, offer: LegacyOffer) -> Acceptance {
    reply(port, offer).answer
}

fn reply(port: u16, offer: LegacyOffer) -> LegacyReply {
    let target = target(port);
    HandBuiltProbe.first_reply(&LegacyRequest {
        target: &target,
        address: localhost(),
        offer,
        timeout: Duration::from_millis(800),
    })
}

#[test]
fn a_server_hello_in_the_offered_version_accepts_it() {
    for (offer, version) in [
        (LegacyOffer::Tls10, 0x0301),
        (LegacyOffer::Tls11, 0x0302),
        (LegacyOffer::Tls12, 0x0303),
    ] {
        let (port, _) = scripted(server_hello(version, 0xC013), Then::Close);
        assert_eq!(ask(port, offer), Acceptance::Accepted, "{offer:?}");
    }
}

#[test]
fn a_server_hello_in_another_version_does_not() {
    let (port, _) = scripted(server_hello(0x0301, 0xC013), Then::Close);
    assert_eq!(ask(port, LegacyOffer::Tls12), Acceptance::NotAccepted);
}

#[test]
fn rsa_key_transport_is_offered_alone_and_read_from_the_chosen_suite() {
    let (port, hello) = scripted(server_hello(0x0303, 0x002F), Then::Close);
    assert_eq!(
        ask(port, LegacyOffer::RsaKeyTransport),
        Acceptance::Accepted
    );
    let hello = hello.recv_timeout(Duration::from_secs(2)).expect("a hello");
    // Handshake header, version, random, empty session id, then the suites.
    let at = 4 + 2 + 32 + 1;
    let length = usize::from(u16::from_be_bytes([hello[at], hello[at + 1]]));
    let (pairs, _) = hello[at + 2..at + 2 + length].as_chunks::<2>();
    let suites: Vec<u16> = pairs.iter().map(|p| u16::from_be_bytes(*p)).collect();
    assert_eq!(
        suites,
        [0x009C, 0x009D, 0x002F, 0x0035, 0x003C, 0x003D, 0x000A]
    );
}

#[test]
fn a_fatal_alert_and_a_close_are_refusals() {
    let (alert, _) = scripted(record(21, &[2, 40]), Then::Close);
    let (close, _) = scripted(Vec::new(), Then::Close);
    for port in [alert, close] {
        assert_eq!(ask(port, LegacyOffer::Tls10), Acceptance::NotAccepted);
    }
}

#[test]
fn a_warning_alert_is_passed_over() {
    let reply = [record(21, &[1, 112]), server_hello(0x0301, 0xC013)].concat();
    let (port, _) = scripted(reply, Then::Close);
    assert_eq!(ask(port, LegacyOffer::Tls10), Acceptance::Accepted);
}

#[test]
fn silence_and_bytes_that_are_not_tls_decide_nothing() {
    let (silent, _) = scripted(Vec::new(), Then::Silence);
    let (text, _) = scripted(b"HTTP/1.1 400 Bad Request\r\n\r\n".to_vec(), Then::Close);
    for port in [silent, text] {
        let answer = ask(port, LegacyOffer::Tls11);
        assert!(matches!(answer, Acceptance::NotMeasured(_)), "{answer:?}");
    }
}

#[test]
fn a_real_tls_stack_understands_the_hand_built_hello() {
    let server = start(Options {
        versions: TLS12_ONLY,
        ..Options::default()
    });
    assert_eq!(ask(server.port, LegacyOffer::Tls12), Acceptance::Accepted);
    assert_eq!(
        ask(server.port, LegacyOffer::Tls11),
        Acceptance::NotAccepted
    );
    assert_eq!(
        ask(server.port, LegacyOffer::RsaKeyTransport),
        Acceptance::NotAccepted
    );
}

#[test]
fn a_server_that_answers_an_older_version_refuses_the_group() {
    let (port, _) = scripted(server_hello(0x0301, 0xC013), Then::Close);
    assert_eq!(
        probe(port, &["X25519"], true),
        Outcome::Refused(Behaviour::OlderVersion)
    );
}

#[test]
fn how_an_offer_ended_is_told_apart() {
    let (alert, _) = scripted(record(21, &[2, 40]), Then::Close);
    let (close, _) = scripted(Vec::new(), Then::Close);
    let (silent, _) = scripted(Vec::new(), Then::Silence);
    for (port, behaviour) in [
        (alert, Behaviour::Alert),
        (close, Behaviour::Closed),
        (silent, Behaviour::Timeout),
    ] {
        let ended = reply(port, LegacyOffer::Tls10).ended;
        assert_eq!(ended, Some(Ended::Server(behaviour)), "{behaviour:?}");
    }
    let (other, _) = scripted(server_hello(0x0301, 0xC013), Then::Close);
    assert_eq!(reply(other, LegacyOffer::Tls12).ended, None);
}
