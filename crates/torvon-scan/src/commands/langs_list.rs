//! `torvon langs list`: prints the values `--lang` accepts, one per line.

use crate::args::choices::Lang;
use crate::cli_error::CliError;
use crate::exit_status::ExitStatus;
use crate::stream_writer::write_line;
use clap::ValueEnum;
use std::io;
use torvon_rules::Language;

/// Runs `langs list`.
pub fn run() -> Result<ExitStatus, CliError> {
    let mut out = io::stdout().lock();
    for lang in Lang::value_variants() {
        write_line(&mut out, Language::from(*lang).as_str())?;
    }
    Ok(ExitStatus::Completed)
}
