//! What one scan learned about one target (data-model: `ProbeResult`).

use std::net::IpAddr;

use crate::certificate_info::CertificateInfo;
use crate::chain_path::ChainPath;
use crate::p256_ca::P256Ca;
use crate::public_trust::PublicTrust;
use crate::target::Target;
use crate::terminator::Terminator;
use crate::trust::TrustSource;

/// How the scan of one target ended (FR-019).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TargetStatus {
    /// The target answered and was measured.
    Ok,
    /// The name did not resolve or no route led to it.
    Unreachable,
    /// The connection was refused.
    Refused,
    /// The connection or the first answer timed out.
    Timeout,
    /// The connection came up but no usable TLS answer followed.
    TlsError,
    /// The target text could not be read, so nothing was probed.
    Invalid,
}

impl TargetStatus {
    /// The fixed word written in outputs.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Ok => "ok",
            Self::Unreachable => "unreachable",
            Self::Refused => "refused",
            Self::Timeout => "timeout",
            Self::TlsError => "tls-error",
            Self::Invalid => "invalid",
        }
    }

    /// Whether the target was measured. Any other status counts as not measured (`--strict`).
    pub const fn is_measured(self) -> bool {
        matches!(self, Self::Ok)
    }
}

/// What a server did when a group was offered and not accepted. Recorded, never guessed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Behaviour {
    /// A TLS alert came back.
    Alert,
    /// The server closed the connection without answering.
    Closed,
    /// The connection was reset.
    Reset,
    /// Nothing came back in time.
    Timeout,
    /// The server answered with a protocol version that was not offered.
    OlderVersion,
}

impl Behaviour {
    /// The fixed word written in outputs.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Alert => "alert",
            Self::Closed => "closed",
            Self::Reset => "reset",
            Self::Timeout => "timeout",
            Self::OlderVersion => "older-version",
        }
    }
}

/// What is known about one key exchange group on one target.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GroupAnswer {
    /// A handshake offering only this group completed with it.
    Accepted,
    /// The server did not accept it, in the way recorded.
    NotAccepted(Behaviour),
    /// This version of the tool does not test it; the sentence says why.
    NotMeasured(&'static str),
}

/// What is known about a protocol version, or about a check with a yes or no answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Acceptance {
    /// The server accepts it.
    Accepted,
    /// The server does not accept it.
    NotAccepted,
    /// This version of the tool does not test it; the sentence says why.
    NotMeasured(&'static str),
}

/// Why a chain did not validate. Fixed codes only: never text from the server or the verifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValidationFailure {
    /// A certificate of the chain is expired or not yet valid.
    Expired,
    /// The chain does not lead to a trusted root.
    UntrustedIssuer,
    /// The certificate does not name the host.
    NameMismatch,
    /// A signature of the chain is wrong.
    BadSignature,
    /// Any other reason.
    Other,
}

impl ValidationFailure {
    /// The fixed word written in outputs.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Expired => "expired",
            Self::UntrustedIssuer => "untrusted-issuer",
            Self::NameMismatch => "name-mismatch",
            Self::BadSignature => "bad-signature",
            Self::Other => "other",
        }
    }
}

/// The result of validating the chain against the trust store in use (FR-013).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChainValidation {
    /// The chain validates.
    Valid,
    /// The chain does not validate, for the reason given.
    Invalid(ValidationFailure),
    /// The verifier cannot check an algorithm of the chain; the sentence says which kind.
    NotVerifiable(&'static str),
    /// No chain was seen, so none was validated.
    NotRun,
}

impl ChainValidation {
    /// The fixed word written in outputs.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Valid => "valid",
            Self::Invalid(_) => "invalid",
            Self::NotVerifiable(_) => "not-verifiable",
            Self::NotRun => "not-run",
        }
    }

    /// Why the chain is invalid or could not be checked.
    pub const fn reason(self) -> Option<&'static str> {
        match self {
            Self::Invalid(failure) => Some(failure.as_str()),
            Self::NotVerifiable(reason) => Some(reason),
            Self::Valid | Self::NotRun => None,
        }
    }
}

/// The result of scanning one target.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProbeResult {
    /// The target that was scanned.
    pub target: Target,
    /// How the scan of the target ended.
    pub status: TargetStatus,
    /// The fixed sentence that goes with the status.
    pub reason: &'static str,
    /// The address that was probed, when the name resolved.
    pub address: Option<IpAddr>,
    /// The other addresses the name resolved to. They were not measured.
    pub other_addresses: Vec<IpAddr>,
    /// The answer for each probed group, in the order of the group table.
    pub groups: Vec<(String, GroupAnswer)>,
    /// The group a client offering the default groups of current browsers negotiated.
    pub default_negotiated: Option<String>,
    /// The answer for each protocol version, from TLS 1.0 to TLS 1.3.
    pub versions: Vec<(&'static str, Acceptance)>,
    /// Whether the server accepts TLS 1.2 RSA key transport.
    pub rsa_key_transport: Acceptance,
    /// The certificates the server sent, leaf first.
    pub chain: Vec<CertificateInfo>,
    /// The certificates reached from the leaf.
    pub chain_path: ChainPath,
    /// What the policies of the leaf indicate.
    pub public_trust: PublicTrust,
    /// Whether a CA key of the chain is on P-256.
    pub p256_ca: P256Ca,
    /// The response headers read as terminator evidence; never written to an output.
    pub response_headers: Vec<(String, String)>,
    /// What terminated the connection.
    pub terminator: Terminator,
    /// How the chain validated.
    pub validation: ChainValidation,
    /// Whether the server asked for a client certificate.
    pub client_auth_requested: bool,
    /// Where the roots the chain was checked against come from. No output records it.
    pub trust_source: TrustSource,
    /// The checks this version of the tool does not perform, by fixed name.
    pub not_measured: Vec<String>,
}

impl ProbeResult {
    /// A result that holds only the status: nothing was probed.
    pub fn without_probes(target: Target, status: TargetStatus, reason: &'static str) -> Self {
        Self {
            target,
            status,
            reason,
            address: None,
            other_addresses: Vec::new(),
            groups: Vec::new(),
            default_negotiated: None,
            versions: Vec::new(),
            rsa_key_transport: Acceptance::NotMeasured("not tested"),
            chain: Vec::new(),
            chain_path: ChainPath::default(),
            public_trust: PublicTrust::NotIndicated,
            p256_ca: P256Ca::default(),
            response_headers: Vec::new(),
            terminator: Terminator::Unknown,
            validation: ChainValidation::NotRun,
            client_auth_requested: false,
            trust_source: TrustSource::System,
            not_measured: Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::TargetStatus;

    #[test]
    fn only_ok_counts_as_measured() {
        for status in [
            TargetStatus::Unreachable,
            TargetStatus::Refused,
            TargetStatus::Timeout,
            TargetStatus::TlsError,
            TargetStatus::Invalid,
        ] {
            assert!(!status.is_measured(), "{status:?}");
        }
        assert!(TargetStatus::Ok.is_measured());
    }

    #[test]
    fn the_status_words_are_the_documented_ones() {
        let words: Vec<&str> = [
            TargetStatus::Ok,
            TargetStatus::Unreachable,
            TargetStatus::Refused,
            TargetStatus::Timeout,
            TargetStatus::TlsError,
            TargetStatus::Invalid,
        ]
        .iter()
        .map(|status| status.as_str())
        .collect();
        assert_eq!(
            words,
            [
                "ok",
                "unreachable",
                "refused",
                "timeout",
                "tls-error",
                "invalid"
            ]
        );
    }
}
