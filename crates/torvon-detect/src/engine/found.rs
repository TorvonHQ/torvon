//! What the engine reports about one file. Holds names, numbers and lines; never source text.

use std::sync::Arc;

use torvon_cbom::{IncompleteReason, Primitive};
use torvon_rules::{Rule, Severity, Status, Track};

/// One detection of one rule at one line.
#[derive(Debug, Clone)]
pub struct RawFinding {
    /// The rule that fired.
    pub rule: Arc<Rule>,
    /// 1-based line of the finding.
    pub line: u32,
    /// Key size in bits, when the rule captured one that passed the text guard.
    pub key_size: Option<u32>,
    /// The algorithm: a guarded capture, or the rule's own.
    pub algorithm: String,
    /// Algorithm family; present exactly for a vulnerable rule.
    pub family: Option<torvon_cbom::Family>,
    /// Quantum threat track: the rule's, or its `by_algorithm` entry's for this algorithm.
    pub track: Option<Track>,
    /// Collectable or forgeable, decided like `track`.
    pub status: Option<Status>,
    /// What the algorithm is for, decided like `track`; `None` for an asset that is not an
    /// algorithm.
    pub primitive: Option<Primitive>,
    /// Added after the rule's recommendation; words from the rules only, never from the file.
    pub note: Option<String>,
}

impl RawFinding {
    /// The order findings are kept in: line, rule id, what was captured, then the note.
    #[must_use]
    pub fn sort_key(&self) -> (u32, &str, Option<u32>, &str, Option<&str>) {
        (
            self.line,
            self.rule.id.as_str(),
            self.key_size,
            self.algorithm.as_str(),
            self.note.as_deref(),
        )
    }
}

/// The result of analyzing one file.
#[derive(Debug, Default)]
pub struct FileAnalysis {
    /// Findings in a fixed order, without repeats.
    pub findings: Vec<RawFinding>,
    /// True when the file was parsed. False when the pre-filter showed that no rule could
    /// apply, or when the parse did not finish.
    pub parsed: bool,
    /// True when the parse had errors; the file was searched all the same.
    pub parse_errors: bool,
    /// Why the work stopped early, when it did. The findings found so far are kept.
    pub stopped: Option<IncompleteReason>,
    /// Matches dropped because no algorithm name could be kept for them.
    pub rejected: u32,
}

impl FileAnalysis {
    /// Sorts the findings and removes repeats.
    pub fn settle(&mut self) {
        self.findings.sort_by(|a, b| {
            a.sort_key()
                .cmp(&b.sort_key())
                .then_with(|| a.rule.pqc.cmp(&b.rule.pqc))
        });
        self.findings
            .dedup_by(|a, b| a.sort_key() == b.sort_key() && a.rule.pqc == b.rule.pqc);
    }
}

/// The severity a finding has: the rule's, or the key-size band's for a small key.
#[must_use]
pub fn severity_of(finding: &RawFinding) -> Severity {
    match (&finding.rule.severity_by_key_size, finding.key_size) {
        (Some(band), Some(bits)) if bits < band.below => band.severity,
        _ => finding.rule.severity,
    }
}
