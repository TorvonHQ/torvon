//! `torvon validate`: reads the input, hands it to the validator, prints the verdict.

use crate::args::validate::ValidateArgs;
use crate::cli_error::CliError;
use crate::exit_status::ExitStatus;
use crate::validate_output;
use std::io;
use std::path::Path;
use torvon_cbom::{validate_cbom, Verdict, MAX_CBOM_BYTES};

/// Name printed in place of a path when the document comes from standard input.
const STDIN_NAME: &str = "-";

/// Runs `validate`.
pub fn run(args: &ValidateArgs, quiet: bool) -> Result<ExitStatus, CliError> {
    let file = args.file.display().to_string();
    let input_error = |cause| CliError::Input {
        file: file.clone(),
        cause,
    };
    let bytes = if args.file == Path::new(STDIN_NAME) {
        torvon_vfs::read_stdin(MAX_CBOM_BYTES)
    } else {
        torvon_vfs::read_file(&args.file, MAX_CBOM_BYTES)
    }
    .map_err(|error| input_error(error.into()))?;
    let mut out = io::stdout().lock();
    match validate_cbom(&bytes) {
        Verdict::Valid => {
            validate_output::print_valid(quiet, &mut out)?;
            Ok(ExitStatus::Completed)
        }
        Verdict::Invalid {
            violations,
            omitted,
        } => {
            validate_output::print_violations(&violations, omitted, &mut out)?;
            Ok(ExitStatus::CouldNotComplete)
        }
        Verdict::Unreadable(problem) => Err(input_error(problem.into())),
    }
}
