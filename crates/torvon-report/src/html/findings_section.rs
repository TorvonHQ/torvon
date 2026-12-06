//! Section 4: every listed finding in one table, under a heading per severity.

use torvon_cbom::{Context, Primitive, Severity};

use super::escape::shown;
use super::pqc_mark;
use super::severity_class::{color, label, word};
use super::thousands::thousands;
use crate::model::{FindingView, Report};

const COLUMNS: usize = 10;

/// The index of a severity, in the order of [`Severity::ALL`], which names its heading in the page.
fn index_of(severity: Severity) -> usize {
    severity as usize
}

fn key_cell(key_size: Option<u32>) -> String {
    key_size.map_or_else(
        || "<td class=\"n dim\">&ndash;</td>".to_string(),
        |bits| format!("<td class=\"n\">{}</td>", thousands(u64::from(bits))),
    )
}

fn primitive_cell(primitive: Primitive) -> String {
    if primitive == Primitive::Unknown {
        "<td class=\"dim\">&ndash;</td>".to_string()
    } else {
        format!("<td>{}</td>", primitive.as_str())
    }
}

fn location_cell(finding: &FindingView) -> String {
    let line = finding
        .line
        .map_or_else(String::new, |line| format!(":{line}"));
    format!("<td class=\"mono\">{}{line}</td>", shown(&finding.file))
}

fn row(finding: &FindingView) -> String {
    let context = match finding.context {
        Context::Main => "main",
        Context::Test => "test",
    };
    format!(
        "<tr><td>{severity}</td>{pqc}<td class=\"mono\">{rule}</td>{location}<td>{asset}</td>{primitive}\
         <td class=\"mono\">{algorithm}</td>{key}<td><span class=\"tag\">{context}</span></td>\
         <td class=\"rec\">{recommendation}</td></tr>\n",
        severity = word(finding.severity),
        pqc = pqc_mark::cell(finding.pqc, finding.family, finding.track, finding.status),
        rule = shown(&finding.rule),
        location = location_cell(finding),
        asset = finding.asset.as_str(),
        primitive = primitive_cell(finding.primitive),
        algorithm = shown(&finding.algorithm),
        key = key_cell(finding.key_size),
        recommendation = shown(&finding.recommendation),
    )
}

fn bucket_row(severity: Severity, listed: usize) -> String {
    format!(
        "<tr class=\"bucket\"><td colspan=\"{COLUMNS}\" id=\"severity-{index}\"><i class=\"dot c-{class}\"></i>{label} \
         <span class=\"dim\">&middot; {listed} listed</span></td></tr>\n",
        index = index_of(severity),
        class = color(severity),
        label = label(severity),
        listed = thousands(listed as u64),
    )
}

/// Rows in report order, with a heading row each time the severity changes.
fn rows(findings: &[FindingView]) -> String {
    let mut out = String::new();
    let mut start = 0;
    while start < findings.len() {
        let severity = findings[start].severity;
        let len = findings[start..]
            .iter()
            .take_while(|finding| finding.severity == severity)
            .count();
        out.push_str(&bucket_row(severity, len));
        out.extend(findings[start..start + len].iter().map(row));
        start += len;
    }
    out
}

fn jump_links(findings: &[FindingView]) -> String {
    let links: String = Severity::ALL
        .iter()
        .filter_map(|severity| {
            let count = findings.iter().filter(|f| f.severity == *severity).count();
            (count > 0).then(|| {
                format!(
                    "<a href=\"#severity-{}\">{} {}</a>",
                    index_of(*severity),
                    severity.as_str(),
                    thousands(count as u64)
                )
            })
        })
        .collect();
    format!("<div class=\"jump\">{links}</div>\n")
}

/// Section 4.
pub(super) fn findings(report: &Report) -> String {
    format!(
        "<section id=\"section-4\" aria-label=\"Findings\">\n<h2>Findings</h2>\n{jump}\
         <div class=\"panel findings-scroll\" tabindex=\"0\" role=\"region\" aria-label=\"Findings list\">\n<table>\n\
         <thead><tr><th>Severity</th><th>PQC</th><th>Rule</th><th>Location</th><th>Asset</th><th>Primitive</th><th>Algorithm</th>\
         <th class=\"n\">Key</th><th>Context</th><th>Recommendation</th></tr></thead>\n<tbody>\n{rows}</tbody>\n</table>\n</div>\n</section>\n",
        jump = jump_links(&report.findings),
        rows = rows(&report.findings),
    )
}
