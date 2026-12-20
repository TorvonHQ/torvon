//! The result line: targets, findings by severity and the exit code.

use torvon_cbom::Severity;

use super::heading::heading;
use crate::endpoint::model::{EndpointView, RunFacts};
use crate::endpoint::overview;

/// `1 high, 2 medium`, or `no findings`.
fn counts(ordered: &[&EndpointView]) -> String {
    let severities = [
        Severity::Critical,
        Severity::High,
        Severity::Medium,
        Severity::Low,
        Severity::Informational,
    ];
    let counts: Vec<String> = severities
        .into_iter()
        .filter_map(|severity| {
            let count = ordered
                .iter()
                .flat_map(|view| &view.findings)
                .filter(|finding| finding.severity == severity)
                .count();
            (count > 0).then(|| format!("{count} {}", severity.as_str()))
        })
        .collect();
    if counts.is_empty() {
        "no findings".to_string()
    } else {
        counts.join(", ")
    }
}

pub(super) fn lines(ordered: &[&EndpointView], run: &RunFacts) -> Vec<String> {
    let reached = ordered.iter().filter(|v| overview::is_measured(v)).count();
    let strict = if run.strict_failed {
        " · failed by --strict"
    } else {
        ""
    };
    let mut lines = heading("Result");
    lines.push(format!(
        "  {reached} reached · {} failed · {}   exit {} (--fail-on {}){strict}",
        ordered.len() - reached,
        counts(ordered),
        run.exit_code,
        run.fail_on
    ));
    lines
}
