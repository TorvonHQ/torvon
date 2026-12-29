//! The block of one target: the same groups with the same labels for every measured one.

use torvon_cbom::Severity;
use torvon_endpoint::{About, Acceptance, CertificateInfo, GroupAnswer};

use crate::display_text::visible;
use crate::endpoint::model::{EndpointFinding, EndpointView};
use crate::endpoint::overview;
use crate::text_layout::{wrapped, Marker, Paint};

/// A labelled value of a block.
fn row(label: &str, value: &str) -> String {
    format!("    {label:<15}{}", visible(value))
}

/// The marker of a finding with one of `ids`.
fn finding_marker(view: &EndpointView, ids: &[&str]) -> Option<Marker> {
    view.findings
        .iter()
        .find(|finding| ids.contains(&finding.id.as_str()))
        .map(|finding| Marker::Severity(finding.severity))
}

/// The finding's severity, or `OK` when the whole line was measured.
fn marker_or_ok(view: &EndpointView, ids: &[&str], measured: bool) -> Option<Marker> {
    finding_marker(view, ids).or_else(|| measured.then_some(Marker::Ok))
}

/// A list line that may carry a marker on its first line.
fn list(label: &str, items: &[String], marker: Option<Marker>, paint: Paint) -> Vec<String> {
    let mut lines = wrapped(&format!("    {label:<15}"), items, marker.is_some());
    if let Some(first) = lines.first_mut() {
        *first = paint.marked(std::mem::take(first), marker);
    }
    lines
}

fn accepted_groups(view: &EndpointView, paint: Paint) -> Vec<String> {
    let mut accepted: Vec<String> = view
        .groups
        .iter()
        .filter(|group| group.answer == GroupAnswer::Accepted)
        .map(|group| visible(&group.name))
        .collect();
    if accepted.is_empty() {
        accepted.push("none".to_string());
    }
    let measured = view
        .groups
        .iter()
        .filter(|group| group.probed)
        .all(|group| !overview::is_unanswered(group.answer));
    let ids = ["kx-classical-only", "kx-large-client-hello"];
    let marker = marker_or_ok(view, &ids, measured);
    list("accepted", &accepted, marker, paint)
}

fn transport_and_versions(view: &EndpointView, paint: Paint) -> Vec<String> {
    let rsa = view.rsa_key_transport;
    let measured = |answer: &Acceptance| !matches!(answer, Acceptance::NotMeasured(_));
    let marker = marker_or_ok(view, &["kx-rsa-key-transport"], measured(&rsa));
    let transport = row("RSA transport", &overview::acceptance_words(rsa));
    let mut lines = vec![paint.marked(transport, marker)];
    let versions: Vec<String> = view
        .versions
        .iter()
        .map(|(version, answer)| format!("{version} {}", overview::acceptance_words(*answer)))
        .collect();
    let all = view.versions.iter().all(|(_, answer)| measured(answer));
    let marker = marker_or_ok(view, &["kx-legacy-protocol"], all);
    lines.extend(list("versions", &versions, marker, paint));
    lines
}

fn key_exchange(view: &EndpointView, paint: Paint) -> Vec<String> {
    let negotiated = view.negotiated.as_deref().unwrap_or("none observed");
    let marker = finding_marker(view, &[overview::MLKEM_NOT_NEGOTIATED]);
    let negotiated = paint.marked(row("negotiated", negotiated), marker);
    let mut lines = vec!["  Key exchange".to_string(), negotiated];
    lines.extend(accepted_groups(view, paint));
    lines.extend(transport_and_versions(view, paint));
    let gaps: Vec<String> = overview::gaps(view).iter().map(|g| visible(g)).collect();
    if !gaps.is_empty() {
        lines.extend(wrapped("    not measured   ", &gaps, false));
    }
    lines
}

/// The severity of the leaf key; `OK` for a key whose finding is only informational.
fn key_marker(findings: &[EndpointFinding]) -> Option<Marker> {
    let found = findings.iter().find(|f| f.about == Some(About::LeafKey))?;
    Some(if found.severity == Severity::Informational {
        Marker::Ok
    } else {
        Marker::Severity(found.severity)
    })
}

