//! The header with the run facts and the summary table.

use torvon_endpoint::Acceptance;

use super::{severity, table};
use crate::endpoint::model::{EndpointView, RunFacts};
use crate::endpoint::overview;
use crate::html::escape::shown;

const MARK: &str = include_str!("mark.svg");

pub(super) fn header(run: &RunFacts, ordered: &[&EndpointView]) -> String {
    let reached = ordered.iter().filter(|v| overview::is_measured(v)).count();
    let count = ordered.len();
    let plural = if count == 1 { "" } else { "s" };
    let strict = if run.strict_failed {
        ", failed by --strict"
    } else {
        ""
    };
    format!(
        "<header>\n{MARK}<h1>Torvon Scan: endpoints</h1>\n\
         <p>Scanned {} with Torvon Scan {}.</p>\n\
         <p>{count} target{plural}, {reached} reached, {} failed. Exit code {} (--fail-on {}){strict}.</p>\n\
         </header>\n",
        shown(run.timestamp.as_deref().unwrap_or("at a time not recorded")),
        shown(run.tool_version),
        count - reached,
        run.exit_code,
        shown(run.fail_on)
    )
}

/// TLS 1.0 and 1.1 in one cell.
fn legacy(view: &EndpointView) -> String {
    let answers: Vec<String> = view
        .versions
        .iter()
        .filter(|(version, _)| matches!(*version, "TLS 1.0" | "TLS 1.1"))
        .map(|(version, answer)| format!("{version} {}", overview::acceptance_words(*answer)))
        .collect();
    if answers.is_empty() {
        "not measured".to_string()
    } else {
        shown(&answers.join(", "))
    }
}

fn worst(view: &EndpointView) -> String {
    if !overview::is_measured(view) {
        return "<strong>FAILED</strong>".to_string();
    }
    let word = overview::worst(view).map_or_else(|| "-".to_string(), severity);
    let partial = if overview::is_partial(view) {
        " · partial"
    } else {
        ""
    };
    format!("{word}{partial}")
}

/// What was measured of a target, after its name.
fn measures(view: &EndpointView) -> [String; 5] {
    if !overview::is_measured(view) {
        return std::array::from_fn(|_| "-".to_string());
    }
    let rsa = match view.rsa_key_transport {
        Acceptance::NotMeasured(_) => "not measured".to_string(),
        answer => overview::acceptance_words(answer),
    };
    let missing = if overview::certificate_unread(view) {
        "not read"
    } else {
        "none"
    };
    let key = view.certificates.first().map_or_else(
        || missing.to_string(),
        |leaf| shown(&overview::key_words(leaf)),
    );
    let provider = view
        .terminator
        .as_ref()
        .map_or("not identified", |t| t.provider.as_str());
    let unused = if overview::mlkem_not_negotiated(view) {
        ", ML-KEM accepted and not negotiated"
    } else {
        ""
    };
    let negotiated = shown(view.negotiated.as_deref().unwrap_or("none observed"));
    [
        format!("{negotiated}{unused}"),
        rsa,
        legacy(view),
        key,
        shown(provider),
    ]
}

fn row(index: usize, view: &EndpointView) -> Vec<String> {
    let name = shown(&view.label);
    let link = format!("<a href=\"#target-{index}\">{name}</a>");
    [worst(view), link]
        .into_iter()
        .chain(measures(view))
        .collect()
}

/// The findings of all targets counted by severity.
fn counts(ordered: &[&EndpointView]) -> String {
    let mut severities: Vec<_> = ordered
        .iter()
        .flat_map(|view| view.findings.iter().map(|f| f.severity))
        .collect();
    severities.sort_unstable();
    let counts: Vec<String> = severities
        .chunk_by(|a, b| a == b)
        .map(|same| format!("{} {}", same.len(), severity(same[0])))
        .collect();
    if counts.is_empty() {
        "No findings.".to_string()
    } else {
        counts.join(", ")
    }
}

pub(super) fn summary_table(ordered: &[&EndpointView]) -> String {
    let headings = [
        "Worst",
        "Host",
        "Negotiated group",
        "RSA key transport",
        "TLS 1.0 and 1.1",
        "Leaf key",
        "Provider",
    ];
    let rows: Vec<Vec<String>> = ordered
        .iter()
        .enumerate()
        .map(|(index, view)| row(index + 1, view))
        .collect();
    format!(
        "<h2>Summary</h2>\n<p>{}</p>\n{}",
        counts(ordered),
        table(&headings, &rows)
    )
}
