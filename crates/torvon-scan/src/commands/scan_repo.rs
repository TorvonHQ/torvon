//! `torvon scan repo`: composes the pieces. Opens the source, builds the detector, scans,
//! writes the CBOM and reports. The detection, the policy and the files are in the crates
//! below; nothing here decides what a finding is.

use std::io;
use std::time::Instant;

use super::{progress_choice, report_destination, report_render, scan_summary_line};
use crate::args::scan_repo::ScanRepoArgs;
use crate::byte_size::parse_byte_size;
use crate::cli_error::CliError;
use crate::duration_text::parse_duration;
use crate::exit_status::ExitStatus;
use crate::run_stamp;
use crate::stream_writer::write_line;
use crate::version_line;
use torvon_detect::{skip_naming, Detector, Limits, ScanOptions, ScanSummary, TreeSitterDetector};
use torvon_rules::{Language, RuleSet};
use torvon_vfs::{DirectorySource, ExcludeSet, FileSource, WalkLimits};

/// Runs `scan repo`.
pub fn run(args: &ScanRepoArgs, quiet: bool, rules: &dyn RuleSet) -> Result<ExitStatus, CliError> {
    let started = Instant::now();
    report_destination::require_delivered(&args.format)?;
    let walk = walk_limits(args)?;
    let excludes = exclude_set(args)?;
    let options = scan_options(args)?;
    let progress = progress_choice::progress_sink(args.verbose && !quiet);
    progress.rules_loaded(rules.catalogue_len());
    progress.walk_started();
    let source = DirectorySource::open_naming(&args.path, walk, &excludes, skip_naming()).map_err(
        |error| CliError::Input {
            file: args.path.display().to_string(),
            cause: error.into(),
        },
    )?;
    let detector = TreeSitterDetector::new(rules).map_err(|error| CliError::Catalogue {
        first: error.to_string(),
    })?;
    progress.files_found(source.files().len());
    let outcome = detector
        .scan_with_progress(&source, &options, progress.as_ref())
        .map_err(|error| CliError::Scan {
            reason: error.to_string(),
        })?;
    let stamp = run_stamp::for_this_run(
        std::env::var("SOURCE_DATE_EPOCH").ok().as_deref(),
        env!("CARGO_PKG_VERSION"),
    )?;
    let tool = version_line::tool_line(rules.catalogue_len());
    let requested = report_render::Requested {
        formats: &args.format,
        sarif_inventory: args.sarif_inventory,
    };
    let rendered = report_render::render_all(requested, &outcome, &stamp, rules, &tool)?;
    for name in report_destination::deliver(&rendered, args.out.as_deref(), &mut io::stdout())? {
        progress.output_written(name);
    }
    if !quiet {
        report(&outcome.summary, started.elapsed());
    }
    Ok(exit_status(&outcome.summary, args))
}

fn exit_status(summary: &ScanSummary, args: &ScanRepoArgs) -> ExitStatus {
    if summary.gate(args.fail_on.threshold(), args.strict) {
        ExitStatus::GateTripped
    } else {
        ExitStatus::Completed
    }
}

/// Prints the empty-scan warning and the summary on standard error. A failure to print is
/// ignored: the CBOM has already been delivered.
fn report(summary: &ScanSummary, elapsed: std::time::Duration) {
    let mut stderr = io::stderr();
    if summary.files_searched() == 0 {
        let _ = write_line(&mut stderr, scan_summary_line::EMPTY_SCAN_WARNING);
    }
    for line in scan_summary_line::lines(summary, elapsed) {
        let _ = write_line(&mut stderr, &line);
    }
}

fn scan_options(args: &ScanRepoArgs) -> Result<ScanOptions, CliError> {
    let time = parse_duration(&args.file_timeout).ok_or_else(|| {
        CliError::usage("--file-timeout", "not a duration")
            .with_hint("use a whole number and a unit, for example 500ms, 5s or 2m")
    })?;
    let matches = usize::try_from(args.max_matches)
        .ok()
        .filter(|count| *count > 0)
        .ok_or_else(|| CliError::usage("--max-matches", "must be at least 1"))?;
    Ok(ScanOptions {
        languages: args.lang.iter().map(|lang| Language::from(*lang)).collect(),
        limits: Limits { time, matches },
        threads: None,
    })
}

fn walk_limits(args: &ScanRepoArgs) -> Result<WalkLimits, CliError> {
    let max_file_size = parse_byte_size(&args.max_file_size).ok_or_else(|| {
        CliError::usage("--max-file-size", "not a size")
            .with_hint("use a number and a unit, for example 512KiB, 2MiB or 100B")
    })?;
    Ok(WalkLimits {
        max_file_size,
        max_depth: usize::try_from(args.max_depth).unwrap_or(usize::MAX),
    })
}

fn exclude_set(args: &ScanRepoArgs) -> Result<ExcludeSet, CliError> {
    ExcludeSet::new(
        !args.no_default_excludes,
        &args.exclude,
        args.out.as_deref(),
    )
    .map_err(|_| bad_glob_error(&args.exclude))
}

/// Names the first glob that does not compile. Runs only on the error path.
fn bad_glob_error(globs: &[String]) -> CliError {
    let culprit = ExcludeSet::first_invalid(globs);
    let error = CliError::usage("--exclude <GLOB>", "not a valid glob");
    match culprit {
        Some(glob) => error.with_hint(format!("check the pattern: {glob}")),
        None => error,
    }
}

#[cfg(test)]
mod tests {
    use super::{scan_options, walk_limits};
    use crate::args::{Cli, Command, ScanSource};
    use clap::Parser;
    use torvon_detect::Limits;
    use torvon_vfs::WalkLimits;

    fn parse(extra: &[&str]) -> crate::args::scan_repo::ScanRepoArgs {
        let mut arguments = vec!["torvon", "scan", "repo", "."];
        arguments.extend_from_slice(extra);
        let cli = Cli::try_parse_from(arguments).expect("valid arguments");
        let Command::Scan {
            source: ScanSource::Repo(args),
        } = cli.command
        else {
            unreachable!("the arguments name scan repo");
        };
        args
    }

    #[test]
    fn flag_defaults_match_the_library_defaults() {
        let args = parse(&[]);
        assert_eq!(walk_limits(&args).expect("limits"), WalkLimits::default());
        assert_eq!(
            scan_options(&args).expect("options").limits,
            Limits::default()
        );
    }

    #[test]
    fn the_limit_flags_are_read_and_bad_values_are_refused() {
        let args = parse(&["--file-timeout", "500ms", "--max-matches", "7"]);
        let options = scan_options(&args).expect("options");
        assert_eq!(options.limits.time.as_millis(), 500);
        assert_eq!(options.limits.matches, 7);
        for bad in [["--file-timeout", "fast"], ["--file-timeout", "0s"]] {
            assert!(scan_options(&parse(&bad)).is_err(), "{bad:?}");
        }
        assert!(scan_options(&parse(&["--max-matches", "0"])).is_err());
    }
}
