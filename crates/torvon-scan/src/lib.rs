//! Torvon Scan composition root: parses arguments and maps results to exit codes.

pub mod args;
pub mod byte_size;
pub mod cli_error;
pub mod color;
pub mod commands;
pub mod duration_text;
pub mod env_override;
pub mod exit_status;
#[cfg(feature = "fault-injection")]
pub mod fault_injection;
pub mod help_text;
pub mod input_cause;
pub mod line_progress;
pub mod panic_hook;
pub mod presentation;
pub mod rule_line;
pub mod rule_table;
pub mod run_stamp;
pub mod scan_repo_combination;
pub mod severity_style;
pub mod stage_line;
pub mod stderr_progress;
pub mod stream_writer;
pub mod tty_progress;
pub mod validate_output;
pub mod version_line;

use args::{Cli, Command, ScanSource};
use clap::{ColorChoice, CommandFactory, FromArgMatches};
use cli_error::CliError;
use color::{color_enabled, no_color_requested, ColorInputs};
use exit_status::ExitStatus;
use presentation::Presentation;
use std::ffi::OsString;
use std::io::{self, IsTerminal};
use torvon_rules::RuleSet;

/// Runs the command line and returns the process exit code.
pub fn run() -> i32 {
    panic_hook::install();
    #[cfg(feature = "fault-injection")]
    fault_injection::trigger_if_requested();
    let args: Vec<OsString> = std::env::args_os().collect();
    let no_color = no_color_requested(&args, std::env::var("NO_COLOR").ok().as_deref());
    let color_inputs = ColorInputs {
        stdout_is_terminal: io::stdout().is_terminal(),
        stderr_is_terminal: io::stderr().is_terminal(),
        no_color_requested: no_color,
    };
    let rules = match torvon_rules::builtin_rules() {
        Ok(rules) => rules,
        Err(problems) => {
            report(&CliError::from_catalogue(&problems));
            return ExitStatus::CouldNotComplete.code();
        }
    };
    let cli = parse(args, color_choice(color_inputs), rules.catalogue_len());
    match execute(cli, &rules, Presentation::choose(color_inputs)) {
        Ok(status) => status.code(),
        Err(error) => {
            report(&error);
            ExitStatus::CouldNotComplete.code()
        }
    }
}

/// Applies the environment overrides, then runs the command.
fn execute(
    mut cli: Cli,
    rules: &dyn RuleSet,
    presentation: Presentation,
) -> Result<ExitStatus, CliError> {
    if let Command::Scan {
        source: ScanSource::Repo(args),
    } = &mut cli.command
    {
        scan_repo_combination::refuse_verbose_with_quiet(args.verbose, cli.global.quiet)?;
        env_override::apply(args, |name| std::env::var(name).ok())?;
        scan_repo_combination::require_out_for_several_formats(args)?;
    }
    commands::dispatch(cli.command, cli.global.quiet, rules, presentation)
}

fn color_choice(inputs: ColorInputs) -> ColorChoice {
    if color_enabled(inputs) {
        ColorChoice::Auto
    } else {
        ColorChoice::Never
    }
}

/// Parses the arguments. Help, version and usage errors are printed by clap,
/// which ends the process with its own code (0 for help and version, 2 for errors).
fn parse(args: Vec<OsString>, color: ColorChoice, rule_count: usize) -> Cli {
    let command = Cli::command()
        .bin_name("torvon")
        .color(color)
        .version(version_line::version_text(rule_count));
    match command
        .try_get_matches_from(args)
        .and_then(|matches| Cli::from_arg_matches(&matches))
    {
        Ok(cli) => cli,
        Err(error) => error.exit(),
    }
}

/// Prints an error to standard error; a failure to print it is ignored.
fn report(error: &CliError) {
    let _ = stream_writer::write_line(&mut io::stderr(), &error.to_string());
}
