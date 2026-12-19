//! What every endpoint format shows, built once from the probe results.

use torvon_endpoint::{
    acceptance_text, answer_text, findings_of, CertificateInfo, GroupTable, ProbeResult, Taxonomy,
    TaxonomyClass, Terminator,
};

/// One finding of one target.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EndpointFinding {
    /// The rule id.
    pub id: String,
    /// The name of the class.
    pub class: String,
    /// The severity word.
    pub severity: &'static str,
    /// What to do, in one sentence.
    pub fix: String,
    /// An extra sentence; may be empty.
    pub note: String,
}

/// A recognized terminator and what it left unmeasured.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TerminatorView {
    /// The provider the evidence matches.
    pub provider: String,
    /// What it does.
    pub kind: &'static str,
    /// The ids of the rules that matched.
    pub evidence: Vec<String>,
    /// How to measure the origin, when the terminator hides it.
    pub origin_note: Option<String>,
}

/// One target.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EndpointView {
    /// `host:port`.
    pub endpoint: String,
    /// The server name sent, when one was.
    pub sni: Option<String>,
    /// The address probed.
    pub address: Option<String>,
    /// Addresses of the name that were not probed.
    pub other_addresses: Vec<String>,
    /// How the scan of the target ended.
    pub status: &'static str,
    /// The sentence that goes with the status.
    pub reason: &'static str,
    /// The answer for each group.
    pub groups: Vec<(String, String)>,
    /// The answer for each protocol version.
    pub versions: Vec<(&'static str, &'static str)>,
    /// The group a browser-like client negotiates.
    pub negotiated: Option<String>,
    /// `accepted`, `not-accepted` or `not-measured`.
    pub rsa_key_transport: &'static str,
    /// Whether the server asked for a client certificate.
    pub client_auth_requested: bool,
    /// The recognized terminator; `None` when unknown.
    pub terminator: Option<TerminatorView>,
    /// What to know when the terminator was not identified.
    pub unidentified_note: Option<String>,
    /// The certificates the server sent, leaf first.
    pub certificates: Vec<CertificateInfo>,
    /// The verdict of the chain validation and, when there is one, its reason.
    pub validation: (&'static str, Option<&'static str>),
    /// The finding about the leaf key.
    pub certificate_finding: Option<EndpointFinding>,
    /// The key exchange findings, the most severe first.
    pub findings: Vec<EndpointFinding>,
    /// The checks not performed.
    pub not_measured: Vec<String>,
}

/// The report of one endpoint scan, targets in the order given.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EndpointReport {
    /// One entry per target.
    pub targets: Vec<EndpointView>,
}

impl EndpointReport {
    /// Builds the report from the results, which the caller has put in target order.
    pub fn build(results: &[ProbeResult], table: &GroupTable, taxonomy: &Taxonomy) -> Self {
        Self {
            targets: results
                .iter()
                .map(|result| view(result, table, taxonomy))
                .collect(),
        }
    }
}

fn finding(class: &TaxonomyClass) -> EndpointFinding {
    EndpointFinding {
        id: class.id.clone(),
        class: class.row.clone(),
        severity: class.severity.as_str(),
        fix: class.fix.clone(),
        note: class.note.clone(),
    }
}

fn terminator(found: &Terminator, taxonomy: &Taxonomy) -> Option<TerminatorView> {
    let Terminator::Recognized {
        provider,
        kind,
        evidence,
    } = found
    else {
        return None;
    };
    Some(TerminatorView {
        provider: provider.clone(),
        kind: kind.as_str(),
        evidence: evidence.clone(),
        origin_note: found
            .hides_origin()
            .then(|| taxonomy.origin_note().to_string()),
    })
}

fn view(result: &ProbeResult, table: &GroupTable, taxonomy: &Taxonomy) -> EndpointView {
    let found = findings_of(result, table, taxonomy);
    EndpointView {
        endpoint: result.target.host_port(),
        sni: result.target.effective_sni().map(str::to_string),
        address: result.address.map(|a| a.to_string()),
        other_addresses: result
            .other_addresses
            .iter()
            .map(ToString::to_string)
            .collect(),
        status: result.status.as_str(),
        reason: result.reason,
        groups: result
            .groups
            .iter()
            .map(|(name, answer)| (name.clone(), answer_text(*answer)))
            .collect(),
        versions: result
            .versions
            .iter()
            .map(|(version, answer)| (*version, acceptance_text(*answer)))
            .collect(),
        negotiated: result.default_negotiated.clone(),
        rsa_key_transport: acceptance_text(result.rsa_key_transport),
        client_auth_requested: result.client_auth_requested,
        terminator: terminator(&result.terminator, taxonomy),
        unidentified_note: (result.status.is_measured()
            && result.terminator == Terminator::Unknown)
            .then(|| taxonomy.unknown_terminator_note().to_string()),
        certificates: result.chain.clone(),
        validation: (result.validation.as_str(), result.validation.reason()),
        certificate_finding: found.certificate.map(finding),
        findings: found.key_exchange.into_iter().map(finding).collect(),
        not_measured: result.not_measured.clone(),
    }
}
