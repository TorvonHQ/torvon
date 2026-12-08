//! Whether the scan behind a run was complete, and what it did not cover.

use serde_json::{json, Value};

use crate::model::{Coverage, NOT_MEASURED};

/// The counters of the run `properties`, and the verdict derived from them.
pub(super) struct RunStatus {
    skipped_files: u64,
    incomplete_files: u64,
    findings_left_out: u64,
}

impl RunStatus {
    /// `model_out` is what the report model left out of the entries this run lists, and
    /// `listed_out` what the SARIF limit left out on top of it.
    pub(super) fn of(coverage: &Coverage, model_out: u32, listed_out: usize) -> Self {
        Self {
            skipped_files: coverage
                .skipped
                .iter()
                .filter(|(name, _)| *name != "not-source")
                .fold(0_u64, |sum, (_, count)| sum.saturating_add(*count)),
            incomplete_files: (coverage.incomplete.len() as u64)
                .saturating_add(u64::from(coverage.incomplete_more)),
            findings_left_out: u64::from(model_out).saturating_add(listed_out as u64),
        }
    }

    /// `executionSuccessful`: a `not-source` file is not code the scan was meant to read, so it
    /// never makes a run partial.
    pub(super) fn complete(&self) -> bool {
        self.skipped_files == 0 && self.incomplete_files == 0 && self.findings_left_out == 0
    }

    pub(super) fn properties(&self) -> Value {
        json!({
            "skipped_files": self.skipped_files,
            "incomplete_files": self.incomplete_files,
            "findings_left_out": self.findings_left_out,
            "not_measured": NOT_MEASURED,
        })
    }
}
