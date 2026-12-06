//! Counts of every finding found, listed or not.

use std::collections::BTreeMap;

use torvon_cbom::{CbomContent, Context, Severity};

use super::findings::language_rank;

/// Findings per severity.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SeverityCounts {
    counts: [u32; Severity::ALL.len()],
}

impl SeverityCounts {
    fn add(&mut self, severity: Severity) {
        let at = severity as usize;
        self.counts[at] = self.counts[at].saturating_add(1);
    }

    /// Findings of one severity.
    #[must_use]
    pub fn of(&self, severity: Severity) -> u32 {
        self.counts[severity as usize]
    }

    /// Findings of every severity.
    #[must_use]
    pub fn total(&self) -> u32 {
        self.counts.iter().fold(0, |sum, n| sum.saturating_add(*n))
    }
}

/// How many findings there are, by severity, by language and by context.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Summary {
    /// Every finding found, including any left out of the lists by the listing limit.
    pub total: u32,
    /// Findings per severity.
    pub by_severity: SeverityCounts,
    /// Findings per language that has any, in catalogue order.
    pub by_language: Vec<(String, SeverityCounts)>,
    /// Findings in production code.
    pub main: u32,
    /// Findings in test code.
    pub test: u32,
}

/// The language a declared library is counted under, as in the CBOM.
const MANIFEST_LANGUAGE: &str = "manifest";

/// Counts per language, keyed so that they come out in catalogue order.
type Languages<'a> = BTreeMap<(usize, &'a str), SeverityCounts>;

impl Summary {
    /// Counts every finding and every declared library, the latter as informational.
    pub(super) fn of(content: &CbomContent) -> Self {
        let mut summary = Self::default();
        let mut languages = Languages::new();
        let findings = content
            .findings
            .iter()
            .map(|f| (f.language.as_str(), f.severity, f.context));
        let libraries = content
            .libraries
            .iter()
            .map(|l| (MANIFEST_LANGUAGE, Severity::Informational, l.context));
        for found in findings.chain(libraries) {
            summary.add(&mut languages, found);
        }
        summary.by_language = languages
            .into_iter()
            .map(|((_, name), counts)| (name.to_string(), counts))
            .collect();
        summary
    }

    fn add<'a>(
        &mut self,
        languages: &mut Languages<'a>,
        (language, severity, context): (&'a str, Severity, Context),
    ) {
        self.total = self.total.saturating_add(1);
        self.by_severity.add(severity);
        languages
            .entry((language_rank(language), language))
            .or_default()
            .add(severity);
        match context {
            Context::Main => self.main = self.main.saturating_add(1),
            Context::Test => self.test = self.test.saturating_add(1),
        }
    }
}
