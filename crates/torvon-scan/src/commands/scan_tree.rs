//! The scan of one tree: walks it, prepares the rules of the languages found and reads the
//! files. Also turns the limit flags into the values the crates below take.

use std::io;
use std::time::Instant;

use super::progress_choice::ascii_console;
use crate::args::scan_repo::ScanRepoArgs;
use crate::byte_size::parse_byte_size;
use crate::cli_error::CliError;
use crate::duration_text::parse_duration;
use crate::repo_spinner::RepoSpinner;
use crate::verbose;
use torvon_detect::{
    skip_naming, Detector, Limits, NoProgress, ScanOptions, ScanOutcome, ScanProgress,
    TreeSitterDetector,
};
use torvon_rules::{Language, RuleSet};
use torvon_vfs::{DirectorySource, ExcludeSet, FileSource, WalkLimits};

/// What a scan found, with what it took.
pub(super) struct Scanned {
    pub(super) outcome: ScanOutcome,
    pub(super) found: usize,
    pub(super) times: verbose::Times,
}

/// Walks the tree, prepares the rules of the languages found and reads the files, showing its
/// stages when `spinner`. The line is erased when this returns.
pub(super) fn scan_tree(
    args: &ScanRepoArgs,
    rules: &dyn RuleSet,
    spinner: bool,
) -> Result<Scanned, CliError> {
    let walk = walk_limits(args)?;
    let excludes = exclude_set(args)?;
    let options = scan_options(args)?;
    let spinner = spinner.then(|| RepoSpinner::new(io::stderr(), ascii_console()));
    let progress: &dyn ScanProgress = match &spinner {
        Some(spinner) => spinner,
        None => &NoProgress,
    };
    let started = Instant::now();
    let source = DirectorySource::open_naming(&args.path, walk, &excludes, skip_naming()).map_err(
        |error| CliError::Input {
            file: args.path.display().to_string(),
            cause: error.into(),
        },
    )?;
    let walked = started.elapsed();
    let found = source.files().len();
    progress.files_found(found);
    let detector =
        TreeSitterDetector::for_source(rules, &source, &options, progress).map_err(|error| {
            CliError::Catalogue {
                first: error.to_string(),
            }
        })?;
    let prepared = started.elapsed();
    let outcome = detector
        .scan_with_progress(&source, &options, progress)
        .map_err(|error| CliError::Scan {
            reason: error.to_string(),
        })?;
    let total = started.elapsed();
    let times = verbose::Times {
        walk: walked,
        prepare: prepared.saturating_sub(walked),
        read: total.saturating_sub(prepared),
        total,
    };
    Ok(Scanned {
        outcome,
        found,
        times,
    })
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
