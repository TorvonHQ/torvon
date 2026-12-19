//! The port a probe of one target goes through. `torvon-net` implements it; this crate never
//! opens a socket.

use std::fmt;
use std::net::IpAddr;
use std::time::Duration;

use crate::probe_result::{Behaviour, ChainValidation};
use crate::target::Target;

/// The bytes of one certificate as the server sent it. They are read into metadata and dropped;
/// `Debug` shows the length only, so they cannot reach a log or a failure message by accident.
#[derive(Clone, PartialEq, Eq)]
pub struct CertificateBytes(Vec<u8>);

impl CertificateBytes {
    /// Wraps the certificate bytes.
    pub fn new(bytes: Vec<u8>) -> Self {
        Self(bytes)
    }

    /// The bytes, for the parser of certificate metadata and for nothing else.
    pub fn as_slice(&self) -> &[u8] {
        &self.0
    }
}

impl fmt::Debug for CertificateBytes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "CertificateBytes({} bytes)", self.0.len())
    }
}

/// The TLS versions a probe can report.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TlsVersion {
    /// TLS 1.0.
    Tls10,
    /// TLS 1.1.
    Tls11,
    /// TLS 1.2.
    Tls12,
    /// TLS 1.3.
    Tls13,
}

impl TlsVersion {
    /// The fixed name written in outputs.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Tls10 => "TLS 1.0",
            Self::Tls11 => "TLS 1.1",
            Self::Tls12 => "TLS 1.2",
            Self::Tls13 => "TLS 1.3",
        }
    }
}

/// One probe: which groups to offer, to which address, within which time.
#[derive(Debug, Clone)]
pub struct ProbeRequest<'a> {
    /// The target being scanned.
    pub target: &'a Target,
    /// The address to connect to.
    pub address: IpAddr,
    /// The names of the groups to offer, in order.
    pub groups: Vec<String>,
    /// Whether TLS 1.2 may be offered besides TLS 1.3.
    pub allow_tls12: bool,
    /// Whether to send one `HEAD /` after the handshake and read the response headers.
    pub head_request: bool,
    /// The limit for each connection step.
    pub timeout: Duration,
}

/// What a probe saw.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// The handshake completed.
    Completed {
        /// The group the handshake used.
        negotiated_group: String,
        /// The protocol version the handshake used.
        version: TlsVersion,
        /// The certificates the server sent, leaf first.
        chain: Vec<CertificateBytes>,
        /// How the chain validated.
        validation: ChainValidation,
        /// Whether the server asked for a client certificate.
        client_auth_requested: bool,
        /// The response headers of the `HEAD /`, names in lower case; empty when none was sent.
        response_headers: Vec<(String, String)>,
    },
    /// The server did not complete a handshake, in the way recorded.
    Refused(Behaviour),
    /// The connection could not be made at all.
    Failed(ConnectFailure),
    /// This version of the tool cannot run this probe; the sentence says why.
    NotRun(&'static str),
}

/// Why no connection was made.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectFailure {
    /// The connection was refused.
    Refused,
    /// There was no route, or the network said the host is unreachable.
    Unreachable,
    /// The connection or the first answer timed out.
    TimedOut,
    /// The server answered with bytes that are not TLS.
    NotTls,
}

/// Runs one probe against one address.
pub trait HandshakeProbe: Sync {
    /// Performs the probe and reports what it saw. It never fails the scan: every ending is an
    /// [`Outcome`].
    fn probe(&self, request: &ProbeRequest<'_>) -> Outcome;
}

#[cfg(test)]
mod tests {
    use super::CertificateBytes;

    #[test]
    fn the_debug_form_of_certificate_bytes_shows_only_the_length() {
        let bytes = CertificateBytes::new(vec![0x30, 0x82, 0x01, 0x0a]);
        let shown = format!("{bytes:?}");
        assert_eq!(shown, "CertificateBytes(4 bytes)");
        assert!(!shown.contains("30") && !shown.contains("82"));
    }
}
