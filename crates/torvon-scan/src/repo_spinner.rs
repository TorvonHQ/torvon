//! The progress of a repository scan: three numbered stages on one line, redrawn in place.

use std::io::Write;
use std::sync::{Mutex, PoisonError};

use torvon_detect::ScanProgress;
use torvon_rules::Language;

use crate::spinner::Spinner;

const FINDING: &str = "[1/3] Finding files";
const PREPARING: &str = "[2/3] Preparing rules";
const READING: &str = "[3/3] Reading files";

/// The stages of `scan repo`.
pub struct RepoSpinner<W: Write + Send + 'static> {
    spinner: Spinner<W>,
    /// The files listed, then the highest count shown; workers race, and the number never
    /// goes back.
    total: Mutex<usize>,
    done: Mutex<usize>,
}

impl<W: Write + Send + 'static> RepoSpinner<W> {
    /// Draws the first frame at once.
    pub fn new(out: W, ascii: bool) -> Self {
        Self {
            spinner: Spinner::new(out, ascii, FINDING),
            total: Mutex::default(),
            done: Mutex::default(),
        }
    }
}

impl<W: Write + Send + 'static> ScanProgress for RepoSpinner<W> {
    fn files_found(&self, count: usize) {
        *self.total.lock().unwrap_or_else(PoisonError::into_inner) = count;
        self.spinner.next_stage(|_| PREPARING.to_string());
    }

    fn preparing_language(&self, language: Language, position: usize, languages: usize) {
        self.spinner.set_text(|dot| {
            format!(
                "{PREPARING} {dot} {}, {position} of {languages}",
                language.as_str()
            )
        });
    }

    fn rules_prepared(&self, _rules: usize, languages: &[Language]) {
        if languages.is_empty() {
            self.spinner
                .show_now(|dot| format!("{PREPARING} {dot} none needed"));
        }
        let total = *self.total.lock().unwrap_or_else(PoisonError::into_inner);
        self.spinner
            .next_stage(|dot| format!("{READING} {dot} 0 of {total}"));
    }

    fn files_analyzed(&self, done: usize, total: usize) {
        let mut shown = self.done.lock().unwrap_or_else(PoisonError::into_inner);
        if done > *shown {
            *shown = done;
            self.spinner
                .set_text(|dot| format!("{READING} {dot} {done} of {total}"));
        }
    }
}
