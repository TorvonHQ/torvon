//! What the first answer says. At most three records are read.

use std::io::{ErrorKind, Read};
use std::net::TcpStream;
use std::time::{Duration, Instant};

use torvon_endpoint::{Acceptance, Behaviour, Ended, LegacyOffer, LegacyReply};

use super::client_hello::{suites, version};

const MAX_RECORDS: usize = 3;
const MAX_RECORD: usize = 16_384;
const NO_ANSWER: &str = "the offer was not answered";
const NOT_TLS: &str = "the answer could not be used";
const ALERT: u8 = 21;
const HANDSHAKE: u8 = 22;

/// Reads until the answer is known, within `limit`.
pub(super) fn read(stream: &mut TcpStream, offer: LegacyOffer, limit: Duration) -> LegacyReply {
    let deadline = Instant::now() + limit;
    let mut handshake = Vec::new();
    for _ in 0..MAX_RECORDS {
        let (kind, payload) = match record(stream, deadline) {
            Ok(record) => record,
            Err(reply) => return reply,
        };
        match (kind, payload.first()) {
            // A warning, such as an unknown server name: the answer is still to come.
            (ALERT, Some(1)) => {}
            (ALERT, _) => return ended(Acceptance::NotAccepted, Behaviour::Alert),
            (HANDSHAKE, _) => {
                handshake.extend(payload);
                if let Some(answer) = server_hello(&handshake, offer) {
                    return answer.into();
                }
            }
            _ => break,
        }
    }
    Acceptance::NotMeasured(NOT_TLS).into()
}

fn ended(answer: Acceptance, behaviour: Behaviour) -> LegacyReply {
    LegacyReply {
        answer,
        ended: Some(Ended::Server(behaviour)),
    }
}

/// One record: its type and payload. The error is the answer when no record came.
fn record(stream: &mut TcpStream, deadline: Instant) -> Result<(u8, Vec<u8>), LegacyReply> {
    let mut header = [0u8; 5];
    fill(stream, &mut header, deadline)?;
    let length = usize::from(u16::from_be_bytes([header[3], header[4]]));
    if header[1] != 3 || length > MAX_RECORD {
        return Err(Acceptance::NotMeasured(NOT_TLS).into());
    }
    let mut payload = vec![0; length];
    fill(stream, &mut payload, deadline)?;
    Ok((header[0], payload))
}

/// Fills `buffer`. A clean close is a refusal; a reset or silence decides nothing.
fn fill(stream: &mut TcpStream, buffer: &mut [u8], deadline: Instant) -> Result<(), LegacyReply> {
    let mut filled = 0;
    while filled < buffer.len() {
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() || stream.set_read_timeout(Some(left)).is_err() {
            return Err(unanswered(ErrorKind::TimedOut));
        }
        match stream.read(&mut buffer[filled..]) {
            Ok(0) => return Err(ended(Acceptance::NotAccepted, Behaviour::Closed)),
            Ok(read) => filled += read,
            Err(error) if error.kind() == ErrorKind::Interrupted => {}
            Err(error) => return Err(unanswered(error.kind())),
        }
    }
    Ok(())
}

/// A reset or silence decides nothing about the offer.
fn unanswered(kind: ErrorKind) -> LegacyReply {
    let behaviour = match kind {
        ErrorKind::ConnectionReset | ErrorKind::ConnectionAborted => Behaviour::Reset,
        _ => Behaviour::Timeout,
    };
    ended(Acceptance::NotMeasured(NO_ANSWER), behaviour)
}

/// The verdict of a whole `ServerHello`; `None` while more of it is to come.
fn server_hello(handshake: &[u8], offer: LegacyOffer) -> Option<Acceptance> {
    let (&kind, rest) = handshake.split_first()?;
    let length = rest.get(..3)?;
    let length = usize::from(length[1]) << 8 | usize::from(length[2]);
    let body = rest.get(3..3 + length)?;
    if kind != 2 {
        return Some(Acceptance::NotMeasured(NOT_TLS));
    }
    let chosen = || {
        let chosen_version = u16::from_be_bytes([*body.first()?, *body.get(1)?]);
        let session = usize::from(*body.get(34)?);
        let suite = body.get(35 + session..37 + session)?;
        Some((chosen_version, u16::from_be_bytes([suite[0], suite[1]])))
    };
    let Some((chosen_version, suite)) = chosen() else {
        return Some(Acceptance::NotMeasured(NOT_TLS));
    };
    // RSA key transport counts in whichever version the server takes it.
    let version_fits = match offer {
        LegacyOffer::RsaKeyTransport => (0x0301..=version(offer)).contains(&chosen_version),
        _ => chosen_version == version(offer),
    };
    Some(if version_fits && suites(offer).contains(&suite) {
        Acceptance::Accepted
    } else {
        Acceptance::NotAccepted
    })
}