/// The severity of the most severe finding about `about`; never `OK`.
fn about_marker(findings: &[EndpointFinding], about: About) -> Option<Marker> {
    let found = findings.iter().find(|f| f.about == Some(about))?;
    Some(Marker::Severity(found.severity))
}

fn chain_words(view: &EndpointView) -> String {
    let (result, reason) = view.validation;
    let reason = reason.map_or_else(String::new, |r| format!(" ({r})"));
    let count = view.certificates.len();
    let plural = if count == 1 { "" } else { "s" };
    format!("{result}{reason}, {count} certificate{plural}")
}

/// The `ca key` line. It carries the severity of the P-256 finding and never reads `OK`.
fn ca_key(view: &EndpointView, paint: Paint) -> Option<String> {
    let words = overview::ca_key_words(view.ca.as_ref()?);
    let marker = about_marker(&view.findings, About::CaKey);
    Some(paint.marked(row("ca key", &words), marker))
}

fn leaf_lines(view: &EndpointView, leaf: &CertificateInfo, paint: Paint) -> Vec<String> {
    let key = row("key", &overview::key_words(leaf));
    let valid = format!("{} to {}", leaf.not_before, leaf.not_after);
    let signature = row("signature", &leaf.signature_algorithm);
    let chain = row("chain", &chain_words(view));
    let mut lines = vec![
        paint.marked(key, key_marker(&view.findings)),
        paint.marked(
            signature,
            about_marker(&view.findings, About::LeafSignature),
        ),
        row("subject", &leaf.subject),
        row("issuer", &leaf.issuer_name),
        row("valid", &valid),
        row("sha256", &leaf.sha256),
        paint.marked(chain, about_marker(&view.findings, About::Chain)),
    ];
    lines.extend(ca_key(view, paint));
    lines
}

fn certificate(view: &EndpointView, paint: Paint) -> Vec<String> {
    let mut lines = vec!["  Certificate".to_string()];
    match view.certificates.first() {
        Some(leaf) => lines.extend(leaf_lines(view, leaf, paint)),
        None if overview::certificate_unread(view) => {
            lines.push("    not measured (no completed handshake)".to_string());
        }
        None => lines.push("    no certificate was sent".to_string()),
    }
    if view.client_auth_requested {
        let asked = "the server asked for a client certificate";
        lines.push(row("client", asked));
    }
    lines
}

/// What terminated the connection. A match is evidence, so it never says "is".
fn terminator(view: &EndpointView) -> Vec<String> {
    let mut lines = vec!["  Terminator".to_string()];
    let note = if let Some(found) = &view.terminator {
        let provider = format!(
            "matches {} ({}), evidence: {}",
            found.provider,
            found.kind,
            found.evidence.join(", ")
        );
        lines.push(row("provider", &provider));
        found.origin_note.as_deref()
    } else {
        lines.push(row("provider", "not identified"));
        view.unidentified_note.as_deref()
    };
    lines.extend(note.map(|text| row("note", text)));
    lines
}

fn title(view: &EndpointView, paint: Paint) -> String {
    let marker = if overview::is_measured(view) {
        overview::worst(view).map(Marker::Severity)
    } else {
        Some(Marker::Failed)
    };
    let word = marker.map_or_else(String::new, |m| format!(" {}", paint.word(m)));
    let partial = if overview::is_partial(view) {
        " · partial"
    } else {
        ""
    };
    let name = visible(&view.label);
    format!("── {name} ──{word}{partial}")
}

pub(super) fn lines(view: &EndpointView, paint: Paint) -> Vec<String> {
    let mut lines = vec![String::new(), title(view, paint)];
    if !overview::is_measured(view) {
        lines.push(format!("  {}: {}", view.status, view.reason));
        lines.push("  Nothing was measured.".to_string());
        return lines;
    }
    lines.extend(key_exchange(view, paint));
    lines.extend(certificate(view, paint));
    lines.extend(terminator(view));
    let mut ids: Vec<String> = view.findings.iter().map(|f| f.id.clone()).collect();
    if ids.is_empty() {
        ids.push("none".to_string());
    }
    lines.extend(wrapped("  findings         ", &ids, false));
    lines
}
