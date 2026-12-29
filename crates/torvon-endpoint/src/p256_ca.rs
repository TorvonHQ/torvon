//! Whether a CA key of the chain is on P-256 (FR-004, FR-005). A CA key is that of a sent CA
//! certificate, or that of a signer that was not sent, read from the signature it made.

use crate::certificate_info::CertificateInfo;
use crate::chain_path::{ChainPath, ChainStep};
use crate::public_trust::PublicTrust;

/// Where a P-256 CA key was found.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum P256Result {
    /// The key of the CA that signed the leaf.
    Issuer,
    /// A CA key above the issuer.
    UpperCa,
    /// No CA key seen is on P-256.
    NotFound,
    /// The keys that would decide could not be read.
    #[default]
    NotMeasured,
}

impl P256Result {
    /// The fixed word written in outputs.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Issuer => "issuer",
            Self::UpperCa => "upper-ca",
            Self::NotFound => "not-found",
            Self::NotMeasured => "not-measured",
        }
    }
}

/// What a P-256 result rests on. The stronger one is listed first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum P256Evidence {
    /// The key in a certificate that was sent.
    Certificate,
    /// The signature algorithm, for a signer that was not sent.
    SignatureAlgorithm,
}

impl P256Evidence {
    /// The fixed word written in outputs.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Certificate => "certificate",
            Self::SignatureAlgorithm => "signature-algorithm",
        }
    }
}

/// The P-256 result of one chain.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct P256Ca {
    /// Where a P-256 key was found, if anywhere.
    pub result: P256Result,
    /// Set with `issuer` and `upper-ca` only.
    pub evidence: Option<P256Evidence>,
}

#[derive(Clone, Copy, PartialEq)]
enum KeyState {
    P256(P256Evidence),
    Other,
    Unknown,
}

struct CaKey {
    issuer: bool,
    sent: bool,
    state: KeyState,
}

fn sent_state(certificate: &CertificateInfo) -> KeyState {
    if certificate.key_algorithm != "ecdsa" {
        return KeyState::Other;
    }
    match certificate.curve.as_deref() {
        Some("P-256") => KeyState::P256(P256Evidence::Certificate),
        Some(_) => KeyState::Other,
        None => KeyState::Unknown,
    }
}

/// What the signature says about a signer that was not sent. An ECDSA digest tells the curve
/// only where public CAs must pair them.
fn unsent_state(signature: &str, trust: PublicTrust) -> KeyState {
    if signature.starts_with("rsa-") {
        return KeyState::Other;
    }
    match (trust, signature) {
        (PublicTrust::Indicated, "ecdsa-with-sha256") => {
            KeyState::P256(P256Evidence::SignatureAlgorithm)
        }
        (PublicTrust::Indicated, "ecdsa-with-sha384" | "ecdsa-with-sha512") => KeyState::Other,
        _ => KeyState::Unknown,
    }
}

/// The CA keys that one certificate of the path brings: its own, and its missing signer's.
fn keys_of(step: &ChainStep, certificate: &CertificateInfo, trust: PublicTrust) -> Vec<CaKey> {
    let own = (step.position != 0).then(|| CaKey {
        issuer: step.signs_leaf,
        sent: true,
        state: sent_state(certificate),
    });
    let missing = (!step.self_issued && !step.signer_sent).then(|| CaKey {
        issuer: step.position == 0,
        sent: false,
        state: unsent_state(&certificate.signature_algorithm, trust),
    });
    own.into_iter().chain(missing).collect()
}

/// The strongest evidence of a P-256 key among the issuer keys, or among the others.
fn evidence_of(keys: &[CaKey], issuer: bool) -> Option<P256Evidence> {
    keys.iter()
        .filter(|key| key.issuer == issuer)
        .filter_map(|key| match key.state {
            KeyState::P256(evidence) => Some(evidence),
            _ => None,
        })
        .min()
}

/// The position of the sent certificate that signs the leaf; the P-256 one, when there are
/// several.
pub fn issuer_position(path: &ChainPath, chain: &[CertificateInfo]) -> Option<usize> {
    let signers: Vec<&CertificateInfo> = path
        .steps
        .iter()
        .filter(|step| step.signs_leaf)
        .filter_map(|step| chain.get(step.position))
        .collect();
    let on_p256 =
        |c: &&&CertificateInfo| sent_state(c) == KeyState::P256(P256Evidence::Certificate);
    let chosen = signers.iter().find(on_p256).or_else(|| signers.first());
    chosen.map(|certificate| certificate.position)
}

/// Folds the CA keys of the path into one result.
pub fn p256_ca(path: &ChainPath, chain: &[CertificateInfo], trust: PublicTrust) -> P256Ca {
    if path.steps.is_empty() {
        return P256Ca::default();
    }
    let keys: Vec<CaKey> = path
        .steps
        .iter()
        .filter_map(|step| Some((step, chain.get(step.position)?)))
        .flat_map(|(step, certificate)| keys_of(step, certificate, trust))
        .collect();
    let found = |result, evidence| P256Ca { result, evidence };
    if let Some(evidence) = evidence_of(&keys, true) {
        return found(P256Result::Issuer, Some(evidence));
    }
    if let Some(evidence) = evidence_of(&keys, false) {
        return found(P256Result::UpperCa, Some(evidence));
    }
    let undecided = |key: &CaKey| key.state == KeyState::Unknown && (key.issuer || key.sent);
    if keys.iter().any(undecided) {
        return P256Ca::default();
    }
    found(P256Result::NotFound, None)
}
