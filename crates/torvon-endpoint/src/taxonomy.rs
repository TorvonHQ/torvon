//! Which class of the taxonomy a measured target takes (FR-010).

use crate::groups_load::{GroupClass, GroupTable, ProbeKind};
use crate::probe_result::{Acceptance, Behaviour, GroupAnswer, ProbeResult};
use crate::taxonomy_load::{Taxonomy, TaxonomyClass};
use crate::transport_failure::large_client_hello_failed;

/// The id of the row for a server that accepts no probed ML-KEM group.
pub(crate) const CLASSICAL_ONLY: &str = "kx-classical-only";
/// The id of the row for a server that accepts RSA key transport.
pub(crate) const RSA_KEY_TRANSPORT: &str = "kx-rsa-key-transport";

/// The findings of one target's key exchange.
#[derive(Debug, Clone, Copy)]
pub struct Classification<'a> {
    /// The most severe row that applies; `None` when the answers cannot decide one.
    pub row: Option<&'a TaxonomyClass>,
    /// The large `ClientHello` failure, reported beside the row.
    pub transport_failure: Option<&'a TaxonomyClass>,
}

/// What the answers say about one class of groups.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Support {
    Accepted,
    /// Every group of the class was tried and none was accepted.
    NotAccepted,
    Unknown,
}

fn support(result: &ProbeResult, table: &GroupTable, class: GroupClass) -> Support {
    let answers: Vec<GroupAnswer> = result
        .groups
        .iter()
        .filter(|(name, _)| {
            table
                .group(name)
                .is_some_and(|g| g.class == class && g.probe == ProbeKind::Rustls)
        })
        .map(|(_, answer)| *answer)
        .collect();
    if answers.contains(&GroupAnswer::Accepted) {
        return Support::Accepted;
    }
    // A dropped or unanswered offer is not a refusal: the group may well be enabled.
    let all_refused = answers.iter().all(|a| {
        matches!(
            a,
            GroupAnswer::NotAccepted(
                Behaviour::Alert | Behaviour::Closed | Behaviour::OlderVersion
            )
        )
    });
    if all_refused && !answers.is_empty() {
        Support::NotAccepted
    } else {
        Support::Unknown
    }
}

/// The most severe row that applies, in the order of the taxonomy: RSA key transport, classical
/// only, legacy protocol, then what the ML-KEM groups say.
fn row_id(result: &ProbeResult, table: &GroupTable) -> Option<&'static str> {
    if result.rsa_key_transport == Acceptance::Accepted {
        return Some(RSA_KEY_TRANSPORT);
    }
    let legacy = result.versions.iter().any(|(version, answer)| {
        matches!(*version, "TLS 1.0" | "TLS 1.1") && *answer == Acceptance::Accepted
    });
    match group_row(result, table) {
        Some(CLASSICAL_ONLY) => Some(CLASSICAL_ONLY),
        _ if legacy => Some("kx-legacy-protocol"),
        row => row,
    }
}

/// The row the group answers support. A group that was not measured supports nothing.
fn group_row(result: &ProbeResult, table: &GroupTable) -> Option<&'static str> {
    let hybrid = support(result, table, GroupClass::HybridMlkem);
    let pure = support(result, table, GroupClass::PureMlkem);
    match (hybrid, pure) {
        (Support::Accepted, _) => Some("kx-hybrid-mlkem"),
        (Support::NotAccepted, Support::Accepted) => Some("kx-pure-mlkem"),
        (Support::NotAccepted, Support::NotAccepted) => Some(CLASSICAL_ONLY),
        _ => None,
    }
}

/// Classifies a target. A target that was not measured takes no class.
pub fn classify<'a>(
    result: &ProbeResult,
    table: &GroupTable,
    taxonomy: &'a Taxonomy,
) -> Classification<'a> {
    let measured = result.status.is_measured();
    let row = row_id(result, table)
        .filter(|_| measured)
        .and_then(|id| taxonomy.class(id));
    let transport_failure = taxonomy
        .class("kx-large-client-hello")
        .filter(|_| measured && large_client_hello_failed(result, table));
    Classification {
        row,
        transport_failure,
    }
}
