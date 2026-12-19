//! The provider evidence table, read from data built into the binary (FR-015).

use serde::Deserialize;

use crate::data_error::DataError;

const FILE: &str = "providers.toml";
const BUILTIN: &str = include_str!("../data/providers.toml");

/// What a provider does in front of an origin.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum TerminatorKind {
    /// A content delivery network.
    Cdn,
    /// A reverse proxy.
    ReverseProxy,
    /// A load balancer of a cloud provider.
    CloudLoadBalancer,
}

impl TerminatorKind {
    /// The fixed word written in outputs.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Cdn => "cdn",
            Self::ReverseProxy => "reverse-proxy",
            Self::CloudLoadBalancer => "cloud-load-balancer",
        }
    }

    /// Whether an origin behind it was left unmeasured (FR-016).
    pub const fn hides_origin(self) -> bool {
        matches!(self, Self::Cdn | Self::ReverseProxy)
    }
}

/// Which part of the leaf certificate, or which response header, a rule reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum EvidenceSource {
    Issuer,
    San,
    Header,
}

/// How the text is compared.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum Comparison {
    Contains,
    Suffix,
    Equals,
    /// The header is there, whatever its value.
    Present,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct EvidenceRule {
    pub(crate) id: String,
    pub(crate) source: EvidenceSource,
    #[serde(rename = "match")]
    pub(crate) comparison: Comparison,
    #[serde(default)]
    pub(crate) value: String,
    /// The header a `header` rule reads, in lower case.
    #[serde(default)]
    pub(crate) header: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Provider {
    pub(crate) name: String,
    pub(crate) kind: TerminatorKind,
    pub(crate) evidence: Vec<EvidenceRule>,
}

/// The providers that can be recognized, in file order.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Providers {
    #[serde(rename = "provider")]
    pub(crate) list: Vec<Provider>,
}

/// The table built into this binary.
pub fn builtin_providers() -> Result<Providers, DataError> {
    parse_providers(BUILTIN)
}

/// Reads a table, refusing unknown keys and values and a rule with nothing to match.
pub fn parse_providers(text: &str) -> Result<Providers, DataError> {
    let fail = |problem| DataError {
        file: FILE,
        problem,
    };
    let table: Providers = toml::from_str(text).map_err(|_| fail("not a provider table"))?;
    let unusable = |e: &EvidenceRule| {
        let needs_value = e.comparison != Comparison::Present;
        let is_header = e.source == EvidenceSource::Header;
        e.value.is_empty() == needs_value || e.header.is_some() != is_header
    };
    let empty = |p: &Provider| p.evidence.is_empty() || p.evidence.iter().any(unusable);
    if table.list.iter().any(empty) {
        return Err(fail("a provider has nothing to match"));
    }
    Ok(table)
}
