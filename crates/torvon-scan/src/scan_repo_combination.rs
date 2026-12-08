//! Checks that the options of `scan repo` make sense together.

use crate::args::scan_repo::ScanRepoArgs;
use crate::cli_error::CliError;

/// Several different formats need `--out`: only one result can go to stdout.
pub fn require_out_for_several_formats(args: &ScanRepoArgs) -> Result<(), CliError> {
    let first = args.format.first();
    let several = args.format.iter().any(|format| Some(format) != first);
    if several && args.out.is_none() {
        return Err(
            CliError::usage("--out is required when more than one --format is given", "")
                .with_hint("add --out <DIR>, or choose a single --format to print to stdout"),
        );
    }
    Ok(())
}

/// `-v` and `-q` ask for opposite things on the command line. The environment form
/// `TORVON_VERBOSE` is not checked here: `-q` wins over it.
pub fn refuse_verbose_with_quiet(verbose: bool, quiet: bool) -> Result<(), CliError> {
    if verbose && quiet {
        return Err(CliError::usage("--verbose cannot be used with --quiet", "")
            .with_hint("remove -v/--verbose or -q/--quiet"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{refuse_verbose_with_quiet, require_out_for_several_formats};
    use crate::args::choices::{FailOn, Format};
    use crate::args::scan_repo::ScanRepoArgs;
    use std::path::PathBuf;

    fn args(format: Vec<Format>, out: Option<&str>) -> ScanRepoArgs {
        ScanRepoArgs {
            path: PathBuf::from("."),
            format,
            out: out.map(PathBuf::from),
            fail_on: FailOn::None,
            lang: Vec::new(),
            exclude: Vec::new(),
            no_default_excludes: false,
            max_file_size: "2MiB".to_string(),
            max_depth: 32,
            file_timeout: "5s".to_string(),
            max_matches: 10_000,
            sarif_inventory: false,
            strict: false,
            verbose: false,
        }
    }

    #[test]
    fn verbose_and_quiet_together_are_refused_naming_both() {
        let error = refuse_verbose_with_quiet(true, true)
            .expect_err("conflict")
            .to_string();
        assert!(
            error.contains("--verbose") && error.contains("--quiet"),
            "{error}"
        );
        for (verbose, quiet) in [(true, false), (false, true), (false, false)] {
            assert!(refuse_verbose_with_quiet(verbose, quiet).is_ok());
        }
    }

    #[test]
    fn one_format_needs_no_out() {
        assert!(require_out_for_several_formats(&args(vec![Format::Cbom], None)).is_ok());
    }

    #[test]
    fn repeated_same_format_counts_as_one() {
        let repeated = args(vec![Format::Cbom, Format::Cbom], None);
        assert!(require_out_for_several_formats(&repeated).is_ok());
    }

    #[test]
    fn several_formats_need_out() {
        let several = args(vec![Format::Cbom, Format::Html], None);
        assert!(require_out_for_several_formats(&several).is_err());
        let with_out = args(vec![Format::Cbom, Format::Html], Some("report"));
        assert!(require_out_for_several_formats(&with_out).is_ok());
    }
}
