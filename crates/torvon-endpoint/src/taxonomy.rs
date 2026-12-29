//! Which classes of the taxonomy a measured target takes.

use crate::groups_load::{GroupClass, GroupTable, ProbeKind};
use crate::probe_result::{Acceptance, Behaviour, GroupAnswer, ProbeResult};
use crate::taxonomy_load::{Taxonomy, TaxonomyClass};
use crate::transport_failure::large_client_hello_failed;

/// The id of the row for a server that accepts no probed ML-KEM group.
pub(crate) const CLASSICAL_ONLY: &str = "kx-classical-only";
/// The id of the row for a server that accepts RSA key transport.
pub(crate) const RSA_KEY_TRANSPORT: &str = "kx-rsa-key-transport";
/// The id of the row for a server that accepts an ML-KEM group and negotiates a classical one.
pub const MLKEM_NOT_NEGOTIATED: &str = "kx-mlkem-not-negotiated";

/// The findings of one target's key exchange.
#[derive(Debug, Clone)]
pub struct Classification<'a> {
    /// Every row that applies, in the order of the taxonomy.
    pub rows: Vec<&'a TaxonomyClass>,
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

/// Whether TLS 1.0 or 1.1 was accepted.
fn accepts_legacy_version(result: &ProbeResult) -> bool {
    result.versions.iter().any(|(version, answer)| {
        matches!(*version, "TLS 1.0" | "TLS 1.1") && *answer == Acceptance::Accepted
    })
}

/// The id of each condition that holds. One condition never hides another.
fn row_ids(result: &ProbeResult, table: &GroupTable) -> Vec<&'static str> {
    let rsa = result.rsa_key_transport == Acceptance::Accepted;
    [
        rsa.then_some(RSA_KEY_TRANSPORT),
        group_row(result, table),
        mlkem_not_negotiated(result, table).then_some(MLKEM_NOT_NEGOTIATED),
        accepts_legacy_version(result).then_some("kx-legacy-protocol"),
        large_client_hello_failed(result, table).then_some("kx-large-client-hello"),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// Whether an ML-KEM group is accepted and the browser offer completed with a classical one.
fn mlkem_not_negotiated(result: &ProbeResult, table: &GroupTable) -> bool {
    let negotiated = result.default_negotiated.as_deref();
    let classical = negotiated
        .and_then(|name| table.group(name))
        .is_some_and(|group| group.class == GroupClass::Classical);
    let accepted = |class| support(result, table, class) == Support::Accepted;
    classical && (accepted(GroupClass::HybridMlkem) || accepted(GroupClass::PureMlkem))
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
    if !result.status.is_measured() {
        return Classification { rows: Vec::new() };
    }
    let ids = row_ids(result, table);
    Classification {
        rows: taxonomy
            .classes()
            .iter()
            .filter(|class| ids.contains(&class.id.as_str()))
            .collect(),
    }
}
