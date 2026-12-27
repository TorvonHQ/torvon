//! The port a scan reports its stages through. It carries counts and the names of the rule
//! languages only, never a path or text from the scanned tree, so a sink cannot leak what the
//! scan read.

use torvon_rules::Language;

/// The stage events of one scan. A sink must tolerate calls out of order: workers race.
pub trait ScanProgress: Sync {
    /// The tree is walked; `count` files listed.
    fn files_found(&self, count: usize);

    /// The rules of `language` are being prepared: number `position` of `languages`.
    fn preparing_language(&self, language: Language, position: usize, languages: usize);

    /// `rules` rules of `languages` are ready.
    fn rules_prepared(&self, rules: usize, languages: &[Language]);

    /// `done` of `total` files have been processed.
    fn files_analyzed(&self, done: usize, total: usize);
}

/// The sink that reports nothing: the default of a scan.
#[derive(Debug, Clone, Copy, Default)]
pub struct NoProgress;

impl ScanProgress for NoProgress {
    fn files_found(&self, _count: usize) {}

    fn preparing_language(&self, _language: Language, _position: usize, _languages: usize) {}

    fn rules_prepared(&self, _rules: usize, _languages: &[Language]) {}

    fn files_analyzed(&self, _done: usize, _total: usize) {}
}
