//! The text report: one verdict line per target, then what was not measured.

use std::collections::BTreeSet;

use super::certificate_text::certificate_lines;
use super::model::{EndpointReport, EndpointView};
use super::EndpointReporter;
use crate::error::ReportError;

/// The text report.
#[derive(Debug, Clone, Copy)]
pub struct EndpointTextReporter;

impl EndpointReporter for EndpointTextReporter {
    fn render(&self, report: &EndpointReport) -> Result<String, ReportError> {
        let mut lines: Vec<String> = report.targets.iter().flat_map(target_lines).collect();
        lines.push(String::new());
        lines.push("Not measured:".to_string());
        let checks: BTreeSet<&String> = report
            .targets
            .iter()
            .flat_map(|target| &target.not_measured)
            .collect();
        lines.extend(checks.iter().map(|check| format!("  - {check}")));
        Ok(lines.join("\n") + "\n")
    }
}

/// The verdict line of a target and the lines under it.
fn target_lines(target: &EndpointView) -> Vec<String> {
    let endpoint = &target.endpoint;
    if target.status != "ok" {
        return vec![format!(
            "{endpoint}: not measured ({}): {}",
            target.status, target.reason
        )];
    }
    let negotiated = target.negotiated.as_deref().unwrap_or("none");
    let verdict = target.findings.first().map_or_else(
        || "undetermined".to_string(),
        |first| format!("{} ({})", first.class, first.severity),
    );
    let mut lines = vec![format!(
        "{endpoint}: {verdict}; client negotiates {negotiated}"
    )];
    for (number, finding) in target.findings.iter().enumerate() {
        if number > 0 {
            lines.push(format!("  also: {} ({})", finding.class, finding.severity));
        }
        lines.push(format!("  fix: {}", finding.fix));
        if !finding.note.is_empty() {
            lines.push(format!("  note: {}", finding.note));
        }
    }
    let accepted: Vec<&str> = target
        .groups
        .iter()
        .filter(|(_, answer)| answer == "accepted")
        .map(|(name, _)| name.as_str())
        .collect();
    lines.push(format!("  accepted groups: {}", accepted.join(", ")));
    let versions: Vec<String> = target
        .versions
        .iter()
        .map(|(version, answer)| format!("{version} {answer}"))
        .collect();
    lines.push(format!("  versions: {}", versions.join(", ")));
    lines.push(format!("  RSA key transport: {}", target.rsa_key_transport));
    if target.client_auth_requested {
        lines.push("  the server asked for a client certificate".to_string());
    }
    lines.extend(terminator_lines(target));
    lines.extend(certificate_lines(target));
    lines
}

/// What terminated the connection. A match is evidence, so it never says "is".
fn terminator_lines(target: &EndpointView) -> Vec<String> {
    let Some(found) = &target.terminator else {
        let note = target.unidentified_note.as_deref().unwrap_or_default();
        return vec![format!("  terminator: {note}")];
    };
    let mut lines = vec![format!(
        "  terminator: matches {} ({}), evidence: {}",
        found.provider,
        found.kind,
        found.evidence.join(", ")
    )];
    if let Some(note) = &found.origin_note {
        lines.push(format!("  origin not measured: {note}"));
    }
    lines
}
