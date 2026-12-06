//! Which progress sink a scan reports to: stage lines on standard error, or nothing.

use std::io;

use crate::stderr_progress::StderrProgress;
use torvon_detect::{NoProgress, ScanProgress};

/// The sink for a scan: printing when `verbose`, silent otherwise.
#[must_use]
pub fn progress_sink(verbose: bool) -> Box<dyn ScanProgress> {
    if verbose {
        Box::new(StderrProgress::new(io::stderr()))
    } else {
        Box::new(NoProgress)
    }
}
