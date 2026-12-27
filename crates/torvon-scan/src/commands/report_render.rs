//! Renders every requested format in memory, before any file is touched.

use std::fmt::Display;

use crate::args::choices::Format;
use crate::cli_error::CliError;
use torvon_cbom::{to_cbom_json, BuildStamp};
use torvon_detect::ScanOutcome;
use torvon_report::{
    FindingsJsonReporter, HtmlReporter, Report, ReportInput, Reporter, SarifReporter,
};
use torvon_rules::RuleSet;
use torvon_vfs::OutputFile;

/// One output file and its whole content.
#[derive(Debug, PartialEq, Eq)]
pub struct RenderedFile {
    /// The fixed file the text belongs to.
    pub file: OutputFile,
    /// The complete document.
    pub text: String,
}

/// The file a format is written to.
const fn file_of(format: Format) -> OutputFile {
    match format {
        Format::Cbom => OutputFile::CbomJson,
        Format::Json => OutputFile::FindingsJson,
        Format::Html => OutputFile::ReportHtml,
        Format::Sarif => OutputFile::Sarif,
        Format::Text => OutputFile::ReportText,
    }
}

/// The reporter of a file that needs nothing from the run. The CBOM has its own writer in
/// `torvon-cbom`, and the text report states how the run ended.
fn reporter_of(file: OutputFile, sarif_inventory: bool) -> Option<&'static dyn Reporter> {
    match file {
        OutputFile::CbomJson | OutputFile::ReportText => None,
        OutputFile::FindingsJson => Some(&FindingsJsonReporter),
        OutputFile::ReportHtml => Some(&HtmlReporter),
        OutputFile::Sarif if sarif_inventory => Some(&SarifReporter {
            include_inventory: true,
        }),
        OutputFile::Sarif => Some(&SarifReporter {
            include_inventory: false,
        }),
    }
}

fn scan_error(error: impl Display) -> CliError {
    CliError::Scan {
        reason: error.to_string(),
    }
}

fn render_one(
    file: OutputFile,
    outcome: &ScanOutcome,
    stamp: &BuildStamp,
    report: Option<&Report>,
    requested: Requested<'_>,
) -> Result<RenderedFile, CliError> {
    let reporter: Option<&dyn Reporter> = match file {
        OutputFile::ReportText => Some(requested.text),
        _ => reporter_of(file, requested.sarif_inventory),
    };
    let text = match (reporter, report) {
        (Some(reporter), Some(report)) => reporter.render(report).map_err(scan_error)?,
        (Some(_), None) => return Err(scan_error("the report was not built")),
        (None, _) => to_cbom_json(&outcome.content, stamp).map_err(scan_error)?,
    };
    Ok(RenderedFile { file, text })
}

/// What the command line asked to be written.
#[derive(Clone, Copy)]
pub struct Requested<'a> {
    /// The formats, as given, repeats included.
    pub formats: &'a [Format],
    /// Whether the SARIF file lists the inventory too.
    pub sarif_inventory: bool,
    /// The text report, with what it says about the run.
    pub text: &'a dyn Reporter,
}

/// Every distinct requested format as its file content, in the fixed order of the output list.
/// The report model is built only when a format other than the CBOM asks for it.
pub fn render_all(
    requested: Requested<'_>,
    outcome: &ScanOutcome,
    stamp: &BuildStamp,
    rules: &dyn RuleSet,
    tool: &str,
) -> Result<Vec<RenderedFile>, CliError> {
    let wanted: Vec<OutputFile> = OutputFile::ALL
        .into_iter()
        .filter(|file| {
            requested
                .formats
                .iter()
                .any(|format| file_of(*format) == *file)
        })
        .collect();
    let report = if wanted.iter().any(|file| *file != OutputFile::CbomJson) {
        let input = ReportInput {
            content: &outcome.content,
            summary: &outcome.summary,
            rules,
            tool,
        };
        Some(Report::build(&input).map_err(scan_error)?)
    } else {
        None
    };
    wanted
        .into_iter()
        .map(|file| render_one(file, outcome, stamp, report.as_ref(), requested))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{file_of, reporter_of};
    use crate::args::choices::Format;
    use torvon_vfs::OutputFile;

    #[test]
    fn every_file_but_the_cbom_and_the_text_report_has_a_reporter_of_its_own() {
        assert_eq!(file_of(Format::Text), OutputFile::ReportText);
        for file in OutputFile::ALL {
            assert_eq!(
                reporter_of(file, false).is_none(),
                matches!(file, OutputFile::CbomJson | OutputFile::ReportText)
            );
        }
    }
}
