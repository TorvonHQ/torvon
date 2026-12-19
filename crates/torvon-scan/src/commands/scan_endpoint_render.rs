//! Renders the requested formats of an endpoint scan in memory, before any file is touched.

use std::fmt::Display;
use std::io;

use super::report_render::RenderedFile;
use crate::args::scan_endpoint::EndpointFormat;
use crate::cli_error::CliError;
use crate::run_stamp;
use crate::stream_writer::write_line;
use torvon_cbom::to_cbom_json;
use torvon_detect::contract_severity;
use torvon_endpoint::{findings_of, to_cbom, GroupTable, ProbeResult, Taxonomy};
use torvon_report::{
    EndpointHtmlReporter, EndpointJsonReporter, EndpointReport, EndpointReporter,
    EndpointTextReporter,
};
use torvon_vfs::OutputFile;

fn scan_error(error: impl Display) -> CliError {
    CliError::Scan {
        reason: error.to_string(),
    }
}

/// Every distinct requested format as its file content, in a fixed order.
pub fn render_all(
    formats: &[EndpointFormat],
    results: &[ProbeResult],
    table: &GroupTable,
    taxonomy: &Taxonomy,
) -> Result<Vec<RenderedFile>, CliError> {
    let report = EndpointReport::build(results, table, taxonomy);
    let mut rendered = Vec::new();
    if formats.contains(&EndpointFormat::Cbom) {
        let content = to_cbom(results, table, taxonomy).map_err(scan_error)?;
        let stamp = run_stamp::for_this_run(
            std::env::var("SOURCE_DATE_EPOCH").ok().as_deref(),
            env!("CARGO_PKG_VERSION"),
        )?;
        rendered.push(RenderedFile {
            file: OutputFile::CbomJson,
            text: to_cbom_json(&content, &stamp).map_err(scan_error)?,
        });
    }
    let reporters: [(EndpointFormat, OutputFile, &dyn EndpointReporter); 3] = [
        (
            EndpointFormat::Json,
            OutputFile::FindingsJson,
            &EndpointJsonReporter,
        ),
        (
            EndpointFormat::Html,
            OutputFile::ReportHtml,
            &EndpointHtmlReporter,
        ),
        (
            EndpointFormat::Text,
            OutputFile::ReportText,
            &EndpointTextReporter,
        ),
    ];
    for (format, file, reporter) in reporters {
        if formats.contains(&format) {
            let text = reporter.render(&report).map_err(scan_error)?;
            rendered.push(RenderedFile { file, text });
        }
    }
    Ok(rendered)
}

/// How many targets were measured, on standard error. A failure to print is ignored.
pub fn summary(results: &[ProbeResult]) {
    let measured = results.iter().filter(|r| r.status.is_measured()).count();
    let line = format!(
        "targets: {} measured, {} not measured",
        measured,
        results.len() - measured
    );
    let _ = write_line(&mut io::stderr(), &line);
}

/// Whether any target has a finding at least as severe as `threshold`.
pub fn has_finding_at_least(
    results: &[ProbeResult],
    table: &GroupTable,
    taxonomy: &Taxonomy,
    threshold: torvon_rules::Severity,
) -> bool {
    let limit = contract_severity(threshold);
    results.iter().any(|result| {
        let found = findings_of(result, table, taxonomy);
        // `Severity` is declared most severe first.
        found
            .key_exchange
            .into_iter()
            .chain(found.certificate)
            .any(|class| class.severity <= limit)
    })
}
