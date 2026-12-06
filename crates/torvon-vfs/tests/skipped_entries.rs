//! Skipped entries are named by relative path and reason, sorted, so a scan can report
//! exactly which sources it did not see.
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use std::fs;
use std::path::Path;

use tempfile::TempDir;
use torvon_vfs::{
    DirectorySource, ExcludeSet, FileSource, NamePattern, SkipNaming, SkipReason, SkippedEntry,
    WalkLimits,
};

fn put(root: &Path, relative: &str, content: &[u8]) {
    let path = root.join(relative);
    fs::create_dir_all(path.parent().expect("a file path has a parent")).expect("make dirs");
    fs::write(path, content).expect("write file");
}

fn open(root: &Path, limits: WalkLimits, naming: SkipNaming) -> DirectorySource {
    let excludes = ExcludeSet::new(true, &[], None).expect("valid globs");
    DirectorySource::open_naming(root, limits, &excludes, naming).expect("open")
}

fn entry(path: &str, reason: SkipReason) -> SkippedEntry {
    SkippedEntry {
        path: path.to_string(),
        reason,
    }
}

fn limits(max_file_size: u64, max_depth: usize) -> WalkLimits {
    WalkLimits {
        max_file_size,
        max_depth,
    }
}

#[test]
fn a_too_large_source_file_is_named_and_another_extension_is_only_counted() {
    let dir = TempDir::new().expect("temp dir");
    put(dir.path(), "src/Big.java", &[b'a'; 50]);
    put(dir.path(), "src/big.txt", &[b'a'; 50]);
    put(dir.path(), "src/Small.java", b"class S {}");
    let source = open(
        dir.path(),
        limits(10, 32),
        SkipNaming::sources(&["java", "go"]),
    );
    assert_eq!(
        source.skipped_entries(),
        [entry("src/Big.java", SkipReason::TooLarge)]
    );
    assert_eq!(source.skipped().count(SkipReason::TooLarge), 2);
}

#[test]
fn a_directory_below_the_depth_limit_is_named_because_sources_may_lie_under_it() {
    let dir = TempDir::new().expect("temp dir");
    put(dir.path(), "a/Top.java", b"class T {}");
    put(dir.path(), "a/b/c/Deep.java", b"class D {}");
    let source = open(dir.path(), limits(1024, 2), SkipNaming::sources(&["java"]));
    assert_eq!(
        source.skipped_entries(),
        [entry("a/b/c", SkipReason::TooDeep)]
    );
    let offered: Vec<_> = source.files().iter().map(|f| f.path.as_str()).collect();
    assert_eq!(offered, ["a/Top.java"]);
}

#[test]
fn a_binary_source_file_found_at_read_time_is_named() {
    let dir = TempDir::new().expect("temp dir");
    put(dir.path(), "Bin.java", b"class\0B {}");
    put(dir.path(), "data.bin", b"\0\0\0");
    let source = open(dir.path(), limits(1024, 32), SkipNaming::sources(&["java"]));
    assert!(source.skipped_entries().is_empty());
    for file in source.files() {
        let _ = source.read(file);
    }
    assert_eq!(
        source.skipped_entries(),
        [entry("Bin.java", SkipReason::Binary)]
    );
    assert_eq!(source.skipped().count(SkipReason::Binary), 2);
}

#[test]
fn entries_are_sorted_by_path_then_reason_whatever_the_walk_order() {
    let dir = TempDir::new().expect("temp dir");
    for name in ["z/Z.java", "m/M.java", "a/A.java", "b/B.java"] {
        put(dir.path(), name, &[b'a'; 50]);
    }
    let source = open(dir.path(), limits(10, 32), SkipNaming::sources(&["java"]));
    let paths: Vec<String> = source
        .skipped_entries()
        .into_iter()
        .map(|e| e.path)
        .collect();
    assert_eq!(paths, ["a/A.java", "b/B.java", "m/M.java", "z/Z.java"]);
}

#[test]
fn with_no_naming_nothing_is_named_but_everything_is_counted() {
    let dir = TempDir::new().expect("temp dir");
    put(dir.path(), "Big.java", &[b'a'; 50]);
    let source = open(dir.path(), limits(10, 32), SkipNaming::none());
    assert!(source.skipped_entries().is_empty());
    assert_eq!(source.skipped().total(), 1);
}

#[test]
fn the_plain_open_names_nothing() {
    let dir = TempDir::new().expect("temp dir");
    put(dir.path(), "Big.java", &[b'a'; 50]);
    let excludes = ExcludeSet::new(true, &[], None).expect("valid globs");
    let source = DirectorySource::open(dir.path(), limits(10, 32), &excludes).expect("open");
    assert!(source.skipped_entries().is_empty());
}

#[test]
fn a_too_large_configuration_file_is_named_by_its_file_name() {
    let dir = TempDir::new().expect("temp dir");
    put(dir.path(), "web/web.config", &[b'a'; 50]);
    put(dir.path(), "appsettings.Production.json", &[b'a'; 50]);
    put(dir.path(), "package.json", &[b'a'; 50]);
    let naming = SkipNaming::none().with_names(&[
        NamePattern::Exact("web.config"),
        NamePattern::Infix {
            prefix: "appsettings.",
            suffix: ".json",
        },
    ]);
    let source = open(dir.path(), limits(10, 32), naming);
    assert_eq!(
        source.skipped_entries(),
        [
            entry("appsettings.Production.json", SkipReason::TooLarge),
            entry("web/web.config", SkipReason::TooLarge)
        ]
    );
}
