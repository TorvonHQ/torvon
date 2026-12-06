//! The page around the sections: head, navbar, the zero-files notice and the title.

use super::escape::shown;
use super::thousands::thousands;
use crate::model::Report;

const STYLE: &str = include_str!("style.css");

/// The `Content-Security-Policy` of the page: no source of any kind except inline style, no base
/// address and no form target.
const POLICY: &str =
    "default-src 'none'; style-src 'unsafe-inline'; base-uri 'none'; form-action 'none'";

fn navbar(report: &Report) -> String {
    let mut links = vec![
        "<a href=\"#section-0\">Post-quantum</a>".to_string(),
        "<a href=\"#section-1\">Summary</a>".to_string(),
        "<a href=\"#section-2\">Coverage</a>".to_string(),
    ];
    if !report.findings.is_empty() {
        links.push(format!(
            "<a href=\"#section-3\">Groups<span class=\"count\">{}</span></a>",
            thousands(report.groups.len() as u64)
        ));
        links.push(format!(
            "<a href=\"#section-4\">Findings<span class=\"count\">{}</span></a>",
            thousands(report.findings.len() as u64)
        ));
    }
    if !report.libraries.is_empty() {
        links.push(format!(
            "<a href=\"#section-5\">Libraries<span class=\"count\">{}</span></a>",
            thousands(report.libraries.len() as u64)
        ));
    }
    format!(
        "<nav class=\"navbar\" aria-label=\"Sections\">\n<span class=\"brand\"><span>Torvon</span></span>\n{}\n<span class=\"tool\">{}</span>\n</nav>\n",
        links.join("\n"),
        shown(&report.tool)
    )
}

fn zero_files_notice(report: &Report) -> &'static str {
    if report.coverage.files_analyzed == 0 && !report.libraries.is_empty() {
        "<p class=\"notice\"><span>No source file was analyzed.</span> Dependency manifests were read. Libraries from the built-in list that they declare, or that a lock file lists, are shown below. This is not an analysis of source code. Source files may have been skipped or excluded; see the skipped counters under Coverage.</p>
"
    } else if report.coverage.files_analyzed == 0 {
        "<p class=\"notice\"><span>No source file was analyzed.</span> The path may be wrong, the language selection may exclude every file, or every file was skipped. The skipped counters are under Coverage.</p>\n"
    } else {
        ""
    }
}

/// The whole document around `sections`.
pub(super) fn document(report: &Report, sections: &str) -> String {
    format!(
        "<!doctype html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
         <meta http-equiv=\"Content-Security-Policy\" content=\"{POLICY}\">\n\
         <title>Torvon report</title>\n<style>\n{STYLE}</style>\n</head>\n<body>\n{nav}<main>\n\
         {notice}<h1>Scan result</h1>\n{sections}</main>\n</body>\n</html>\n",
        nav = navbar(report),
        notice = zero_files_notice(report),
    )
}
