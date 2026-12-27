//! What a scan keeps about its files beside the counts. Paths, extensions and times only.

use std::collections::BTreeMap;
use std::time::Duration;
use torvon_rules::Language;

use torvon_vfs::SourceFile;

use crate::analysis::{AnalyzedFile, FileOutcome};

/// Files read in part that are named.
const NAMED_PARTIAL: usize = 20;
/// Slowest files that are kept.
const SLOWEST: usize = 3;

/// The rules one scan was prepared with.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PreparedRules {
    /// How many rules.
    pub count: usize,
    /// The rule languages they were prepared for, in catalogue order.
    pub languages: Vec<Language>,
}

/// Facts about the files of one scan, for a person who asks why a result looks as it does.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ScanDetail {
    /// Source files that hold nothing a rule looks for.
    pub without_candidates: u32,
    /// Source files that were checked and gave no finding.
    pub without_findings: u32,
    /// Source files with findings.
    pub with_findings: u32,
    /// The first source files read in part because of syntax errors, in path order.
    pub partial: Vec<String>,
    /// Files of a kind that is not read, by extension.
    pub unread: BTreeMap<String, u32>,
    /// The slowest files, slowest first.
    pub slowest: Vec<(String, Duration)>,
}

impl ScanDetail {
    /// Adds what became of `file`.
    pub(super) fn add(&mut self, file: &SourceFile, outcome: &FileOutcome) {
        match outcome {
            FileOutcome::NotSource => {
                let count = self.unread.entry(extension_of(&file.path)).or_default();
                *count = count.saturating_add(1);
            }
            FileOutcome::Analyzed(analyzed) => self.add_analyzed(analyzed),
            FileOutcome::DeclarationFile | FileOutcome::Unreadable | FileOutcome::Manifest(_) => {}
        }
    }

    fn add_analyzed(&mut self, file: &AnalyzedFile) {
        self.keep_if_slow(file);
        // Configuration files are counted apart from source files.
        if file.language.config_grammar().is_some() {
            return;
        }
        if file.analysis.parse_errors && self.partial.len() < NAMED_PARTIAL {
            self.partial.push(file.path.clone());
        }
        let slot = if !file.analysis.findings.is_empty() {
            &mut self.with_findings
        } else if file.analysis.no_candidates {
            &mut self.without_candidates
        } else {
            &mut self.without_findings
        };
        *slot = slot.saturating_add(1);
    }

    fn keep_if_slow(&mut self, file: &AnalyzedFile) {
        let at = self
            .slowest
            .partition_point(|(_, time)| *time >= file.elapsed);
        if at < SLOWEST {
            self.slowest.insert(at, (file.path.clone(), file.elapsed));
            self.slowest.truncate(SLOWEST);
        }
    }
}

/// `.pem`, or `no extension`. A name such as `.env` is its own extension.
fn extension_of(path: &str) -> String {
    let name = path.rsplit('/').next().unwrap_or(path);
    name.rsplit_once('.').map_or_else(
        || "no extension".to_string(),
        |(_, extension)| format!(".{extension}"),
    )
}
