//! `torvon scan repo`: composes the pieces. Opens the source, builds the detector, scans,
//! writes the CBOM and reports. The detection, the policy and the files are in the crates
//! below; nothing here decides what a finding is.

use std::io;
use std::time::{Duration, Instant};

use super::output_format::Closing;
use super::progress_choice::of_run;
use super::scan_tree::{scan_tree, Scanned};
use super::{full_report_hint, output_format, report_destination, report_render};
use super::{report_render::RenderedFile, scan_summary_line};
use crate::args::choices::Format;
use crate::args::scan_repo::ScanRepoArgs;
use crate::cli_error::CliError;
use crate::exit_status::ExitStatus;
use crate::run_stamp;
use crate::stream_writer::write_line;
use crate::verbose;
use crate::version_line;
use torvon_detect::{ScanOutcome, ScanSummary};
use torvon_report::TextReporter;
use torvon_rules::RuleSet;

/// Runs `scan repo`. `color` says whether standard output may carry ANSI color.
pub fn run(
    args: &ScanRepoArgs,
    quiet: bool,
    rules: &dyn RuleSet,
    color: bool,
) -> Result<ExitStatus, CliError> {
    let started = Instant::now();
    let choice = of_run(args.verbose, quiet);
    let scanned = scan_tree(args, rules, choice.spinner)?;
    if choice.lines {
        explain(&scanned, rules.catalogue_len());
    }
    // Decided before rendering: the text report states it.
    let status = exit_status(&scanned.outcome.summary, args);
    let destination = output_format::Destination::of_run(args.out.is_some());
    let formats = output_format::resolve(&args.format, destination, Format::Text, Format::Cbom);
    let text = text_reporter(args, &scanned.outcome.summary, status, color);
    let rendered = render(args, &formats, &scanned.outcome, rules, &text)?;
    let names = report_destination::deliver(&rendered, args.out.as_deref(), &mut io::stdout())?;
    if choice.lines {
        write_lines(names.into_iter().map(verbose::repo::wrote));
    }
    if !quiet {
        let text = formats.contains(&Format::Text);
        match output_format::closing(args.format.is_empty(), destination.out, text) {
            Closing::Hint => write_lines([full_report_hint::line(args)]),
            Closing::Counts => summarize(&scanned.outcome.summary, started.elapsed()),
            Closing::Nothing => {}
        }
    }
    Ok(status)
}

fn explain(scanned: &Scanned, rules: usize) {
    write_lines(verbose::repo::lines(&verbose::repo::Facts {
        found: scanned.found,
        rules,
        summary: &scanned.outcome.summary,
        detail: &scanned.outcome.detail,
        prepared: &scanned.outcome.rules,
        times: scanned.times,
    }));
}

fn text_reporter(
    args: &ScanRepoArgs,
    summary: &ScanSummary,
    status: ExitStatus,
    color: bool,
) -> TextReporter {
    TextReporter {
        tool_version: env!("CARGO_PKG_VERSION"),
        // A file holds no escape codes.
        color: color && args.out.is_none(),
        exit_code: status.byte(),
        fail_on: args.fail_on.word(),
        strict_failed: args.strict && summary.strict_incomplete > 0,
    }
}

fn render(
    args: &ScanRepoArgs,
    formats: &[Format],
    outcome: &ScanOutcome,
    rules: &dyn RuleSet,
    text: &TextReporter,
) -> Result<Vec<RenderedFile>, CliError> {
    let stamp = run_stamp::for_this_run(
        std::env::var("SOURCE_DATE_EPOCH").ok().as_deref(),
        env!("CARGO_PKG_VERSION"),
    )?;
    let tool = version_line::tool_line(rules.catalogue_len());
    let requested = report_render::Requested {
        formats,
        sarif_inventory: args.sarif_inventory,
        text,
    };
    report_render::render_all(requested, outcome, &stamp, rules, &tool)
}

fn exit_status(summary: &ScanSummary, args: &ScanRepoArgs) -> ExitStatus {
    if summary.gate(args.fail_on.threshold(), args.strict) {
        ExitStatus::GateTripped
    } else {
        ExitStatus::Completed
    }
}

/// Writes to standard error. A failure is ignored: it changes no result.
fn write_lines(lines: impl IntoIterator<Item = String>) {
    let mut stderr = io::stderr().lock();
    for line in lines {
        let _ = write_line(&mut stderr, &line);
    }
}

/// The empty-scan warning and the summary line.
fn summarize(summary: &ScanSummary, elapsed: Duration) {
    if summary.files_searched() == 0 {
        write_lines([scan_summary_line::EMPTY_SCAN_WARNING.to_string()]);
    }
    write_lines(scan_summary_line::lines(summary, elapsed));
}
