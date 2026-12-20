//! The words both layouts use for an answer.

use torvon_endpoint::{Acceptance, Behaviour, CertificateInfo, GroupAnswer};

use crate::endpoint::model::EndpointView;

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

/// `hybrid`, `pure`, `classical` or `unknown`, with ` + RSA kt` when it is accepted.
pub fn key_exchange_kind(view: &EndpointView) -> String {
    let kind = view
        .findings
        .iter()
        .find_map(|finding| match finding.id.as_str() {
            "kx-hybrid-mlkem" => Some("hybrid"),
            "kx-pure-mlkem" => Some("pure"),
            "kx-classical-only" => Some("classical"),
            _ => None,
        })
        .unwrap_or("unknown");
    let transport = if view.rsa_key_transport == Acceptance::Accepted {
        " + RSA kt"
    } else {
        ""
    };
    format!("{kind}{transport}")
}

/// The key of a certificate with its size or curve, as the server sent it.
pub fn key_words(certificate: &CertificateInfo) -> String {
    let size = certificate.key_bits.map(|bits| bits.to_string());
    let detail = size
        .or_else(|| certificate.curve.clone())
        .map_or_else(String::new, |d| format!(" {d}"));
    format!("{}{detail}", certificate.key_algorithm)
}
