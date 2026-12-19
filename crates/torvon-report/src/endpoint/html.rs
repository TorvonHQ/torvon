//! The HTML report of an endpoint scan: one self-contained page, no script, nothing fetched.
//! It says what the text report says; every value goes through [`shown`].

// The page is built from many small formatted pieces.
#![allow(clippy::format_collect)]

use std::collections::BTreeSet;

use super::certificate_text::certificate_lines;
use super::model::{EndpointFinding, EndpointReport, EndpointView};
use super::EndpointReporter;
use crate::error::ReportError;
use crate::html::escape::shown;

const HEAD: &str = concat!(
    "<!doctype html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n",
    "<meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; style-src 'unsafe-inline'\">\n",
    "<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n",
    "<title>Torvon Scan: endpoints</title>\n<style>\n",
    "body{font-family:system-ui,sans-serif;margin:2rem auto;max-width:60rem;padding:0 1rem}\n",
    "section{border-top:1px solid #ccc;padding-top:1rem}\n",
    "table{border-collapse:collapse;margin:.5rem 0}\n",
    "td,th{border:1px solid #ccc;padding:.2rem .6rem;text-align:left;vertical-align:top}\n",
    "pre{white-space:pre-wrap;overflow-wrap:anywhere}\n",
    "</style>\n</head>\n<body>\n<h1>Endpoint scan</h1>\n"
);

/// The HTML report.
#[derive(Debug, Clone, Copy)]
pub struct EndpointHtmlReporter;

impl EndpointReporter for EndpointHtmlReporter {
    fn render(&self, report: &EndpointReport) -> Result<String, ReportError> {
        let targets: String = report.targets.iter().map(target).collect();
        let checks: BTreeSet<&str> = report
            .targets
            .iter()
            .flat_map(|t| t.not_measured.iter().map(String::as_str))
            .collect();
        let checks: String = checks
            .iter()
            .map(|check| format!("<li>{}</li>\n", shown(check)))
            .collect();
        Ok(format!(
            "{HEAD}{targets}<h2>Not measured</h2>\n<ul>\n{checks}</ul>\n</body>\n</html>\n"
        ))
    }
}

fn target(view: &EndpointView) -> String {
    let title = format!("<section>\n<h2>{}</h2>\n", shown(&view.endpoint));
    if view.status != "ok" {
        let reason = format!("not measured ({}): {}", view.status, view.reason);
        return format!("{title}<p>{}</p>\n</section>\n", shown(&reason));
    }
    format!(
        "{title}{}{}{}{}</section>\n",
        summary(view),
        findings(view),
        answers(view),
        certificates(view)
    )
}

/// A two column table, or nothing without rows.
fn table<'a>(heading: &str, rows: impl Iterator<Item = (&'a str, &'a str)>) -> String {
    let rows: String = rows
        .map(|(name, value)| {
            format!(
                "<tr><th>{}</th><td>{}</td></tr>\n",
                shown(name),
                shown(value)
            )
        })
        .collect();
    format!("<h3>{heading}</h3>\n<table>\n{rows}</table>\n")
}

fn summary(view: &EndpointView) -> String {
    let terminator = view.terminator.as_ref().map_or_else(
        || view.unidentified_note.clone().unwrap_or_default(),
        |found| {
            let evidence = found.evidence.join(", ");
            format!(
                "matches {} ({}), evidence: {evidence}",
                found.provider, found.kind
            )
        },
    );
    let origin = view
        .terminator
        .as_ref()
        .and_then(|t| t.origin_note.as_ref());
    let client_auth = view
        .client_auth_requested
        .then_some("the server asked for a client certificate");
    let rows = [
        ("client negotiates", view.negotiated.as_deref()),
        ("terminator", Some(terminator.as_str())),
        ("origin not measured", origin.map(String::as_str)),
        ("client authentication", client_auth),
    ];
    table(
        "Summary",
        rows.into_iter()
            .filter_map(|(name, value)| value.map(|v| (name, v))),
    )
}

fn finding(found: &EndpointFinding) -> String {
    let note = if found.note.is_empty() {
        String::new()
    } else {
        format!("<br>{}", shown(&found.note))
    };
    format!(
        "<li><strong>{}</strong> ({}): {}{note}</li>\n",
        shown(&found.class),
        shown(found.severity),
        shown(&found.fix)
    )
}

fn findings(view: &EndpointView) -> String {
    let items: String = view
        .findings
        .iter()
        .chain(&view.certificate_finding)
        .map(finding)
        .collect();
    if items.is_empty() {
        return "<h3>Findings</h3>\n<p>undetermined</p>\n".to_string();
    }
    format!("<h3>Findings</h3>\n<ul>\n{items}</ul>\n")
}

fn answers(view: &EndpointView) -> String {
    let groups = view.groups.iter().map(|(n, a)| (n.as_str(), a.as_str()));
    let versions = view.versions.iter().copied();
    let rsa = std::iter::once(("RSA key transport", view.rsa_key_transport));
    table("Key exchange groups", groups) + &table("Protocol", versions.chain(rsa))
}

/// The certificate lines of the text report, as preformatted text.
fn certificates(view: &EndpointView) -> String {
    let lines: Vec<String> = certificate_lines(view)
        .iter()
        .map(|line| shown(line))
        .collect();
    if lines.is_empty() {
        return String::new();
    }
    format!("<h3>Certificates</h3>\n<pre>{}</pre>\n", lines.join("\n"))
}
