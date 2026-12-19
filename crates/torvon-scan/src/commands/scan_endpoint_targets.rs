//! The targets of one run, from the command line and the `--targets` file, sorted and bounded.

use std::path::Path;

use crate::args::scan_endpoint::ScanEndpointArgs;
use crate::cli_error::CliError;
use torvon_endpoint::{parse_target, parse_target_file, sort_targets, Target, TargetOrigin};

/// The most targets one run accepts.
pub const MAX_TARGETS: usize = 10_000;
/// The largest `--targets` file read: every target at the longest line accepted.
const MAX_FILE_BYTES: usize = 11 * 1024 * 1024;

/// Every target, sorted, with repeats removed.
pub fn targets_of(args: &ScanEndpointArgs) -> Result<Vec<Target>, CliError> {
    let mut targets = from_arguments(args)?;
    if let Some(path) = &args.targets_file {
        targets.extend(from_file(path)?);
    }
    if targets.is_empty() {
        return Err(CliError::usage(
            "no target given",
            "the --targets file has none",
        ));
    }
    if targets.len() > MAX_TARGETS {
        return Err(too_many());
    }
    Ok(sort_targets(targets))
}

/// The refusal of more targets than one run accepts.
pub fn too_many() -> CliError {
    CliError::usage("too many targets", format!("the limit is {MAX_TARGETS}"))
}

fn from_arguments(args: &ScanEndpointArgs) -> Result<Vec<Target>, CliError> {
    args.targets
        .iter()
        .enumerate()
        .map(|(number, text)| {
            let target = parse_target(text, TargetOrigin::Argument(number))?;
            match &args.sni {
                Some(name) => target.with_sni(name),
                None => Ok(target),
            }
        })
        .collect::<Result<Vec<_>, _>>()
        // The fixed sentence only: the text may hold a password typed before the host.
        .map_err(|error| CliError::usage("invalid target", error.reason()))
}

fn from_file(path: &Path) -> Result<Vec<Target>, CliError> {
    let content = torvon_vfs::read_file(path, MAX_FILE_BYTES).map_err(|error| CliError::Input {
        file: path.display().to_string(),
        cause: error.into(),
    })?;
    Ok(parse_target_file(&content))
}
