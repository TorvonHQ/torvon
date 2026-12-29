//! What every endpoint format shows, built once from the probe results.

use std::collections::HashMap;

use torvon_cbom::Severity;
use torvon_endpoint::{
    findings_of, issuer_position, About, Acceptance, CertificateInfo, GroupAnswer, GroupClass,
    GroupTable, P256Evidence, P256Result, ProbeKind, ProbeResult, PublicTrust, Reference, Taxonomy,
    TaxonomyClass, Terminator,
};

/// One finding of one target.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EndpointFinding {
    /// The rule id.
    pub id: String,
    /// The name of the class.
    pub class: String,
    /// The severity.
    pub severity: Severity,
    /// What to do, in one sentence.
    pub fix: String,
    /// An extra sentence; may be empty.
    pub note: String,
    /// What the finding is, in a few words.
    pub title: String,
    /// One sentence on why it matters.
    pub why: String,
    /// The documents behind `why`.
    pub references: Vec<Reference>,
    /// The position of the class in the taxonomy.
    pub rank: usize,
    /// What a certificate finding is about; `None` for one about the key exchange.
    pub about: Option<About>,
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

/// What one target answered about one group.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GroupView {
    /// The name of the group.
    pub name: String,
    /// What the group combines.
    pub class: GroupClass,
    /// Whether this tool offers it.
    pub probed: bool,
    /// What the server did.
    pub answer: GroupAnswer,
}

/// What a report says about the run itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunFacts {
    /// The version of the tool: the short form of `tool`, for the text and HTML reports.
    pub tool_version: &'static str,
    /// The tool line, as the repository report writes it; the JSON report states it.
    pub tool: String,
    /// When the scan ran; absent when no requested format writes it.
    pub timestamp: Option<String>,
    /// The exit code of the run.
    pub exit_code: u8,
    /// The `--fail-on` value in effect.
    pub fail_on: &'static str,
    /// Whether `--strict` made the run exit 1.
    pub strict_failed: bool,
}

/// What is known about the CA keys of a chain.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaView {
    /// What the policies of the leaf indicate.
    pub public_trust: PublicTrust,
    /// Where a P-256 key was found.
    pub result: P256Result,
    /// What the result rests on.
    pub evidence: Option<P256Evidence>,
    /// Whether the leaf could be read.
    pub leaf_readable: bool,
    /// Whether the leaf is its own issuer.
    pub self_issued_leaf: bool,
    /// The sent certificate that signs the leaf, when one was sent.
    pub issuer: Option<CertificateInfo>,
}

/// One target.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EndpointView {
    /// `host:port`.
    pub endpoint: String,
    /// How the target is named: with its server name when two targets share the address.
    pub label: String,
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
    /// Whether the target was measured.
    pub measured: bool,
    /// The answer for each group.
    pub groups: Vec<GroupView>,
    /// The answer for each protocol version.
    pub versions: Vec<(&'static str, Acceptance)>,
    /// The group a browser-like client negotiates.
    pub negotiated: Option<String>,
    /// Whether RSA key transport is accepted.
    pub rsa_key_transport: Acceptance,
    /// Whether the server asked for a client certificate.
    pub client_auth_requested: bool,
    /// The recognized terminator; `None` when unknown.
    pub terminator: Option<TerminatorView>,
    /// What to know when the terminator was not identified.
    pub unidentified_note: Option<String>,
    /// The certificates the server sent, leaf first.
    pub certificates: Vec<CertificateInfo>,
    /// The CA keys of the chain; `None` without a certificate.
    pub ca: Option<CaView>,
    /// The verdict of the chain validation and, when there is one, its reason.
    pub validation: (&'static str, Option<&'static str>),
    /// Every finding, about the key exchange and the leaf key, the most severe first.
    pub findings: Vec<EndpointFinding>,
    /// The checks not performed.
    pub not_measured: Vec<String>,
}

/// The report of one endpoint scan, targets in the order given.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EndpointReport {
    /// What the run was.
    pub run: RunFacts,
    /// One entry per target.
    pub targets: Vec<EndpointView>,
}

