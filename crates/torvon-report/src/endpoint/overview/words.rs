//! The words both layouts use for an answer.

use torvon_endpoint::{
    Acceptance, Behaviour, CertificateInfo, GroupAnswer, P256Evidence, P256Result, PublicTrust,
};

use crate::endpoint::model::{CaView, EndpointView};

/// The answer for a group, in words.
pub fn answer_words(answer: GroupAnswer) -> String {
    match answer {
        GroupAnswer::Accepted => "accepted".to_string(),
        GroupAnswer::NotAccepted(behaviour @ (Behaviour::Reset | Behaviour::Timeout)) => {
            format!("no answer ({})", behaviour.as_str())
        }
        GroupAnswer::NotAccepted(_) => "not accepted".to_string(),
        GroupAnswer::NotMeasured(reason) => format!("not measured ({reason})"),
    }
}

/// The answer for a version or for RSA key transport, in words.
pub fn acceptance_words(answer: Acceptance) -> String {
    match answer {
        Acceptance::Accepted => "accepted".to_string(),
        Acceptance::NotAccepted => "not accepted".to_string(),
        Acceptance::NotMeasured(reason) => format!("not measured ({reason})"),
    }
}

/// Whether the answer says nothing about the server.
pub fn is_unanswered(answer: GroupAnswer) -> bool {
    matches!(
        answer,
        GroupAnswer::NotAccepted(Behaviour::Reset | Behaviour::Timeout)
            | GroupAnswer::NotMeasured(_)
    )
}

pub use torvon_endpoint::MLKEM_NOT_NEGOTIATED;

/// Whether an ML-KEM group is accepted and the browser offer did not use one.
pub fn mlkem_not_negotiated(view: &EndpointView) -> bool {
    has_finding(view, MLKEM_NOT_NEGOTIATED)
}

fn has_finding(view: &EndpointView, id: &str) -> bool {
    view.findings.iter().any(|finding| finding.id == id)
}

/// `hybrid`, `pure`, `classical` or `unknown`, with `, not negotiated` when the browser offer
/// used a classical group and ` + RSA kt` when RSA key transport is accepted.
pub fn key_exchange_kind(view: &EndpointView) -> String {
    let unused = mlkem_not_negotiated(view);
    let kind = if has_finding(view, "kx-hybrid-mlkem") {
        "hybrid"
    } else if has_finding(view, "kx-pure-mlkem") || unused {
        "pure"
    } else if has_finding(view, "kx-classical-only") {
        "classical"
    } else {
        "unknown"
    };
    let negotiation = if unused { ", not negotiated" } else { "" };
    let transport = if view.rsa_key_transport == Acceptance::Accepted {
        " + RSA kt"
    } else {
        ""
    };
    format!("{kind}{negotiation}{transport}")
}

/// The key of a certificate with its size or curve, as the server sent it.
pub fn key_words(certificate: &CertificateInfo) -> String {
    let size = certificate.key_bits.map(|bits| bits.to_string());
    let detail = size
        .or_else(|| certificate.curve.clone())
        .map_or_else(String::new, |d| format!(" {d}"));
    format!("{}{detail}", certificate.key_algorithm)
}

/// The words of the `ca key` line.
pub fn ca_key_words(ca: &CaView) -> String {
    match ca.public_trust {
        PublicTrust::Indicated => public_ca_words(ca),
        PublicTrust::NotIndicated => other_ca_words(ca),
    }
}

/// What was found about P-256, for a leaf that indicates public trust.
fn public_ca_words(ca: &CaView) -> String {
    let found = match ca.result {
        P256Result::Issuer => "P-256, the issuer of the certificate",
        P256Result::UpperCa => "P-256 above the issuer",
        P256Result::NotFound => "no P-256 key seen in the chain that was sent",
        P256Result::NotMeasured => "not measured",
    };
    let seen = match ca.evidence {
        Some(P256Evidence::SignatureAlgorithm) => ", seen in a signature",
        Some(P256Evidence::Certificate) | None => "",
    };
    format!("{found}{seen}")
}

/// The CA key that was seen, without an alarm: a private CA is not affected.
fn other_ca_words(ca: &CaView) -> String {
    if !ca.leaf_readable {
        return "not measured".to_string();
    }
    let seen = if ca.self_issued_leaf {
        "none (self-issued certificate)".to_string()
    } else if ca.result == P256Result::UpperCa {
        "ecdsa P-256 (above the issuer)".to_string()
    } else if let Some(issuer) = &ca.issuer {
        format!("{} (issuer)", key_words(issuer))
    } else {
        "issuer not sent".to_string()
    };
    format!("{seen}, CA not identified as public")
}
