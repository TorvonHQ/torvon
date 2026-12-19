//! Which recognized provider the leaf certificate points to. A match is evidence, not proof,
//! and no match is `unknown`, never a guess.

use crate::certificate_info::CertificateInfo;
use crate::terminator_rules::{
    Comparison, EvidenceRule, EvidenceSource, Providers, TerminatorKind,
};

/// What terminated the connection.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Terminator {
    /// No listed evidence matched.
    #[default]
    Unknown,
    /// The evidence matches a listed provider.
    Recognized {
        /// The provider.
        provider: String,
        /// What it does.
        kind: TerminatorKind,
        /// The ids of every rule that matched.
        evidence: Vec<String>,
    },
}

impl Terminator {
    /// Whether an origin behind the terminator was left unmeasured.
    pub fn hides_origin(&self) -> bool {
        matches!(self, Self::Recognized { kind, .. } if kind.hides_origin())
    }
}

fn matches(rule: &EvidenceRule, leaf: &CertificateInfo, headers: &[(String, String)]) -> bool {
    let value = rule.value.to_lowercase();
    let test = |text: &str| {
        let text = text.to_lowercase();
        match rule.comparison {
            Comparison::Contains => text.contains(&value),
            Comparison::Suffix => text.ends_with(&value),
            Comparison::Equals => text == value,
            Comparison::Present => true,
        }
    };
    match rule.source {
        EvidenceSource::Issuer => test(&leaf.issuer),
        EvidenceSource::San => leaf.dns_names.iter().any(|name| test(name)),
        EvidenceSource::Header => headers
            .iter()
            .any(|(name, text)| rule.header.as_deref() == Some(name) && test(text)),
    }
}

/// The first provider of the table with any matching rule, judged by the leaf of `chain` and
/// the response headers.
pub fn identify_terminator(
    chain: &[CertificateInfo],
    headers: &[(String, String)],
    providers: &Providers,
) -> Terminator {
    let Some(leaf) = chain.first() else {
        return Terminator::Unknown;
    };
    providers
        .list
        .iter()
        .find_map(|provider| {
            let evidence: Vec<String> = provider
                .evidence
                .iter()
                .filter(|rule| matches(rule, leaf, headers))
                .map(|rule| rule.id.clone())
                .collect();
            (!evidence.is_empty()).then(|| Terminator::Recognized {
                provider: provider.name.clone(),
                kind: provider.kind,
                evidence,
            })
        })
        .unwrap_or_default()
}
