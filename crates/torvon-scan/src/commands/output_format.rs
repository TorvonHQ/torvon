//! The format of a scan when none is given: `text` for a person, `cbom` for everything else.

use std::io::{self, IsTerminal};

use super::progress_choice::in_ci;

/// What decides the default.
#[derive(Debug, Clone, Copy)]
pub struct Destination {
    /// Standard output is a terminal.
    pub terminal: bool,
    /// `CI` or `GITHUB_ACTIONS` is set.
    pub ci: bool,
    /// `--out` or `TORVON_OUT` is given.
    pub out: bool,
}

impl Destination {
    /// Where this run writes; `out` says whether `--out` is given.
    #[must_use]
    pub fn of_run(out: bool) -> Self {
        Self {
            terminal: io::stdout().is_terminal(),
            ci: in_ci(),
            out,
        }
    }
}

/// What standard error says after the reports.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Closing {
    /// The command that writes the full report.
    Hint,
    /// The counts of the run.
    Counts,
    /// Nothing: the report on standard output says it all, and was asked for.
    Nothing,
}

/// `default_format` when no format was given, `text` when `text` is among those written.
#[must_use]
pub fn closing(default_format: bool, out: bool, text: bool) -> Closing {
    match (out || !text, default_format) {
        (true, _) => Closing::Counts,
        (false, true) => Closing::Hint,
        (false, false) => Closing::Nothing,
    }
}

/// The formats to write: those given, or else `text` for a person and `cbom` for the rest.
#[must_use]
pub fn resolve<F: Copy>(given: &[F], destination: Destination, text: F, cbom: F) -> Vec<F> {
    if !given.is_empty() {
        return given.to_vec();
    }
    if destination.terminal && !destination.ci && !destination.out {
        vec![text]
    } else {
        vec![cbom]
    }
}

#[cfg(test)]
mod tests {
    use super::{closing, resolve, Closing, Destination};
    use crate::args::choices::Format;

    fn formats(given: &[Format], destination: Destination) -> Vec<Format> {
        resolve(given, destination, Format::Text, Format::Cbom)
    }

    fn to(terminal: bool, ci: bool, out: bool) -> Destination {
        Destination { terminal, ci, out }
    }

    #[test]
    fn a_format_given_is_the_format_written() {
        for destination in [to(true, false, false), to(false, true, true)] {
            assert_eq!(formats(&[Format::Html], destination), [Format::Html]);
        }
    }

    #[test]
    fn text_is_the_default_only_on_a_terminal_without_out_or_ci() {
        assert_eq!(formats(&[], to(true, false, false)), [Format::Text]);
        for destination in [
            to(true, true, false),
            to(false, false, false),
            to(false, true, false),
            to(true, false, true),
            to(false, false, true),
        ] {
            assert_eq!(formats(&[], destination), [Format::Cbom], "{destination:?}");
        }
    }

    #[test]
    fn only_a_default_text_report_on_stdout_gets_the_hint() {
        assert_eq!(closing(true, false, true), Closing::Hint);
        assert_eq!(closing(false, false, true), Closing::Nothing);
        for (default, out, text) in [
            (true, true, true),
            (true, false, false),
            (false, true, false),
        ] {
            assert_eq!(closing(default, out, text), Closing::Counts);
        }
    }
}
