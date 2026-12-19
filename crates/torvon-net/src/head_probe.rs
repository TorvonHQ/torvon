//! One `HEAD /` over a connection whose handshake is done, to read response headers as
//! evidence of the terminator (FR-006). The body is not read and nothing is followed.

use std::io::{ErrorKind, Read, Write};
use std::net::TcpStream;
use std::time::{Duration, Instant};

use rustls::ClientConnection;
use torvon_endpoint::sanitise;

use crate::handshake::flush;

/// The most bytes of a response that are read.
const MAX_HEAD_BYTES: usize = 16 * 1024;
const END: &[u8] = b"\r\n\r\n";

/// The headers answered to one `HEAD /`, names in lower case. Empty when nothing usable came.
pub(crate) fn response_headers(
    connection: &mut ClientConnection,
    stream: &mut TcpStream,
    host: &str,
    limit: Duration,
) -> Vec<(String, String)> {
    let request = format!(
        "HEAD / HTTP/1.1\r\nHost: {host}\r\nUser-Agent: torvon\r\nConnection: close\r\n\r\n"
    );
    if connection.writer().write_all(request.as_bytes()).is_err() {
        return Vec::new();
    }
    flush(connection, stream);
    parse(&read_head(connection, stream, limit))
}

/// Reads until the blank line, the byte limit, the time limit or the end of the connection.
fn read_head(
    connection: &mut ClientConnection,
    stream: &mut TcpStream,
    limit: Duration,
) -> Vec<u8> {
    let deadline = Instant::now() + limit;
    let mut head = Vec::new();
    while head.len() < MAX_HEAD_BYTES && !head.windows(END.len()).any(|w| w == END) {
        let mut chunk = [0u8; 1024];
        match connection.reader().read(&mut chunk) {
            Ok(0) => break,
            Ok(read) => head.extend_from_slice(&chunk[..read]),
            Err(error) if error.kind() == ErrorKind::WouldBlock => {
                if !receive(connection, stream, deadline) {
                    break;
                }
            }
            Err(_) => break,
        }
    }
    head.truncate(MAX_HEAD_BYTES);
    head
}

/// Takes in more of the connection; `false` when there is nothing more to wait for.
fn receive(connection: &mut ClientConnection, stream: &mut TcpStream, deadline: Instant) -> bool {
    let left = deadline.saturating_duration_since(Instant::now());
    if left.is_zero() || stream.set_read_timeout(Some(left)).is_err() {
        return false;
    }
    matches!(connection.read_tls(stream), Ok(1..)) && connection.process_new_packets().is_ok()
}

/// The header lines that arrived whole, after the status line.
fn parse(head: &[u8]) -> Vec<(String, String)> {
    let text = String::from_utf8_lossy(head);
    if !text.starts_with("HTTP/") {
        return Vec::new();
    }
    let block = text.split_once("\r\n\r\n").map_or_else(
        // Cut off: the last line may be part of one.
        || text.rsplit_once("\r\n").map_or("", |(whole, _)| whole),
        |(block, _)| block,
    );
    block
        .split("\r\n")
        .skip(1)
        .filter_map(|line| line.split_once(':'))
        .map(|(name, value)| {
            let name = sanitise(&name.trim().to_ascii_lowercase());
            (name, sanitise(value.trim()))
        })
        .collect()
}
