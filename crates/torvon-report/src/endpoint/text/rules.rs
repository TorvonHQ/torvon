//! The findings by rule.

use crate::display_text::visible;
use crate::endpoint::model::EndpointView;
use crate::endpoint::overview::{self, RuleSummary};
use crate::text_layout::heading;
use crate::text_layout::{wrapped, Marker, Paint};

fn rule(summary: &RuleSummary<'_>, paint: Paint) -> Vec<String> {
    let finding = summary.finding;
    let severity = paint.word(Marker::Severity(finding.severity));
    let targets: Vec<String> = summary.targets.iter().map(|t| visible(t)).collect();
    let mut lines = vec![format!("  {severity}  {}  {}", finding.id, finding.title)];
    lines.extend(wrapped("    hosts: ", &targets, false));
    lines.push(format!("    why: {}", finding.why));
    lines.push(format!("    fix: {}", finding.fix));
    if !finding.note.is_empty() {
        lines.push(format!("    note: {}", finding.note));
    }
    lines
}

pub(super) fn lines(ordered: &[&EndpointView], paint: Paint) -> Vec<String> {
    let mut lines = heading("Findings");
    let rules = overview::rules(ordered);
    if rules.is_empty() {
        lines.push("  none".to_string());
    }
    lines.extend(rules.iter().flat_map(|summary| rule(summary, paint)));
    lines
}