impl EndpointReport {
    /// Builds the report from the results, which the caller has put in target order.
    pub fn build(
        results: &[ProbeResult],
        table: &GroupTable,
        taxonomy: &Taxonomy,
        run: RunFacts,
    ) -> Self {
        let mut targets: Vec<EndpointView> = results
            .iter()
            .map(|result| view(result, table, taxonomy))
            .collect();
        name_shared_addresses(&mut targets);
        Self { run, targets }
    }
}

/// Adds the server name to the label of targets that share an address.
fn name_shared_addresses(views: &mut [EndpointView]) {
    let mut count: HashMap<String, usize> = HashMap::new();
    for view in views.iter() {
        *count.entry(view.endpoint.clone()).or_default() += 1;
    }
    for view in views {
        if let (Some(name), Some(2..)) = (&view.sni, count.get(&view.endpoint)) {
            view.label = format!("{} (sni {name})", view.endpoint);
        }
    }
}

fn finding(class: &TaxonomyClass, taxonomy: &Taxonomy, about: Option<About>) -> EndpointFinding {
    let rank = taxonomy.classes().iter().position(|c| c.id == class.id);
    EndpointFinding {
        id: class.id.clone(),
        class: class.row.clone(),
        severity: class.severity,
        fix: class.fix.clone(),
        note: class.note.clone(),
        title: class.title.clone(),
        why: class.why.clone(),
        references: class.references.clone(),
        rank: rank.unwrap_or(usize::MAX),
        about,
    }
}

fn findings(result: &ProbeResult, table: &GroupTable, taxonomy: &Taxonomy) -> Vec<EndpointFinding> {
    let found = findings_of(result, table, taxonomy);
    found
        .by_severity()
        .into_iter()
        .map(|class| {
            let own = found.certificate.iter().find(|c| c.class.id == class.id);
            finding(class, taxonomy, own.map(|c| c.about))
        })
        .collect()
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

fn groups(result: &ProbeResult, table: &GroupTable) -> Vec<GroupView> {
    result
        .groups
        .iter()
        .filter_map(|(name, answer)| {
            let group = table.group(name)?;
            Some(GroupView {
                name: name.clone(),
                class: group.class,
                probed: group.probe != ProbeKind::Never,
                answer: *answer,
            })
        })
        .collect()
}

fn ca(result: &ProbeResult) -> Option<CaView> {
    result.chain.first()?;
    let steps = &result.chain_path.steps;
    let issuer = issuer_position(&result.chain_path, &result.chain)
        .and_then(|position| result.chain.get(position));
    Some(CaView {
        public_trust: result.public_trust,
        result: result.p256_ca.result,
        evidence: result.p256_ca.evidence,
        leaf_readable: !steps.is_empty(),
        self_issued_leaf: steps.first().is_some_and(|step| step.self_issued),
        issuer: issuer.cloned(),
    })
}

fn view(result: &ProbeResult, table: &GroupTable, taxonomy: &Taxonomy) -> EndpointView {
    EndpointView {
        endpoint: result.target.host_port(),
        label: result.target.host_port(),
        sni: result.target.effective_sni().map(str::to_string),
        address: result.address.map(|a| a.to_string()),
        other_addresses: result
            .other_addresses
            .iter()
            .map(ToString::to_string)
            .collect(),
        status: result.status.as_str(),
        reason: result.reason,
        measured: result.status.is_measured(),
        groups: groups(result, table),
        versions: result.versions.clone(),
        negotiated: result.default_negotiated.clone(),
        rsa_key_transport: result.rsa_key_transport,
        client_auth_requested: result.client_auth_requested,
        terminator: terminator(&result.terminator, taxonomy),
        unidentified_note: (result.status.is_measured()
            && result.terminator == Terminator::Unknown)
            .then(|| taxonomy.unknown_terminator_note().to_string()),
        certificates: result.chain.clone(),
        ca: ca(result),
        validation: (result.validation.as_str(), result.validation.reason()),
        findings: findings(result, table, taxonomy),
        not_measured: result.not_measured.clone(),
    }
}
