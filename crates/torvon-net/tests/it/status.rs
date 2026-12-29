//! How a target that cannot be measured is reported, and what a measured one costs.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use std::io::Write;
use std::net::{IpAddr, Ipv4Addr, TcpListener};
use std::thread;
use std::time::Duration;

use torvon_endpoint::{
    builtin_groups, parse_target, NoProbeProgress, Position, ProbeResult, Scanner, TargetOrigin,
    TargetStatus,
};
use torvon_net::test_server::{start, Options};
use torvon_net::RustlsProbe;

fn scan(port: u16) -> ProbeResult {
    scan_within(port, Duration::from_millis(400))
}

fn scan_within(port: u16, timeout: Duration) -> ProbeResult {
    let table = builtin_groups().expect("groups");
    let probe = RustlsProbe::new(&table);
    let scanner = Scanner {
        table: &table,
        probe: &probe,
        first_reply: &torvon_net::HandBuiltProbe,
        progress: &NoProbeProgress,
        timeout,
        http_probe: false,
        trust: torvon_endpoint::TrustSource::System,
    };
    let target =
        parse_target(&format!("127.0.0.1:{port}"), TargetOrigin::Argument(0)).expect("a target");
    let address = [IpAddr::V4(Ipv4Addr::LOCALHOST)];
    scanner.scan(target, &address, Position { index: 1, count: 1 })
}

/// A listener that does `answer` with every connection.
fn listener(answer: fn(std::net::TcpStream)) -> u16 {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).expect("bind");
    let port = listener.local_addr().expect("address").port();
    thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            thread::spawn(move || answer(stream));
        }
    });
    port
}

#[test]
fn a_closed_port_is_refused() {
    let closed = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).expect("bind");
    let port = closed.local_addr().expect("address").port();
    drop(closed);
    // Windows retries for about two seconds before it reports the refusal.
    let result = scan_within(port, Duration::from_secs(5));
    assert_eq!(result.status, TargetStatus::Refused);
}

#[test]
fn a_silent_server_is_a_timeout() {
    let port = listener(|stream| {
        thread::sleep(Duration::from_secs(10));
        drop(stream);
    });
    assert_eq!(scan(port).status, TargetStatus::Timeout);
}

#[test]
fn an_answer_that_is_not_tls_is_a_tls_error_without_the_server_text() {
    let port = listener(|mut stream| {
        let _ = stream.write_all(b"SSH-2.0-banner-from-server\r\n");
        thread::sleep(Duration::from_millis(500));
    });
    let result = scan(port);
    assert_eq!(result.status, TargetStatus::TlsError);
    assert!(!format!("{result:?}").contains("banner"));
}

#[test]
fn a_target_costs_at_most_thirteen_connections() {
    let server = start(Options::default());
    assert_eq!(scan(server.port).status, TargetStatus::Ok);
    let offers = server.offered.lock().expect("lock").len();
    assert!((1..=13).contains(&offers), "{offers}");
}
