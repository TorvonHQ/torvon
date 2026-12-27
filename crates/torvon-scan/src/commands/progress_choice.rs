//! What a scan shows on standard error while it runs: a spinner, the lines of `--verbose`,
//! both or neither.

use std::io::{self, IsTerminal};

/// What decides it.
#[derive(Debug, Clone, Copy)]
// Four independent facts about one run, not states of one machine.
#[allow(clippy::struct_excessive_bools)]
pub struct Conditions {
    /// Standard error is a terminal.
    pub terminal: bool,
    /// `CI` or `GITHUB_ACTIONS` is set.
    pub ci: bool,
    /// `--quiet`.
    pub quiet: bool,
    /// `--verbose`.
    pub verbose: bool,
}

/// What a scan shows. The two are independent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Choice {
    /// The redrawn line.
    pub spinner: bool,
    /// The lines of `--verbose`.
    pub lines: bool,
}

/// `--quiet` turns both off; a spinner needs a terminal outside CI.
#[must_use]
pub const fn choose(conditions: Conditions) -> Choice {
    Choice {
        spinner: !conditions.quiet && conditions.terminal && !conditions.ci,
        lines: !conditions.quiet && conditions.verbose,
    }
}

fn set(name: &str) -> bool {
    std::env::var_os(name).is_some_and(|value| !value.is_empty())
}

/// Whether `CI` or `GITHUB_ACTIONS` is set and not empty.
#[must_use]
pub fn in_ci() -> bool {
    set("CI") || set("GITHUB_ACTIONS")
}

/// The choice for this run, from the flags and the environment.
#[must_use]
pub fn of_run(verbose: bool, quiet: bool) -> Choice {
    choose(Conditions {
        terminal: io::stderr().is_terminal(),
        ci: in_ci(),
        quiet,
        verbose,
    })
}

/// The classic Windows console has no braille; Windows Terminal sets `WT_SESSION`.
#[must_use]
pub fn ascii_console() -> bool {
    cfg!(windows) && !set("WT_SESSION")
}
