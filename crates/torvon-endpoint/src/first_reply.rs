//! The port for checks decided by a server's first answer, without completing a handshake
//! (research R1a). `torvon-net` implements it.

use std::net::IpAddr;
use std::time::Duration;

use crate::probe::ConnectFailure;
use crate::probe_result::{Acceptance, Behaviour};
use crate::target::Target;

/// What is offered to see whether the server takes it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LegacyOffer {
    /// TLS 1.0.
    Tls10,
    /// TLS 1.1.
    Tls11,
    /// TLS 1.2.
    Tls12,
    /// TLS 1.2 or lower with RSA key transport suites only.
    RsaKeyTransport,
}

impl LegacyOffer {
    /// Every offer, in probe order.
    pub const ALL: [Self; 4] = [Self::Tls10, Self::Tls11, Self::Tls12, Self::RsaKeyTransport];

    /// The fixed name of the check, as written in outputs.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Tls10 => "TLS 1.0",
            Self::Tls11 => "TLS 1.1",
            Self::Tls12 => "TLS 1.2",
            Self::RsaKeyTransport => "TLS 1.2 RSA key transport",
        }
    }
}

/// One offer to one address, within a time limit.
#[derive(Debug, Clone, Copy)]
pub struct LegacyRequest<'a> {
    /// The target being scanned.
    pub target: &'a Target,
    /// The address to connect to.
    pub address: IpAddr,
    /// What is offered.
    pub offer: LegacyOffer,
    /// The limit for each connection step.
    pub timeout: Duration,
}

/// How an offer that was not taken ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ended {
    /// What the server or the path did.
    Server(Behaviour),
    /// The connection was not made.
    NotConnected(ConnectFailure),
}

/// What an offer came to, and how it ended when that is known.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LegacyReply {
    /// Whether the server takes the offer.
    pub answer: Acceptance,
    /// How it ended; `None` for an accepted offer and for an answer that says nothing more.
    pub ended: Option<Ended>,
}

impl From<Acceptance> for LegacyReply {
    fn from(answer: Acceptance) -> Self {
        Self {
            answer,
            ended: None,
        }
    }
}

/// Sends one `ClientHello` and reads the first answer.
pub trait FirstReplyProbe: Sync {
    /// Whether the server takes the offer. A dropped or unanswered offer decides nothing.
    fn first_reply(&self, request: &LegacyRequest<'_>) -> LegacyReply;
}
