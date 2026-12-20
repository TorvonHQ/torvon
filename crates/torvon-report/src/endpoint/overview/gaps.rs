//! What did not finish on a target and what was not measured in the whole run.

use torvon_endpoint::Acceptance;

use super::order::is_measured;
use super::words::{acceptance_words, answer_words, is_unanswered};
use crate::endpoint::model::EndpointView;

/// The name of the RSA key transport check, as the list of checks not performed writes it.
const RSA_CHECK: &str = "TLS 1.2 RSA key transport";

/// Whether no handshake completed, so no certificate could be read.
pub fn certificate_unread(view: &EndpointView) -> bool {
    is_measured(view) && view.certificates.is_empty() && view.validation.0 == "not-run"
}

/// Each check of a measured target that did not finish: its name and what to read.
fn gap_entries(view: &EndpointView) -> Vec<(&str, String)> {
    if !is_measured(view) {
        return Vec::new();
    }
    let groups = view
        .groups
        .iter()
        .filter(|group| group.probed && is_unanswered(group.answer))
        .map(|group| (group.name.as_str(), answer_words(group.answer)));
    let checks = view
        .versions
        .iter()
        .copied()
        .chain(std::iter::once((RSA_CHECK, view.rsa_key_transport)))
        .filter(|(_, answer)| matches!(answer, Acceptance::NotMeasured(_)))
        .map(|(name, answer)| (name, acceptance_words(answer)));
    let certificate = certificate_unread(view).then(|| {
        (
            "certificate",
            "not measured (no completed handshake)".to_string(),
        )
    });
    groups
        .chain(checks)
        .chain(certificate)
        .map(|(name, words)| (name, format!("{name}: {words}")))
        .collect()
}

/// The checks of a measured target that did not finish.
pub fn gaps(view: &EndpointView) -> Vec<String> {
    gap_entries(view)
        .into_iter()
        .map(|(_, line)| line)
        .collect()
}

/// Whether the target was measured and one of its checks did not finish.
pub fn is_partial(view: &EndpointView) -> bool {
    !gap_entries(view).is_empty()
}

/// The checks of a target that were not performed, the unfinished ones first.
fn unperformed(view: &EndpointView) -> Vec<String> {
    let gaps = gap_entries(view);
    let others = view
        .not_measured
        .iter()
        .filter(|check| !gaps.iter().any(|(name, _)| name == check));
    gaps.iter()
        .map(|(_, line)| line)
        .chain(others)
        .cloned()
        .collect()
}

/// Each unmeasured item once, with its targets; no target means it applies to all. Failed
/// targets are reported as failed, so they count only when no target was measured.
pub fn unmeasured(ordered: &[&EndpointView]) -> Vec<(String, Vec<String>)> {
    let measured: Vec<&EndpointView> = ordered
        .iter()
        .copied()
        .filter(|view| is_measured(view))
        .collect();
    let views = if measured.is_empty() {
        ordered
    } else {
        &measured
    };
    let mut items: Vec<(String, Vec<String>)> = Vec::new();
    for view in views {
        let target = view.label.clone();
        for check in unperformed(view) {
            match items.iter_mut().find(|(item, _)| *item == check) {
                Some((_, targets)) => targets.push(target.clone()),
                None => items.push((check, vec![target.clone()])),
            }
        }
    }
    for (_, targets) in &mut items {
        if targets.len() == views.len() {
            targets.clear();
        }
    }
    items
}
