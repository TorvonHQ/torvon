//! The rules that fired, as SARIF rule descriptors.

use std::collections::BTreeMap;

use serde_json::{json, Value};
use torvon_cbom::{Pqc, Severity};

use super::result_value::{level, rule_id};
use crate::display_text::visible;
use crate::model::{FindingView, LibraryView, Report};

/// GitHub rejects a description longer than this many characters.
const MAX_DESCRIPTION_CHARS: usize = 1024;

/// What a descriptor is made of: the rule id, its recommendation, severity and quantum mark.
type Source<'a> = (&'a str, &'a str, Severity, Pqc);

/// The score code scanning turns into its Critical, High, Medium or Low label; an inventory
/// entry has none.
const fn security_severity(severity: Severity) -> Option<&'static str> {
    match severity {
        Severity::Critical => Some("9.5"),
        Severity::High => Some("8.0"),
        Severity::Medium => Some("5.5"),
        Severity::Low => Some("2.0"),
        Severity::Informational => None,
    }
}

fn properties(severity: Severity, pqc: Pqc) -> Value {
    let mut tags = vec!["security"];
    if pqc == Pqc::Vulnerable {
        tags.push("pqc-vulnerable");
    }
    let mut properties = json!({ "tags": tags });
    if let Some(score) = security_severity(severity) {
        properties["security-severity"] = json!(score);
    }
    properties
}

fn rule((id, recommendation, severity, pqc): Source<'_>, title: Option<&String>) -> Value {
    let id = visible(id);
    let recommendation = visible(recommendation);
    let help = if recommendation.is_empty() {
        id.clone()
    } else {
        recommendation
    };
    let description: String = help.chars().take(MAX_DESCRIPTION_CHARS).collect();
    let short = title.map_or_else(|| description.clone(), |title| visible(title));
    json!({
        "id": id,
        "shortDescription": { "text": short },
        "fullDescription": { "text": description },
        "help": { "text": help },
        "defaultConfiguration": { "level": level(severity) },
        "properties": properties(severity, pqc),
    })
}

/// One descriptor per rule id listed, in rule id order: severity and mark from its first result
/// (for a finding rule, the most serious one), the text from the rule.
pub(super) fn rules(
    findings: &[FindingView],
    libraries: &[LibraryView],
    report: &Report,
) -> Vec<Value> {
    let of_findings = findings
        .iter()
        .map(|f| (rule_id(f), f.recommendation.as_str(), f.severity, f.pqc));
    let of_libraries = libraries.iter().map(|l| {
        let severity = Severity::Informational;
        let recommendation = l.recommendation.as_str();
        (l.rule.as_str(), recommendation, severity, Pqc::NotFlagged)
    });
    let mut first: BTreeMap<&str, Source<'_>> = BTreeMap::new();
    for source in of_findings.chain(of_libraries) {
        first.entry(source.0).or_insert(source);
    }
    first
        .into_values()
        .map(|(id, recommendation, severity, pqc)| {
            let catalogued = report.rule_recommendations.get(id);
            let recommendation = catalogued.map_or(recommendation, String::as_str);
            let source = (id, recommendation, severity, pqc);
            rule(source, report.rule_titles.get(id))
        })
        .collect()
}
