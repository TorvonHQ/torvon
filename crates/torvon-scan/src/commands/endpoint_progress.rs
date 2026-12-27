//! The sink of an endpoint scan: the spinner, the lines of `--verbose`, both or neither.

use std::io;
use std::time::Duration;

use torvon_endpoint::{FinishedTarget, ProbeAnswer, ProbeProgress, ProbeStep};

use super::progress_choice::{ascii_console, of_run};
use crate::endpoint_spinner::EndpointSpinner;
use crate::stream_writer::write_line;
use crate::verbose::endpoint::TargetLines;

/// What an endpoint scan reports to.
pub struct EndpointProgress {
    spinner: Option<EndpointSpinner<io::Stderr>>,
    lines: Option<TargetLines>,
}

impl EndpointProgress {
    /// The sink for this run.
    #[must_use]
    pub fn of_run(verbose: bool, quiet: bool) -> Self {
        let choice = of_run(verbose, quiet);
        Self {
            spinner: choice
                .spinner
                .then(|| EndpointSpinner::new(io::stderr(), ascii_console())),
            lines: choice.lines.then(TargetLines::default),
        }
    }

    /// Writes a block, above the spinner when there is one. A failure to write is ignored.
    fn write(&self, block: &[String]) {
        if let Some(spinner) = &self.spinner {
            spinner.print_above(block);
        } else {
            let mut stderr = io::stderr().lock();
            for line in block {
                let _ = write_line(&mut stderr, line);
            }
        }
    }
}

impl ProbeProgress for EndpointProgress {
    fn targets_read(&self, count: usize) {
        if let Some(spinner) = &self.spinner {
            spinner.targets_read(count);
        }
    }

    fn probe_started(&self, step: &ProbeStep<'_>) {
        if let Some(spinner) = &self.spinner {
            spinner.probe_started(step);
        }
    }

    fn probe_finished(&self, step: &ProbeStep<'_>, answer: &ProbeAnswer, time: Duration) {
        if let Some(lines) = &self.lines {
            lines.add(step, answer, time);
        }
    }

    fn target_finished(&self, target: &FinishedTarget<'_>) {
        if let Some(lines) = &self.lines {
            self.write(&lines.finish(target));
        }
    }
}
