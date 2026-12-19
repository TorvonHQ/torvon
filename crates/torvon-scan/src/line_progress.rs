//! The plain stage lines of an endpoint scan under `--verbose`: the same events as the spinner.

use std::io::Write;
use std::sync::{Mutex, PoisonError};

use torvon_endpoint::{ProbeProgress, ProbeStep};

use crate::stream_writer::write_line;

/// Writes one line per event. A failure to write is ignored.
pub struct LineProgress<W: Write + Send> {
    out: Mutex<W>,
}

impl<W: Write + Send> LineProgress<W> {
    /// Lines go to `out`.
    pub fn new(out: W) -> Self {
        Self {
            out: Mutex::new(out),
        }
    }

    fn write(&self, line: &str) {
        let mut out = self.out.lock().unwrap_or_else(PoisonError::into_inner);
        let _ = write_line(&mut *out, line);
    }
}

impl<W: Write + Send> ProbeProgress for LineProgress<W> {
    fn targets_read(&self, count: usize) {
        self.write(&format!("reading {count} targets"));
    }

    fn probe_started(&self, step: &ProbeStep<'_>) {
        self.write(&format!(
            "[{}/{}] {} probe {}/{}: {}",
            step.target_index,
            step.target_count,
            step.host_port,
            step.probe_index,
            step.probe_count,
            step.probe_name
        ));
    }

    fn target_finished(&self, _target_index: usize) {}
}
