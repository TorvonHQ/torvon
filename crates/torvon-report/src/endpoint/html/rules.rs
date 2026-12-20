//! The findings by rule.

use super::{severity, table};
use crate::endpoint::model::EndpointView;
use crate::endpoint::overview::{self, RuleSummary};
use crate::html::escape::shown;

fn row(summary: &RuleSummary<'_>) -> Vec<String> {
    let finding = summary.finding;
    // The addresses come from data built into the tool, never from a server.
    let links: String = finding
        .references
        .iter()
        .map(|r| format!(" <a href=\"{}\">{}</a>", shown(&r.url), shown(&r.label)))
        .collect();
    let note = if finding.note.is_empty() {
        String::new()
    } else {
        format!("<br>{}", shown(&finding.note))
    };
    vec![
        severity(finding.severity),
        shown(&finding.title),
        format!("<code>{}</code>", shown(&finding.id)),
        shown(&summary.targets.join(", ")),
        format!("{}{links}", shown(&finding.why)),
        format!("{}{note}", shown(&finding.fix)),
    ]
}

pub(super) fn findings(ordered: &[&EndpointView]) -> String {
    let rows: Vec<Vec<String>> = overview::rules(ordered).iter().map(row).collect();
    if rows.is_empty() {
        return "<h2>Findings</h2>\n<p>none</p>\n".to_string();
    }
    let headings = ["Severity", "Finding", "Rule id", "Targets", "Why", "Fix"];
    format!("<h2>Findings</h2>\n{}", table(&headings, &rows))
}
