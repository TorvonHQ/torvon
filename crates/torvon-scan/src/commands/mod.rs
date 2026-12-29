//! One module per command. Each takes parsed arguments and returns an outcome;
//! none holds detection, report or filesystem logic.

pub mod endpoint_progress;
pub mod full_report_hint;
pub mod langs_list;
pub mod output_format;
pub mod progress_choice;
pub mod report_destination;
pub mod report_render;
pub mod rules_list;
pub mod scan_endpoint;
pub mod scan_endpoint_render;
pub mod scan_endpoint_targets;
pub mod scan_repo;
pub mod scan_summary_line;
mod scan_tree;
pub mod validate;

use crate::args::{Command, LangsAction, RulesAction, ScanSource};
use crate::cli_error::CliError;
use crate::exit_status::ExitStatus;
use crate::presentation::Presentation;
use torvon_rules::RuleSet;

/// Runs the parsed command.
pub fn dispatch(
    command: Command,
    quiet: bool,
    rules: &dyn RuleSet,
    presentation: Presentation,
) -> Result<ExitStatus, CliError> {
    match command {
        Command::Scan {
            source: ScanSource::Repo(args),
        } => scan_repo::run(&args, quiet, rules, colored(presentation)),
        Command::Scan {
            source: ScanSource::Endpoint(args),
        } => {
            let color = colored(presentation);
            scan_endpoint::run(&args, quiet, color, rules.catalogue_len())
        }
        Command::Validate(args) => validate::run(&args, quiet),
        Command::Rules {
            action: RulesAction::List(args),
        } => rules_list::run(&args, rules, presentation),
        Command::Langs {
            action: LangsAction::List,
        } => langs_list::run(),
    }
}

/// Whether standard output may carry ANSI color.
const fn colored(presentation: Presentation) -> bool {
    matches!(presentation, Presentation::Table { color: true })
}
