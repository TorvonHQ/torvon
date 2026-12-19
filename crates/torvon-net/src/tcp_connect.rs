//! One TCP connection to one address, within a time limit.

use std::io;
use std::net::{SocketAddr, TcpStream};
use std::time::Duration;

use torvon_endpoint::ConnectFailure;

/// Connects to `address`. No other address is tried.
pub(crate) fn connect(address: SocketAddr, limit: Duration) -> Result<TcpStream, ConnectFailure> {
    TcpStream::connect_timeout(&address, limit).map_err(|error| match error.kind() {
        io::ErrorKind::ConnectionRefused => ConnectFailure::Refused,
        io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock => ConnectFailure::TimedOut,
        _ => ConnectFailure::Unreachable,
    })
}
