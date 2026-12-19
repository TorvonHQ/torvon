//! A hybrid offer that is dropped while a small offer works points at the path (FR-027).

use crate::groups_load::{GroupClass, GroupTable};
use crate::probe_result::{Behaviour, GroupAnswer, ProbeResult};

/// The group whose small offer shows the path works.
const SMALL_OFFER: &str = "X25519";

/// Whether no hybrid group was accepted, one of their offers was reset or left unanswered, no
/// large offer got an alert, and the offer of X25519 alone completed. An alert shows that a large
/// `ClientHello` arrives, so a drop beside one is not blamed on its size.
pub(crate) fn large_client_hello_failed(result: &ProbeResult, table: &GroupTable) -> bool {
    let of = |wanted: fn(GroupClass) -> bool| {
        result
            .groups
            .iter()
            .filter(move |(name, _)| table.group(name).is_some_and(|g| wanted(g.class)))
            .map(|(_, answer)| *answer)
    };
    let hybrid = || of(|class| class == GroupClass::HybridMlkem);
    let large = || of(|class| class != GroupClass::Classical);
    let small_works = result
        .groups
        .iter()
        .any(|(name, answer)| name == SMALL_OFFER && *answer == GroupAnswer::Accepted);
    let dropped = hybrid().any(|a| {
        matches!(
            a,
            GroupAnswer::NotAccepted(Behaviour::Reset | Behaviour::Timeout)
        )
    });
    let alerted = large().any(|a| a == GroupAnswer::NotAccepted(Behaviour::Alert));
    let accepted = hybrid().any(|a| a == GroupAnswer::Accepted);
    small_works && dropped && !alerted && !accepted
}
