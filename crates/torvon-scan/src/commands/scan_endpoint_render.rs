//! Renders the requested formats of an endpoint scan in memory, before any file is touched.

use std::fmt::Display;
use std::io;

use super::report_render::RenderedFile;
use crate::args::scan_endpoint::EndpointFormat;
use crate::cli_error::CliError;
use crate::run_stamp;
use crate::stream_writer::write_line;
use torvon_cbom::{to_cbom_json, BuildStamp};
use torvon_detect::contract_severity;
use torvon_endpoint::{findings_of, to_cbom, GroupTable, ProbeResult, Taxonomy};
use torvon_report::{
    EndpointHtmlReporter, EndpointJsonReporter, EndpointReport, EndpointReporter,
    EndpointTextReporter, RunFacts,
};
use torvon_vfs::OutputFile;

fn scan_error(error: impl Display) -> CliError {
    CliError::Scan {
        reason: error.to_string(),
    }
}

/// What the renderers need to know about the run.
pub struct RenderOptions<'a> {
    /// The formats asked for.
    pub formats: &'a [EndpointFormat],
    /// Whether the text report may carry ANSI color.
    pub color: bool,
    /// `--summary`.
    pub summary_only: bool,
    /// The exit code of the run.
    pub exit_code: u8,
    /// The `--fail-on` value.
    pub fail_on: &'static str,
    /// Whether `--strict` made the run exit 1.
    pub strict_failed: bool,
}

/// The stamp the CBOM and the HTML page share. Built only for them, so that the other formats
/// do not fail on a bad `SOURCE_DATE_EPOCH`.
fn stamp_of(formats: &[EndpointFormat]) -> Result<Option<BuildStamp>, CliError> {
    let dated = [EndpointFormat::Cbom, EndpointFormat::Html];
    if !dated.iter().any(|format| formats.contains(format)) {
        return Ok(None);
    }
    run_stamp::for_this_run(
        std::env::var("SOURCE_DATE_EPOCH").ok().as_deref(),
        env!("CARGO_PKG_VERSION"),
    )
    .map(Some)
}

/// Every distinct requested format as its file content, in a fixed order.
pub fn render_all(
    options: &RenderOptions<'_>,
    results: &[ProbeResult],
    table: &GroupTable,
    taxonomy: &Taxonomy,
    tool: String,
) -> Result<Vec<RenderedFile>, CliError> {
    let stamp = stamp_of(options.formats)?;
    let mut rendered = Vec::new();
    if let Some(stamp) = stamp
        .as_ref()
        .filter(|_| options.formats.contains(&EndpointFormat::Cbom))
    {
        let content = to_cbom(results, table, taxonomy).map_err(scan_error)?;
        rendered.push(RenderedFile {
            file: OutputFile::CbomJson,
            text: to_cbom_json(&content, stamp).map_err(scan_error)?,
        });
    }
    let run = RunFacts {
        tool_version: env!("CARGO_PKG_VERSION"),
        tool,
        timestamp: stamp.map(|stamp| stamp.timestamp().to_string()),
        exit_code: options.exit_code,
        fail_on: options.fail_on,
        strict_failed: options.strict_failed,
    };
    let report = EndpointReport::build(results, table, taxonomy, run);
    rendered.extend(reports(options, &report)?);
    Ok(rendered)
}

/// The requested formats other than the CBOM.
fn reports(
    options: &RenderOptions<'_>,
    report: &EndpointReport,
) -> Result<Vec<RenderedFile>, CliError> {
    let text = EndpointTextReporter {
        color: options.color,
        summary_only: options.summary_only,
    };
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
        (EndpointFormat::Text, OutputFile::ReportText, &text),
    ];
    reporters
        .into_iter()
        .filter(|(format, _, _)| options.formats.contains(format))
        .map(|(_, file, reporter)| {
            let text = reporter.render(report).map_err(scan_error)?;
            Ok(RenderedFile { file, text })
        })
        .collect()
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
        // `Severity` is declared most severe first.
        findings_of(result, table, taxonomy)
            .by_severity()
            .iter()
            .any(|class| class.severity <= limit)
    })
}
