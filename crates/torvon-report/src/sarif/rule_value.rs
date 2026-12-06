//! The rules that fired, as SARIF rule descriptors.

use std::collections::BTreeMap;

use serde_json::{json, Value};
use torvon_cbom::Severity;

use super::result_value::level;
use crate::display_text::visible;
use crate::model::{FindingView, LibraryView};

/// GitHub rejects a description longer than this many characters.
const MAX_DESCRIPTION_CHARS: usize = 1024;

/// What a descriptor is made of: the rule id, its recommendation and severity.
type Source<'a> = (&'a str, &'a str, Severity);

fn rule((id, recommendation, severity): Source<'_>) -> Value {
    let id = visible(id);
    let recommendation = visible(recommendation);
    let help = if recommendation.is_empty() {
        id.clone()
    } else {
        recommendation
    };
    let description: String = help.chars().take(MAX_DESCRIPTION_CHARS).collect();
    json!({
        "id": id,
        "shortDescription": { "text": description },
        "fullDescription": { "text": description },
        "help": { "text": help },
        "defaultConfiguration": { "level": level(severity) },
    })
}

/// One descriptor per rule id listed, in rule id order, taken from its first result (for a
/// finding rule, the most serious one).
pub(super) fn rules(findings: &[FindingView], libraries: &[LibraryView]) -> Vec<Value> {
    let of_findings = findings
        .iter()
        .map(|f| (f.rule.as_str(), f.recommendation.as_str(), f.severity));
    let of_libraries = libraries.iter().map(|l| {
        let severity = Severity::Informational;
        (l.rule.as_str(), l.recommendation.as_str(), severity)
    });
    let mut first: BTreeMap<&str, Source<'_>> = BTreeMap::new();
    for source in of_findings.chain(of_libraries) {
        first.entry(source.0).or_insert(source);
    }
    first.into_values().map(rule).collect()
}
