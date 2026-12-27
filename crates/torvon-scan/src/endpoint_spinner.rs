//! The spinner of an endpoint scan (FR-028 of spec 006).

use std::io::Write;
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use torvon_endpoint::{FinishedTarget, ProbeAnswer, ProbeProgress, ProbeStep};

use crate::spinner::Spinner;

/// The spinner that names the target and the probe.
pub struct EndpointSpinner<W: Write + Send + 'static> {
    spinner: Spinner<W>,
    /// The highest target index shown; the line never goes back.
    shown: Mutex<usize>,
}

impl<W: Write + Send + 'static> EndpointSpinner<W> {
    /// Draws the first frame at once. `ascii` picks `| / - \` for a console without braille.
    pub fn new(out: W, ascii: bool) -> Self {
        Self {
            spinner: Spinner::new(out, ascii, "reading targets"),
            shown: Mutex::new(0),
        }
    }

    /// Writes `lines` above the spinner.
    pub fn print_above(&self, lines: &[String]) {
        self.spinner.print_above(lines);
    }
}

impl<W: Write + Send + 'static> ProbeProgress for EndpointSpinner<W> {
    fn targets_read(&self, count: usize) {
        self.spinner
            .set_text(|_| format!("reading {count} targets"));
    }

    fn probe_started(&self, step: &ProbeStep<'_>) {
        let mut shown = self.shown.lock().unwrap_or_else(PoisonError::into_inner);
        if step.target_index < *shown {
            return;
        }
        *shown = step.target_index;
        self.spinner.set_text(|dot| {
            format!(
                "[{}/{}] {} {dot} probe {}/{}: {}",
                step.target_index,
                step.target_count,
                step.host_port,
                step.probe_index,
                step.probe_count,
                step.probe_name
            )
        });
    }

    fn probe_finished(&self, _step: &ProbeStep<'_>, _answer: &ProbeAnswer, _time: Duration) {}

    fn target_finished(&self, _target: &FinishedTarget<'_>) {}
}
