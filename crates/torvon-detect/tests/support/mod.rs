//! Helpers shared by the scan tests: open a corpus tree, build the detector, scan.
#![allow(dead_code)] // each test file uses a different part of the helpers
#![allow(clippy::expect_used)] // test helpers fail loudly when setup fails

use std::path::{Path, PathBuf};

use torvon_cbom::BuildStamp;
use torvon_detect::{skip_naming, Detector, ScanOptions, ScanOutcome, TreeSitterDetector};
use torvon_rules::builtin_rules;
use torvon_vfs::{DirectorySource, ExcludeSet, WalkLimits};

/// The corpus folder of the repository.
pub fn corpus() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../corpus")
}

/// One of the small trees under `corpus/trees/`.
pub fn tree(name: &str) -> PathBuf {
    corpus().join("trees").join(name)
}

/// The detector with the built-in catalogue.
pub fn detector() -> TreeSitterDetector {
    let rules = builtin_rules().expect("the catalogue loads");
    TreeSitterDetector::new(&rules).expect("the rules compile")
}

/// Opens `root` the way `scan repo` does: default excludes, sources named when skipped.
pub fn open(root: &Path, limits: WalkLimits) -> DirectorySource {
    let excludes = ExcludeSet::new(true, &[], None).expect("valid excludes");
    DirectorySource::open_naming(root, limits, &excludes, skip_naming()).expect("the tree opens")
}

/// Opens `root` with no default excludes, as `--no-default-excludes` does.
pub fn open_without_default_excludes(root: &Path) -> DirectorySource {
    let excludes = ExcludeSet::new(false, &[], None).expect("valid excludes");
    DirectorySource::open_naming(root, WalkLimits::default(), &excludes, skip_naming())
        .expect("the tree opens")
}

/// Scans `root` with `options`.
pub fn scan_with(root: &Path, options: &ScanOptions) -> ScanOutcome {
    let source = open(root, WalkLimits::default());
    detector().scan(&source, options).expect("the scan runs")
}

/// Scans `root` with the defaults.
pub fn scan(root: &Path) -> ScanOutcome {
    scan_with(root, &ScanOptions::default())
}

/// A stamp that makes the CBOM reproducible.
pub fn stamp() -> BuildStamp {
    BuildStamp::fixed(1, "0.0.0").expect("valid instant")
}
