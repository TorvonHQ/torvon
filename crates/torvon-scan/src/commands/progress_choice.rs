//! Which progress sink a scan reports to: a spinner, stage lines on standard error, or nothing.

use std::io::{self, IsTerminal};

use crate::line_progress::LineProgress;
use crate::stderr_progress::StderrProgress;
use crate::tty_progress::TtyProgress;
use torvon_detect::{NoProgress, ScanProgress};
use torvon_endpoint::{NoProbeProgress, ProbeProgress};

/// The sink for a scan: printing when `verbose`, silent otherwise.
#[must_use]
pub fn progress_sink(verbose: bool) -> Box<dyn ScanProgress> {
    if verbose {
        Box::new(StderrProgress::new(io::stderr()))
    } else {
        Box::new(NoProgress)
    }
}

/// What decides the progress of an endpoint scan.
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

/// The progress an endpoint scan shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Choice {
    /// The redrawn line.
    Spinner,
    /// One plain line per event.
    Lines,
    /// Nothing.
    Silent,
}

/// `--quiet` wins, then `--verbose`; a spinner needs a terminal outside CI.
#[must_use]
pub fn choose(conditions: Conditions) -> Choice {
    if conditions.quiet {
        Choice::Silent
    } else if conditions.verbose {
        Choice::Lines
    } else if conditions.terminal && !conditions.ci {
        Choice::Spinner
    } else {
        Choice::Silent
    }
}

/// The sink of an endpoint scan, from the flags and the environment.
#[must_use]
pub fn probe_sink(verbose: bool, quiet: bool) -> Box<dyn ProbeProgress> {
    let set = |name: &str| std::env::var_os(name).is_some_and(|value| !value.is_empty());
    let conditions = Conditions {
        terminal: io::stderr().is_terminal(),
        ci: set("CI") || set("GITHUB_ACTIONS"),
        quiet,
        verbose,
    };
    match choose(conditions) {
        // The classic Windows console has no braille; Windows Terminal sets `WT_SESSION`.
        Choice::Spinner => Box::new(TtyProgress::new(
            io::stderr(),
            cfg!(windows) && !set("WT_SESSION"),
        )),
        Choice::Lines => Box::new(LineProgress::new(io::stderr())),
        Choice::Silent => Box::new(NoProbeProgress),
    }
}
