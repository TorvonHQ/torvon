//! The HTML report of an endpoint scan: one self-contained page, no script, nothing fetched.
//! Every value from a server goes through [`crate::html::escape::shown`].

// The page is built from many small formatted pieces.
#![allow(clippy::format_collect)]

mod chain;
mod not_measured;
mod rules;
mod summary;
mod target;

use torvon_cbom::Severity;

use super::model::EndpointReport;
use super::{overview, EndpointReporter};
use crate::error::ReportError;

const HEAD: &str = concat!(
    "<!doctype html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n",
    "<meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; style-src 'unsafe-inline'\">\n",
    "<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n",
    "<title>Torvon Scan: endpoints</title>\n<style>\n",
    include_str!("style.css"),
    "</style>\n</head>\n<body>\n"
);

/// The HTML report.
#[derive(Debug, Clone, Copy)]
pub struct EndpointHtmlReporter;

impl EndpointReporter for EndpointHtmlReporter {
    fn render(&self, report: &EndpointReport) -> Result<String, ReportError> {
        let ordered = overview::ordered(&report.targets);
        let targets: String = ordered
            .iter()
            .enumerate()
            .map(|(index, view)| target::section(index + 1, view))
            .collect();
        Ok(format!(
            "{HEAD}{}{}{}{targets}{}</body>\n</html>\n",
            summary::header(&report.run, &ordered),
            summary::summary_table(&ordered),
            rules::findings(&ordered),
            not_measured::section(&ordered)
        ))
    }
}

/// A table with a header row. The cells are markup: the caller escapes the values.
fn table(headings: &[&str], rows: &[Vec<String>]) -> String {
    let head: String = headings.iter().map(|h| format!("<th>{h}</th>")).collect();
    let body: String = rows
        .iter()
        .map(|cells| {
            let cells: String = cells.iter().map(|c| format!("<td>{c}</td>")).collect();
            format!("<tr>{cells}</tr>\n")
        })
        .collect();
    format!("<div class=\"wide\"><table>\n<tr>{head}</tr>\n{body}</table></div>\n")
}

/// The severity as a word, colored by its class.
fn severity(severity: Severity) -> String {
    let word = severity.as_str();
    format!("<span class=\"{word}\">{word}</span>")
}
