//! The port a scan reports its stages through. It carries counts and fixed names only, never a
//! path or text from the scanned tree, so a sink cannot leak what the scan read.

/// The most `files_analyzed` calls one scan makes; the printing side budgets its lines on it.
pub const MAX_COUNT_LINES: usize = 40;

/// The stage events of one scan. A sink must tolerate calls out of order: workers race.
pub trait ScanProgress: Sync {
    /// The rule set is loaded; `count` rules.
    fn rules_loaded(&self, count: usize);

    /// The walk of the tree starts; it reports nothing until it ends, so this tells that the
    /// silence is the walk.
    fn walk_started(&self);

    /// The tree is walked; `count` files listed.
    fn files_found(&self, count: usize);

    /// `done` of `total` files have been processed.
    fn files_analyzed(&self, done: usize, total: usize);

    /// An output file was written; `name` is its fixed name, never a path.
    fn output_written(&self, name: &'static str);
}

/// The sink that reports nothing: the default of a scan.
#[derive(Debug, Clone, Copy, Default)]
pub struct NoProgress;

impl ScanProgress for NoProgress {
    fn rules_loaded(&self, _count: usize) {}

    fn walk_started(&self) {}

    fn files_found(&self, _count: usize) {}

    fn files_analyzed(&self, _done: usize, _total: usize) {}

    fn output_written(&self, _name: &'static str) {}
}
