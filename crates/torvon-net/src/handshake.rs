//! Drives one handshake over one connection, with a limit on the whole exchange, and names how
//! it failed.

use std::io::{self, Read, Write};
use std::net::TcpStream;
use std::time::{Duration, Instant};

use rustls::ClientConnection;
use torvon_endpoint::{Behaviour, ConnectFailure, Outcome};

/// Exchanges handshake messages until the handshake is over or `limit` has passed. The error is
/// the outcome of the probe.
pub(crate) fn drive(
    connection: &mut ClientConnection,
    stream: &mut TcpStream,
    limit: Duration,
) -> Result<(), Outcome> {
    let deadline = Instant::now() + limit;
    while connection.is_handshaking() {
        let left = deadline
            .checked_duration_since(Instant::now())
            .filter(|left| !left.is_zero())
            .ok_or(Outcome::Refused(Behaviour::Timeout))?;
        stream
            .set_read_timeout(Some(left))
            .map_err(|e| io_outcome(&e))?;
        stream
            .set_write_timeout(Some(left))
            .map_err(|e| io_outcome(&e))?;
        if connection.wants_write() {
            connection.write_tls(stream).map_err(|e| io_outcome(&e))?;
        } else {
            receive(connection, stream)?;
        }
    }
    flush(connection, stream);
    Ok(())
}

fn receive(
    connection: &mut ClientConnection,
    stream: &mut (impl Read + Write),
) -> Result<(), Outcome> {
    if connection.read_tls(stream).map_err(|e| io_outcome(&e))? == 0 {
        return Err(Outcome::Refused(Behaviour::Closed));
    }
    if let Err(error) = connection.process_new_packets() {
        flush(connection, stream);
        return Err(tls_outcome(&error));
    }
    Ok(())
}

/// Sends what is waiting. The answer is already known, so a failure here changes nothing.
pub(crate) fn flush(connection: &mut ClientConnection, stream: &mut impl Write) {
    while connection.wants_write() {
        if connection.write_tls(stream).is_err() {
            return;
        }
    }
}

fn io_outcome(error: &io::Error) -> Outcome {
    let behaviour = match error.kind() {
        io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut => Behaviour::Timeout,
        io::ErrorKind::UnexpectedEof => Behaviour::Closed,
        _ => Behaviour::Reset,
    };
    Outcome::Refused(behaviour)
}

fn tls_outcome(error: &rustls::Error) -> Outcome {
    match error {
        rustls::Error::AlertReceived(_) => Outcome::Refused(Behaviour::Alert),
        rustls::Error::PeerIncompatible(_) => Outcome::Refused(Behaviour::OlderVersion),
        rustls::Error::InvalidMessage(_) => Outcome::Failed(ConnectFailure::NotTls),
        // The server answered with something this client cannot use: nothing is concluded.
        _ => Outcome::NotRun("the server's answer could not be used"),
    }
}
